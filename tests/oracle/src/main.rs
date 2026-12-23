// Copyright 2026 The base64ct-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `base64ct` 1.8.3.
//!
//! A case is a line `KIND ALPHABET ROOM WIDTH ENDING SEED INPUT STATUS SIZE OUTPUT`, with all numbers in base 10.
//! INPUT and OUTPUT are numbers of bytes: those of the input follow the line, then those of the output, and then a
//! line break. STATUS is 0 for `Ok`, 1 for `InvalidEncoding` and 2 for `InvalidLength`. ALPHABET is 0 to 7, in the
//! order of `ALPHABETS` below. ENDING is 0 for `CR`, 1 for `LF` and 2 for `CRLF`. SEED picks the sizes of the pieces
//! that `Encoder` and `Decoder` are given, with the generator below. The kinds are:
//!
//! - `e`: `encode`, into a slice of ROOM bytes that are all 170. SIZE is the length of the text, and the output is
//!   what the slice holds then.
//! - `s`: `encode_string`. `n`: `encoded_len`, in SIZE.
//! - `d`: `decode`, into a slice as for `e`. `v`: `decode_vec`, for inputs that are UTF-8. `p`: `decode_in_place`,
//!   where the output is what the input's buffer holds then.
//! - `E`: `Encoder`, with `new` if WIDTH is 0 and `new_wrapped` otherwise, into ROOM bytes that are all 170, given the
//!   input in pieces, then `finish` if SEED is even and `finish_with_remaining` if it is odd. On an error, SIZE is
//!   how many calls went well before it; otherwise the length of the text, which is the output.
//! - `D`: `Decoder`, with `new` if WIDTH is 0 and `new_wrapped` otherwise, asked for pieces of the bytes until it is
//!   finished, an error, or 64 calls; if SEED is a multiple of 5, the second call is `decode_to_end`. SIZE is
//!   `remaining_len` at the start. The output is the bytes read, then 1 if `is_finished` at the end and 0 if not,
//!   then `remaining_len` at the end as 8 bytes, low first. On an error at the start, SIZE is 0 and there is no
//!   output.

#[allow(deprecated)]
use base64ct::{
    Base64, Base64Bcrypt, Base64Crypt, Base64Pbkdf2, Base64ShaCrypt, Base64Unpadded, Base64Url, Base64UrlUnpadded,
    Decoder, Encoder, Encoding, Error, LineEnding,
};
use std::io::Write;

/// The generator of both programs: SplitMix64.
pub struct Random {
    pub state: u64,
}

impl Random {
    pub fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }
}

fn status(error: Error) -> u8 {
    match error {
        Error::InvalidEncoding => 1,
        Error::InvalidLength => 2,
    }
}

fn ending(e: usize) -> LineEnding {
    match e {
        0 => LineEnding::CR,
        1 => LineEnding::LF,
        _ => LineEnding::CRLF,
    }
}

struct Out {
    out: std::io::BufWriter<std::fs::File>,
    count: usize,
}

#[allow(clippy::too_many_arguments)]
impl Out {
    fn case(&mut self, kind: u8, a: usize, room: usize, width: usize, end: usize, seed: u64, input: &[u8], status: u8,
            size: usize, output: &[u8]) {
        writeln!(self.out, "{} {} {} {} {} {} {} {} {} {}", kind as char, a, room, width, end, seed, input.len(),
                 status, size, output.len()).unwrap();
        self.out.write_all(input).unwrap();
        self.out.write_all(output).unwrap();
        self.out.write_all(b"\n").unwrap();
        self.count += 1;
    }

    fn encodings<E: Encoding>(&mut self, a: usize, input: &[u8], room: usize) {
        let mut slice = vec![170u8; room];
        match E::encode(input, &mut slice).map(|t| t.len()) {
            Ok(size) => self.case(b'e', a, room, 0, 0, 0, input, 0, size, &slice),
            Err(_) => self.case(b'e', a, room, 0, 0, 0, input, 2, 0, &slice),
        }
        self.case(b's', a, 0, 0, 0, 0, input, 0, 0, E::encode_string(input).as_bytes());
        self.case(b'n', a, 0, 0, 0, 0, input, 0, E::encoded_len(input), &[]);
    }

