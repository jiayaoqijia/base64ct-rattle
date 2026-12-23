---
name: base64ct-rattle
description: "Use base64ct-rattle, proved Base64 encoding and decoding for Rattle in eight alphabets, written without branches or tables on the data, with an Encoder and a Decoder for PEM-style lines. Use when Rattle code (.rt files) writes keys, certificates, password hashes or other secrets as Base64 or reads them, when porting Rust code that uses the `base64ct` crate, or when a proof has to say what a Base64 text stands for."
license: GPL-3.0-only
---

# base64ct-rattle

Base64 as in RFC 4648, with and without padding, in the alphabets `Base64`, `Base64Unpadded`, `Base64Url`,
`Base64UrlUnpadded`, `Base64Bcrypt`, `Base64Crypt`, `Base64ShaCrypt` and `Base64Pbkdf2`. Each is a type with the trait
`Encoding`. The contracts are proved, so your own proofs can build on them. Constant time is **not** proved: the code
has no branch or table on the data, but nothing checks the machine code, and `Decoder` branches on line endings.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `base64ct-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/base64ct-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "base64ct_rattle")
   local_path_override(module_name = "base64ct_rattle", path = "../base64ct-rattle")
   ```

3. Add `"@base64ct_rattle//base64ct"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use base64ct::{Base64, Base64Url, Decoder, Encoder, Encoding, Error, LineEnding};

let mut buf = [0u8; 64];
let text = Base64::encode(b"kiwi", &mut buf);                  // Ok("a2l3aQ==")
let url = Base64Url::encode_string(b"\xfb\xff");               // "-_8="
let part = Base64::decode("a2l3aQ==", &mut buf);               // Ok(&buf[..4])
let all = Base64::decode_vec("a2l3aQ==");                      // Ok(b"kiwi".to_vec())
let bits = Base64::decode("a2l3aR==", &mut buf);               // Err(Error::InvalidEncoding)

let mut pem = [0u8; 200];
let mut encoder = Encoder::<Base64>::new_wrapped(&mut pem, 64, LineEnding::LF)?;
encoder.encode(&key)?;                                         // may be called many times
let lines = encoder.finish()?;
let mut decoder = Decoder::<Base64>::new_wrapped(lines.as_bytes(), 64)?;
let mut back: Vec<u8> = Vec::new();
decoder.decode_to_end(&mut back)?;
```

- **`decode` is strict.** It takes a text only if `encode` writes it for some bytes: the right padding (or none, for
  an unpadded alphabet), and zero in the bits of the last character that no byte uses. `decode_in_place` doesn't test
  those bits. Use `decode` where a text must be the one that `encode` writes.
- **The errors.** `encode` gives `InvalidLengthError` if the slice is too short. `decode` gives `InvalidEncoding` for
  a padded text whose length four doesn't divide, then `InvalidLength` if the slice has no room, then
  `InvalidEncoding` for a bad character, bad padding or bits. No place is given.
- **After `InvalidEncoding`, the slice holds scrap** in the bytes that would have been written. Don't read it.
- **`Encoder::encode` on an error writes nothing** and keeps its state. An empty slice, or lines shorter than 4, give
  `InvalidLength` from `new_wrapped`.
- **`encode_string` panics** only if `4 * len` doesn't fit in a `usize`. Everything else is total.
- `Decoder` is tested against the crate, but its contract doesn't say which bytes it gives. Where a proof needs the
  bytes, read a text without line endings with `decode` or `decode_vec`.

## Prove with it

`Rattle.base64ct.specs` has the definitions, on lists of bytes. `a` is an `Alphabet`: `standard`, `standard_unpadded`,
`url`, `url_unpadded`, `bcrypt`, `crypt`, `shacrypt` or `pbkdf2`. In a contract, the alphabet of an encoding `E` is
`E-Encoding.alpha`.

| Word | Meaning |
|:--|:--|
| `encode a bytes` | The text of the bytes |
| `encoded_len padded n` | Its length; `countable n` says that `4 * n` fits in a `usize` |
| `decode a room text` | `Ok` of the bytes, or `Err` of the error, for a slice of `room` bytes |
| `decode_lax a text` | What `decode_in_place` gives: `Some` of the bytes, or `None` |
| `decoded_len n` | How many bytes `n` characters stand for |
| `pushed a s bytes`, `finished a s` | What `Encoder::encode` and `finish` make of the encoder's state `s` |

`decode` is generic, so its contract first says which list the input is:
`(text : List ℕ) × T-AsSlice.as_ref_gives src text × …`. For a `&[u8]` or a `&str` the list is `src.now`.

`Rattle.base64ct.specs.Lemmas` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `round-trip a room bytes fine fits` | `decode a room (encode a bytes) ≡ Ok bytes`, if `length bytes ≤ room` |
| `round-trip-in-place a bytes fine` | `decode_lax a (encode a bytes) ≡ Some bytes` |
| `only-encodings a room text bytes fine ok` | From `decode a room text ≡ Ok bytes`: `text ≡ encode a bytes` |

`fine : AreBytes list` says that each number is below 256; `each_byte list known.ranges.NAME-items` makes it from what
Rattle knows of a slice. [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) proves a function that encodes and
decodes with `round-trip`, in about thirty lines.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
