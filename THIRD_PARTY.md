# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `base64ct`

Copyright (c) 2018-2026 The RustCrypto Project Developers, under the [MIT](licenses/base64ct/LICENSE-MIT) or
[Apache-2.0](licenses/base64ct/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `base64ct/src/lib.rt`, `encoding.rt`, `line_ending.rt` | The interface of version 1.8.3: the names, the signatures, what each function does, the errors and their messages, and the steps of `decode`, `decode_in_place`, `encode` and the last check of a text |
| `base64ct/src/alphabet.rt` | The eight alphabets, and the arithmetic of their characters, which the crate takes from Steve Thomas's ConstTimeEncoding |
| `base64ct/src/encoder.rt`, `decoder.rt` | The steps of `Encoder`, `Decoder`, `LineWrapper` and `LineReader`, with places in the slice in place of slices |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Parts of another port

`base64ct/proofs/Slices.antt` has a lemma adapted from [base16ct-rattle](https://github.com/jiayaoqijia/base16ct-rattle)
at commit `563d94e`, which is under the same license and has the same authors. The pages, the benchmark's frame and
the files under `.github` follow those of that repository.

## The definition

`base64ct/specs/Rfc.antt` follows sections 4 and 5 of [RFC 4648](https://www.rfc-editor.org/rfc/rfc4648), by S.
Josefsson, for the alphabets of `Base64` and `Base64Url`. It copies no text from there. The other alphabets follow the
documentation of the crate.

## The random numbers of the tests

`tests/oracle/src/main.rs` and `tests/vector_test/src/main.rs` have SplitMix64, by Sebastiano Vigna, which is in the
public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