    fn decodings<E: Encoding>(&mut self, a: usize, input: &[u8], room: usize) {
        let mut slice = vec![170u8; room];
        match E::decode(input, &mut slice).map(|b| b.len()) {
            Ok(size) => self.case(b'd', a, room, 0, 0, 0, input, 0, size, &slice),
            Err(e) => self.case(b'd', a, room, 0, 0, 0, input, status(e), 0, &slice),
        }
        if let Ok(text) = std::str::from_utf8(input) {
            match E::decode_vec(text) {
                Ok(bytes) => self.case(b'v', a, 0, 0, 0, 0, input, 0, 0, &bytes),
                Err(e) => self.case(b'v', a, 0, 0, 0, 0, input, status(e), 0, &[]),
            }
        }
        let mut buf = input.to_vec();
        match E::decode_in_place(&mut buf).map(|b| b.len()) {
            Ok(size) => self.case(b'p', a, 0, 0, 0, 0, input, 0, size, &buf),
            Err(_) => self.case(b'p', a, 0, 0, 0, 0, input, 1, 0, &buf),
        }
    }

    fn encoder<E: Encoding>(&mut self, a: usize, input: &[u8], room: usize, width: usize, end: usize, seed: u64) {
        let mut slice = vec![170u8; room];
        let mut random = Random { state: seed };
        let made = if width == 0 {
            Encoder::<E>::new(&mut slice)
        } else {
            Encoder::<E>::new_wrapped(&mut slice, width, ending(end))
        };
        let mut encoder = match made {
            Ok(encoder) => encoder,
            Err(e) => return self.case(b'E', a, room, width, end, seed, input, status(e), 0, &[]),
        };
        let mut calls = 1;
        let mut at = 0;
        while at < input.len() {
            let n = (random.below(9)).min(input.len() - at);
            if let Err(e) = encoder.encode(&input[at..at + n]) {
                return self.case(b'E', a, room, width, end, seed, input, status(e), calls, &[]);
            }
            calls += 1;
            at += n;
        }
        let text = if seed % 2 == 0 {
            encoder.finish().map(|t| t.as_bytes().to_vec())
        } else {
            encoder.finish_with_remaining().map(|(t, rest)| {
                assert!(t.len() + rest.len() == room);
                t.as_bytes().to_vec()
            })
        };
        match text {
            Ok(text) => self.case(b'E', a, room, width, end, seed, input, 0, text.len(), &text),
            Err(e) => self.case(b'E', a, room, width, end, seed, input, status(e), calls, &[]),
        }
    }

    fn decoder<E: Encoding>(&mut self, a: usize, input: &[u8], width: usize, seed: u64) {
        let mut random = Random { state: seed };
        let made = if width == 0 { Decoder::<E>::new(input) } else { Decoder::<E>::new_wrapped(input, width) };
        let mut decoder = match made {
            Ok(decoder) => decoder,
            Err(e) => return self.case(b'D', a, 0, width, 0, seed, input, status(e), 0, &[]),
        };
        let start = decoder.remaining_len();
        let mut read: Vec<u8> = Vec::new();
        let mut failed = 0;
        for call in 0..64 {
            if decoder.is_finished() {
                break;
            }
            if call == 1 && seed % 5 == 0 {
                let mut buf = vec![7u8; random.below(3)];
                match decoder.decode_to_end(&mut buf) {
                    Ok(bytes) => read.extend_from_slice(bytes),
                    Err(e) => failed = status(e),
                }
                if failed != 0 {
                    break;
                }
                continue;
            }
            let rem = decoder.remaining_len();
            let n = if random.below(8) == 0 { rem + random.below(3) } else { random.below(10).min(rem) };
            let mut out = vec![0u8; n];
            match decoder.decode(&mut out) {
                Ok(bytes) => read.extend_from_slice(bytes),
                Err(e) => {
                    failed = status(e);
                    break;
                }
            }
        }
        read.push(decoder.is_finished() as u8);
        read.extend_from_slice(&(decoder.remaining_len() as u64).to_le_bytes());
        self.case(b'D', a, 0, width, 0, seed, input, failed, start, &read);
    }

    #[allow(deprecated)]
    fn alphabet(&mut self, a: usize, random: &mut Random) {
        match a {
            0 => self.all::<Base64>(a, random),
            1 => self.all::<Base64Unpadded>(a, random),
            2 => self.all::<Base64Url>(a, random),
            3 => self.all::<Base64UrlUnpadded>(a, random),
            4 => self.all::<Base64Bcrypt>(a, random),
            5 => self.all::<Base64Crypt>(a, random),
            6 => self.all::<Base64ShaCrypt>(a, random),
            _ => self.all::<Base64Pbkdf2>(a, random),
        }
    }

