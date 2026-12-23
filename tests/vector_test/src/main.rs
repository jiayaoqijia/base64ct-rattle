// Copyright 2026 The base64ct-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use base64ct::{
    Base64, Base64Bcrypt, Base64Crypt, Base64Pbkdf2, Base64ShaCrypt, Base64Unpadded, Base64Url, Base64UrlUnpadded,
    Decoder, Encoder, Encoding, Error, LineEnding,
};

// The generator of tests/oracle.
struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }
}

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (usize, usize) {
    let mut i = from;
    let mut value: usize = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as usize;
        i += 1;
    }
    (value, i + 1)
}

fn status(error: Error) -> usize {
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

fn append(list: &mut Vec<u8>, bytes: &[u8]) {
    let mut i = 0;
    while i < bytes.len() {
        list.push(bytes[i]);
        i += 1;
    }
}

struct Case<'a> {
    kind: u8,
    room: usize,
    width: usize,
    end: usize,
    seed: usize,
    input: &'a [u8],
}

// What this library gives for a case: the status, the size, and the output.
fn answer<E: Encoding>(case: &Case) -> (usize, usize, Vec<u8>) {
    let input = case.input;
    let room = case.room;
    match case.kind {
        b'e' => {
            let mut slice: Vec<u8> = vec![170; room];
            let result = match E::encode(input, &mut slice) {
                Ok(text) => Ok(text.len()),
                Err(_) => Err(()),
            };
            match result {
                Ok(size) => (0, size, slice),
                Err(_) => (2, 0, slice),
            }
        }
        b's' => (0, 0, E::encode_string(input).into_bytes()),
        b'n' => (0, E::encoded_len(input), Vec::new()),
        b'd' => {
            let mut slice: Vec<u8> = vec![170; room];
            let result = match E::decode(input, &mut slice) {
                Ok(bytes) => Ok(bytes.len()),
                Err(error) => Err(error),
            };
            match result {
                Ok(size) => (0, size, slice),
                Err(error) => (status(error), 0, slice),
            }
        }
        b'v' => match std::str::from_utf8(input) {
            Ok(text) => match E::decode_vec(text) {
                Ok(bytes) => (0, 0, bytes),
                Err(error) => (status(error), 0, Vec::new()),
            },
            Err(_) => (9, 0, Vec::new()),
        },
        b'p' => {
            let mut buf: Vec<u8> = Vec::new();
            append(&mut buf, input);
            let result = match E::decode_in_place(&mut buf) {
                Ok(bytes) => Ok(bytes.len()),
                Err(_) => Err(()),
            };
            match result {
                Ok(size) => (0, size, buf),
                Err(_) => (1, 0, buf),
            }
        }
        b'E' => encoder::<E>(case),
        _ => decoder::<E>(case),
    }
}

fn encoder<E: Encoding>(case: &Case) -> (usize, usize, Vec<u8>) {
    let input = case.input;
    let room = case.room;
    let mut slice: Vec<u8> = vec![170; room];
    let mut random = Random { state: case.seed as u64 };
    let made = if case.width == 0 {
        Encoder::<E>::new(&mut slice)
    } else {
        Encoder::<E>::new_wrapped(&mut slice, case.width, ending(case.end))
    };
    let mut encoder = match made {
        Ok(encoder) => encoder,
        Err(error) => return (status(error), 0, Vec::new()),
    };
    let mut calls = 1;
    let mut at = 0;
    while at < input.len() {
        let mut n = random.below(9);
        if n > input.len() - at {
            n = input.len() - at;
        }
        if let Err(error) = encoder.encode(&input[at..at + n]) {
            return (status(error), calls, Vec::new());
        }
        calls += 1;
        at += n;
    }
    let mut text: Vec<u8> = Vec::new();
    if case.seed % 2 == 0 {
        match encoder.finish() {
            Ok(t) => append(&mut text, t.as_bytes()),
            Err(error) => return (status(error), calls, Vec::new()),
        }
    } else {
        match encoder.finish_with_remaining() {
            Ok((t, rest)) => {
                if t.len() + rest.len() != room {
                    return (8, 0, Vec::new());
                }
                append(&mut text, t.as_bytes());
            }
            Err(error) => return (status(error), calls, Vec::new()),
        }
    }
    (0, text.len(), text)
}

fn decoder<E: Encoding>(case: &Case) -> (usize, usize, Vec<u8>) {
    let input = case.input;
    let mut random = Random { state: case.seed as u64 };
    let made = if case.width == 0 { Decoder::<E>::new(input) } else { Decoder::<E>::new_wrapped(input, case.width) };
    let mut decoder = match made {
        Ok(decoder) => decoder,
        Err(error) => return (status(error), 0, Vec::new()),
    };
    let start = decoder.remaining_len();
    let mut read: Vec<u8> = Vec::new();
    let mut failed = 0;
    let mut call = 0;
    while call < 64 {
        if decoder.is_finished() {
            break;
        }
        if call == 1 && case.seed % 5 == 0 {
            let mut buf: Vec<u8> = vec![7; random.below(3)];
            match decoder.decode_to_end(&mut buf) {
                Ok(bytes) => append(&mut read, bytes),
                Err(error) => failed = status(error),
            }
            if failed != 0 {
                break;
            }
            call += 1;
            continue;
        }
        let rem = decoder.remaining_len();
        let n = if random.below(8) == 0 {
            rem + random.below(3)
        } else {
            let k = random.below(10);
            if k < rem { k } else { rem }
        };
        let mut out: Vec<u8> = vec![0; n];
        match decoder.decode(&mut out) {
            Ok(bytes) => append(&mut read, bytes),
            Err(error) => {
                failed = status(error);
                break;
            }
        }
        call += 1;
    }
    read.push(if decoder.is_finished() { 1 } else { 0 });
    let mut left = decoder.remaining_len() as u64;
    let mut k = 0;
    while k < 8 {
        read.push((left % 256) as u8);
        left /= 256;
        k += 1;
    }
    (failed, start, read)
}

fn answer_in(a: usize, case: &Case) -> (usize, usize, Vec<u8>) {
    match a {
        0 => answer::<Base64>(case),
        1 => answer::<Base64Unpadded>(case),
        2 => answer::<Base64Url>(case),
        3 => answer::<Base64UrlUnpadded>(case),
        4 => answer::<Base64Bcrypt>(case),
        5 => answer::<Base64Crypt>(case),
        6 => answer::<Base64ShaCrypt>(case),
        _ => answer::<Base64Pbkdf2>(case),
    }
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let kind = data[from];
        let (a, next) = number(&data, from + 2);
        let (room, next) = number(&data, next);
        let (width, next) = number(&data, next);
        let (end, next) = number(&data, next);
        let (seed, next) = number(&data, next);
        let (input, next) = number(&data, next);
        let (status, next) = number(&data, next);
        let (size, next) = number(&data, next);
        let (output, begin) = number(&data, next);
        let middle = begin + input;
        let stop = middle + output;
        let case = Case { kind, room, width, end, seed, input: &data[begin..middle] };
        let (got_status, got_size, list) = answer_in(a, &case);
        if got_status == status && got_size == size && list.as_slice() == &data[middle..stop] {
            passed += 1;
        } else {
            failed += 1;
            if failed <= 20 {
                println!("wrong: the case at byte {} ({}): {} {} for {} {}", from, kind as char, got_status, got_size,
                         status, size);
            }
        }
        from = stop + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