    /// Changes a text a little: a character, a line ending, padding, the end.
    fn spoil(text: &mut Vec<u8>, random: &mut Random) {
        if text.is_empty() {
            return;
        }
        let odd = b"=\r\n AZaz09+/-_.$\x00\x80\xff";
        let at = random.below(text.len());
        match random.below(7) {
            0 => text[at] = odd[random.below(odd.len())],
            1 => text[at] = random.next() as u8,
            2 => {
                text.remove(at);
            }
            3 => text.insert(at, odd[random.below(odd.len())]),
            4 => {
                let last = text.len() - 1;
                text[last] ^= 1 << random.below(6);
            }
            5 => text.extend_from_slice([&b"\n"[..], b"\r\n", b"\r", b"="][random.below(4)]),
            _ => text.truncate(at),
        }
    }

    fn all<E: Encoding>(&mut self, a: usize, random: &mut Random) {
        // Every byte and every pair of bytes, into a slice of the right size.
        for b in 0..=255u8 {
            let room = E::encoded_len(&[b]);
            self.encodings::<E>(a, &[b], room);
        }
        for b in 0..=255u8 {
            for c in 0..=255u8 {
                let mut slice = [170u8; 4];
                let size = E::encode(&[b, c], &mut slice).unwrap().len();
                self.case(b'e', a, 4, 0, 0, 0, &[b, c], 0, size, &slice);
            }
        }
        // Every text of two characters.
        for b in 0..=255u8 {
            for c in 0..=255u8 {
                let mut slice = [170u8; 2];
                match E::decode([b, c], &mut slice).map(|r| r.len()) {
                    Ok(size) => self.case(b'd', a, 2, 0, 0, 0, &[b, c], 0, size, &slice),
                    Err(e) => self.case(b'd', a, 2, 0, 0, 0, &[b, c], status(e), 0, &slice),
                }
            }
        }
        for _ in 0..3000 {
            let len = random.below(70);
            let bytes = random.bytes(len);
            let elen = E::encoded_len(&bytes);
            let room = if random.below(4) == 0 { random.below(elen + 4) } else { elen + random.below(3) };
            self.encodings::<E>(a, &bytes, room);
            let mut text = E::encode_string(&bytes).into_bytes();
            if random.below(2) == 0 {
                Self::spoil(&mut text, random);
            }
            let dlen = len + 2;
            let room = if random.below(4) == 0 { random.below(dlen + 2) } else { len + random.below(3) };
            self.decodings::<E>(a, &text, room);
        }
        for _ in 0..3000 {
            let len = random.below(200);
            let bytes = random.bytes(len);
            let width = if random.below(3) == 0 { 0 } else { random.below(80) };
            let end = random.below(3);
            let elen = E::encoded_len(&bytes);
            let lines = elen / width.max(1) + 1;
            let room = if random.below(4) == 0 { random.below(elen + 2 * lines + 4) } else { elen + 2 * lines + 1 };
            let seed = random.next() % 1000;
            self.encoder::<E>(a, &bytes, room, width, end, seed);
            // A text that `Encoder` writes, often wrapped, with endings that may differ from line to line.
            let w = 4 + random.below(76);
            let mut buf = vec![0u8; elen + 2 * (elen / w + 1)];
            let mut text = if random.below(3) == 0 {
                E::encode_string(&bytes).into_bytes()
            } else {
                match Encoder::<E>::new_wrapped(&mut buf, w, ending(end)) {
                    Ok(mut enc) => {
                        enc.encode(&bytes).unwrap();
                        enc.finish().unwrap().as_bytes().to_vec()
                    }
                    Err(_) => Vec::new(),
                }
            };
            if random.below(4) == 0 {
                let mut mixed = Vec::new();
                for &c in text.iter() {
                    if c == b'\n' || c == b'\r' {
                        if mixed.last() != Some(&b'\r') || c == b'\r' {
                            mixed.extend_from_slice([&b"\n"[..], b"\r\n", b"\r"][random.below(3)]);
                        }
                    } else {
                        mixed.push(c);
                    }
                }
                text = mixed;
            }
            if random.below(3) == 0 {
                Self::spoil(&mut text, random);
            }
            let width = if random.below(4) == 0 { random.below(6) } else if random.below(3) == 0 { 0 } else { w };
            self.decoder::<E>(a, &text, width, random.next() % 1000);
        }
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("the path of the file to write");
    if let Some(dir) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    let file = std::fs::File::create(&path).unwrap();
    let mut out = Out { out: std::io::BufWriter::new(file), count: 0 };
    let mut random = Random { state: 0x5eed_b64c };
    for a in 0..8 {
        out.alphabet(a, &mut random);
    }
    out.out.flush().unwrap();
    eprintln!("{} cases", out.count);
}
