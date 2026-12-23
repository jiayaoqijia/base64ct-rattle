<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">base64ct-rattle</h1>

<p align="center">
  <strong>Base64 without branches or tables on the data, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/RustCrypto/formats/tree/master/base64ct"><code>base64ct</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-3%20calls%2C%20proved-brightgreen" alt="unsafe: 3 calls, proved" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20base64ct%201.8.3-1%2C245%2C511%20cases-blue" alt="tested against base64ct 1.8.3: 1,245,511 cases" /></a>
  <img src="https://img.shields.io/badge/constant%20time-not%20proved-orange" alt="constant time: not proved" />
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/RustCrypto/formats/tree/master/base64ct"><img src="https://img.shields.io/badge/port%20of-base64ct-dea584?logo=rust&amp;logoColor=white" alt="port of: base64ct" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> - **Proved, for every input:** `encode`, `encode_string`, `encoded_len`, `decode`, `decode_vec` and
>   `decode_in_place` give exactly the text, the bytes or the error of a short definition, in all eight alphabets.
>   Decoding gives back what was encoded, and `decode` takes no other text: the bits that no byte uses must be zero,
>   and the padding must be the right one. `Encoder` writes exactly the text of the definition, with lines wrapped or
>   not, and says exactly when it runs out of room.
> - **Only tested:** what `Decoder` gives. Its proofs say that it never panics or overflows, that every call ends,
>   and how many bytes are left, but not which bytes it gives. 1,245,511 cases compare it and all the rest with the
>   Rust crate.
> - **Missing:** `std::io::Read` for `Decoder` and `std::io::Write` for `Encoder`, and a `no_std` build.
> - **Limits:** constant time is not proved, nor measured. The source has no branch, early end or table lookup that
>   depends on the bytes or on the characters of a text, as in the crate, but the compiler and the processor decide
>   what runs. `Decoder` looks for line endings with branches on `\r` and `\n`, as the crate does. Decoding and the
>   `Encoder` are up to 2.8 times slower than the Rust crate ([Benchmarks](#benchmarks)).

Keys, certificates and password hashes are often written in Base64. The Rust crate `base64ct` writes and reads it with
arithmetic in place of branches and tables, so that the time should not tell an attacker what the text is. This port
has the same eight alphabets, the same `Encoding` trait, the same `Encoder` and `Decoder` for text in lines as PEM has
it, and the same arithmetic. It is proved that each function gives exactly what a short definition says, that decoding
gives back what was encoded, and that `decode` accepts exactly the texts that `encode` can write.

```rust
use base64ct::{Base64, Base64Unpadded, Base64Url, Encoding, Error};

let raw = b"\x00\xffhello, world";
let mut buf = [0u8; 64];

assert!(Base64::encode(raw, &mut buf) == Ok("AP9oZWxsbywgd29ybGQ="));
assert!(Base64Unpadded::encode_string(raw) == "AP9oZWxsbywgd29ybGQ");
assert!(Base64Url::encode_string(b"\xfb\xff") == "-_8=");
assert!(Base64::decode("AP9oZWxsbywgd29ybGQ=", &mut buf) == Ok(&raw[..]));

assert!(Base64::decode("AP9oZWxsbywgd29ybGR=", &mut buf) == Err(Error::InvalidEncoding)); // unused bits
assert!(Base64::decode("AP9oZWxsbywgd29ybGQ", &mut buf) == Err(Error::InvalidEncoding));  // no padding
assert!(Base64::decode("AP9oZWxsbywgd29ybGQ=", &mut buf[..3]) == Err(Error::InvalidLength));
```

| Claim | Basis |
|:--|:--|
| Each function of `Encoding` gives exactly the text, the bytes or the error of the definition, leaves the slice as the contract says, and reads or writes no memory that it shouldn't | **Proved**, for every input |
| Decoding undoes encoding, and `decode` takes only the texts that `encode` writes | **Proved** |
| `Encoder` writes the text of all the bytes that it was given, in lines if asked, or gives `InvalidLength` and stays as it was | **Proved** |
| `Decoder` never panics or overflows, ends, and counts the bytes that are left | **Proved** |
| `Decoder` gives the bytes of the text | **Tested**: the same as the Rust crate in every case |
| It gives the same results as the Rust crate in 1,245,511 cases | **Tested** |
| No branch or table lookup depends on the data | **No claim**: the source is written that way, and nothing checks the machine code |

## Features

- **All eight alphabets** of the crate: `Base64` and `Base64Url` of RFC 4648, with and without padding, and those of
  bcrypt, crypt(3), SHA-crypt and PBKDF2's modular crypt format. The proof checker tries all 64 values and all 256
  characters of each.
- **The crate's arithmetic.** A character is found from its value, and a value from its character, by subtractions,
  shifts and masks, without a table. The `=` of padding is found in the same way.
- **Strict decoding, proved.** A text is taken if and only if it is the text that `encode` writes for some bytes. The
  bits of the last character that no byte uses must be zero, and the padding must be there and be right.
- **PEM-style lines.** `Encoder::new_wrapped` writes lines of any width from 4 up, with `\n`, `\r` or `\r\n`, and
  `Decoder::new_wrapped` reads them.
- **The interface of the Rust crate**: the `Encoding` trait, the eight types, `Encoder`, `Decoder`, `LineEnding`,
  `Error`, `InvalidLengthError` and `InvalidEncodingError`.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. The tests and the benchmarks in Rust need Rust 1.85 or newer, for the crate.

All of it, from Rattle to the benchmarks. Clone Rattle, build it, get this repository beside it, check every proof,
and run the tests:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/base64ct-rattle.git
cd base64ct-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/base64ct.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/base64ct.txt

# Compare the speed with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release --target-dir target-avx2)
```

The first build also checks the proofs of Rattle's standard library, which took about 25 minutes here. This library's
own proofs take about ten minutes more on 8 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "base64ct_rattle")
local_path_override(module_name = "base64ct_rattle", path = "../base64ct-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@base64ct_rattle//base64ct",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the definition that the
contracts rest on, from [`base64ct/specs/Rfc.antt`](base64ct/specs/Rfc.antt), shortened. Texts and slices are lists of
bytes, and an alphabet gives the character `sym v` of each value `v` below 64, and the value of each character, or 64
for one that isn't in it:

```
quad a b0 b1 b2 = map a.sym (sixes a.lsb b0 b1 b2)          -- the four characters of three bytes

encode a [] = []
encode a [b0] = take 2 (quad a b0 0 0) ++ (if a.padded then "==" else "")
encode a [b0, b1] = take 3 (quad a b0 b1 0) ++ (if a.padded then "=" else "")
encode a (b0 ∷ b1 ∷ b2 ∷ rest) = quad a b0 b1 b2 ++ encode a rest

raw a text = …              -- the bytes of the characters, three for each four, whether or not they are right
unpad a text = …            -- the text without its padding, as the crate finds it

decode a room text =
    if a.padded and length text % 4 ≠ 0 then Err InvalidEncoding
    else if room < decoded_len (length (unpad a text)) then Err InvalidLength
    else if groups_ok a text and last_matches a text (raw a (unpad a text)) then Ok (raw a (unpad a text))
    else Err InvalidEncoding
```

`groups_ok` says that every character is of the alphabet and that the padding agrees with itself. `last_matches` is the
crate's last check: the last group of the text is the one that `encode` writes for the last bytes. The order of the
tests is the crate's, so each error is the one that the crate gives. The alphabets are in
[`base64ct/specs/Alphabets.antt`](base64ct/specs/Alphabets.antt), with a proof for each that its two directions agree.

```mermaid
flowchart LR
    src["<b>base64ct/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>base64ct/specs</b><br/>what a text stands for"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>base64ct/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `encode` | If `4 * len` fits in a `usize` and the slice has room, its start holds `encode a` of the bytes, the result is that part as a `&str`, and the rest is as it was. Otherwise the result is `InvalidLengthError`, and the slice is as it was |
| `encode_string` | The result is `encode a` of the bytes. It panics only if `4 * len` doesn't fit in a `usize` |
| `encoded_len` | The length of that text, or 0 if `4 * len` doesn't fit, as in the crate |
| `decode` | The result is `decode a room text`: the start of the slice with the bytes, or the error. The slice keeps its length, and after the bytes it is as it was |
| `decode_vec` | The result is `decode a` with room for exactly the bytes |
| `decode_in_place` | The result is `decode_lax a` of the text: as `decode`, but without the last check of the unused bits. The bytes are those of `decode` with those bits cleared |
| `Encoder::new`, `new_wrapped` | `InvalidLength` for an empty slice or lines shorter than 4, and else an encoder with nothing written |
| `Encoder::encode` | Writes the text of every whole group of three that the bytes waiting and the new bytes make, with a line ending where a line is full, and keeps the rest waiting. If that doesn't fit, `InvalidLength`, and the encoder is as it was |
| `Encoder::finish`, `finish_with_remaining` | The whole text, with that of the bytes still waiting, and the rest of the slice; or `InvalidLength` if it doesn't fit |
| `Decoder::new`, `new_wrapped` | `InvalidLength` for an empty text or lines shorter than 4 |
| `Decoder::decode`, `decode_to_end` | Never panic and always end. `decode` fills the slice, or gives an error; then `remaining_len` is smaller by its length. `decode_to_end` appends the bytes to the vector |

The Encoder's text is `put_text` of [`base64ct/specs/Stream.antt`](base64ct/specs/Stream.antt): the text of `encode`,
four characters at a time, with the line ending put in where a line is full. The library is marked `#![total]`: no
function but `encode_string` panics, and every call ends.
[`base64ct/specs/Lemmas`](base64ct/specs/Lemmas/Laws.antt) has the laws for callers:

| Lemma | Says |
|:--|:--|
| `round-trip a room bytes` | `decode a room (encode a bytes) ≡ Ok bytes` for every alphabet, if the room is enough |
| `round-trip-in-place a bytes` | `decode_lax a (encode a bytes) ≡ Some bytes` |
| `only-encodings a room text bytes` | From `decode a room text ≡ Ok bytes`: `text ≡ encode a bytes`. So no two texts give the same bytes |

[`example`](example) uses `round-trip` to prove that a function which encodes and decodes always gives back its bytes.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`base64ct/src`](base64ct/src), and the definition above.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes or what can be learnt from its timing, which is what the crate is
for. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 1,098 | 659 | 2,976 |

The arithmetic of the alphabets needs no work by hand: the proof checker computes it for every value and character.
Most of the proof is about the last group, the padding and the bits that no byte uses, which `only-encodings` needs,
and about the slice that the Encoder fills a group at a time.

## Design

**Writing.** Three bytes are four values of six bits. A value becomes its character by adding the code of the first
character, and then a fixed offset for each range that it is past: `(threshold - v) >> 8` is all ones exactly when `v`
is above the threshold, and masks the offset. bcrypt and crypt(3) put their ranges in another order, and their offsets
are tested on the character found so far. A last group of one or two bytes is filled with zeros, and gets `==` or `=`
if the alphabet pads, chosen with a mask.

**Reading.** A character is tested against each range with two subtractions, and the mask keeps its value there. The
sum over the ranges, from 65535, is the value, or more than 63 for a character in none of them. The four values of a
group give three bytes, and the high bits of their sum say whether one was bad; those bits are joined over the whole
text with `|`, and looked at once, at the end.

```mermaid
flowchart LR
    t["the text"] --> p["<b>padding</b><br/>is_pad of the last two,<br/>with masks"]
    p --> g["<b>groups of four</b><br/>values by masked ranges"]
    g --> e["<b>error bits</b><br/>joined with |"]
    g --> b["the bytes,<br/>into the slice"]
    e --> l["<b>last group</b><br/>encode the last bytes again<br/>and compare"]
    b --> l
    l --> ok["Ok"]
    l --> bad["InvalidEncoding"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef wrong fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class p,g,e,l step
    class ok done
    class bad wrong
```

**The last check.** After the bytes are written, the crate encodes the last bytes again and compares the text with the
last group. That is how the bits that no byte uses, and the padding, are checked, and this port does the same. The
comparison runs over the whole group, without an early end.

**Lines.** `Encoder` keeps up to two bytes that wait for a group, and how much of the current line is left. When a
group runs past the end of a line, the line ending goes in between its characters. `Decoder` finds where each line
ends as the crate does: it tests the character after `width` of them, and the last ones of the text, for `\r` and
`\n`. These branches depend on where the line endings are, and on whether a text has one there.

**Errors leave the encoder as it was.** When the text of new bytes doesn't fit, `Encoder::encode` gives
`InvalidLength` before it writes anything, and keeps the bytes that wait, so the contract can say exactly what the
encoder holds. Each `&str` is made without a check at run time: the proof shows that the text is ASCII. Checked
arithmetic and `?` are written as tests that give `InvalidLength`.

## API

| Part | Available |
|:--|:--|
| `Encoding` | `encode`, `encode_string`, `encoded_len`, `decode`, `decode_vec`, `decode_in_place` |
| Encodings | `Base64`, `Base64Unpadded`, `Base64Url`, `Base64UrlUnpadded`, `Base64Bcrypt`, `Base64Crypt`, `Base64ShaCrypt`, `Base64Pbkdf2` |
| `Encoder` | `new`, `new_wrapped`, `encode`, `position`, `finish`, `finish_with_remaining` |
| `Decoder` | `new`, `new_wrapped`, `decode`, `decode_to_end`, `remaining_len`, `is_finished` |
| `LineEnding` | `CR`, `LF`, `CRLF`, with `len` |
| Errors | `Error` (`InvalidEncoding`, `InvalidLength`), `InvalidEncodingError`, `InvalidLengthError`, with `Clone`, `Copy`, `Debug`, `Display`, `PartialEq`, `Eq`, `std::error::Error`, and `From` of the two into `Error` |

`decode` takes what can be seen as a slice of bytes and be copied: `&str`, `&[u8]`, `&String`, `&Vec<u8>`, arrays and
references to them.

### What is missing

- `std::io::Read` for `Decoder`, and `std::io::Write` for `Encoder`.
- `From<core::str::Utf8Error> for Error` and `From<Error> for std::io::Error`.
- A `no_std` build, and the `Alphabet` trait for alphabets of your own. Write a new `Encoding` instead.
- A proof of what `Decoder` gives. It is tested.
- A proof about time. See the box at the top.

## Use it with an AI model

[`skills/base64ct-rattle`](skills/base64ct-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/base64ct-rattle
/plugin install base64ct-rattle@base64ct-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/base64ct-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read a 32-byte key from a PEM file in Base64, and prove that a key written back gives the same text.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`base64ct/src`](base64ct/src) | The code, with its contracts |
| [`base64ct/specs`](base64ct/specs) | The definition of the text, and laws for callers |
| [`base64ct/proofs`](base64ct/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 1,245,511 cases, and compares each with what the Rust crate 1.8.3 gave: the status, the
size, and the whole slice afterwards, which is filled with 170 before each call. In each of the eight alphabets there
are every byte and every pair of bytes, encoded; every text of two characters, decoded into a slice, into a `Vec` and
in place; and 3,000 random byte strings of up to 69 bytes, with slices of the right size, a little too large and too
small, whose texts are decoded too. Half of those texts are spoilt in one place: a character, a line ending, the
padding, the unused bits of the last character, or the end. Then 3,000 byte strings of up to 199 bytes go to `Encoder`
in random pieces, in lines of random width with each of the three line endings, and `Decoder` reads such texts, some
with mixed line endings and a third of them spoilt, in pieces of random size and with `decode_to_end`. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>Fourteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `encode` refuses every slice
- `encode` and `encode_string` write each whole group one place too late
- `encoded_len` counts padding for an alphabet without it, and none for one with it
- `decode` takes a slice one byte too short
- `decode` forgets the error of padding that doesn't agree with itself
- `decode_vec` makes room for half of the bytes only
- `decode_in_place` forgets the error of padding that doesn't agree with itself
- the length of the bytes of a text counts a byte for a last single character
- `<` counts as padding too
- `Encoder::encode` drops the bytes that wait when the text doesn't fit
- `Encoder::finish` writes one character too many for a last group without padding
- `Encoder::new_wrapped` takes lines of 3 characters
- `Decoder::new_wrapped` takes lines of 3 characters
- `Decoder::decode` counts half of the bytes that it gives

Each time the build stopped with a goal that was open or false for some value, and made no executable. Bugs that the
build refused only because a proof no longer fit the code aren't counted.

</details>

## Benchmarks

One call, and the lower the better. The length is that of the bytes, so a text has a third more characters. `Rust`
is `base64ct` 1.8.3, compiled by rustc 1.97 with LTO. Rattle always assumes a processor with AVX2, and the last column
lets rustc assume it too. Each figure is the best of three runs of nine, with `Base64`.

| Call | Length | This port | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `encode` | 8 bytes | 30.7 ns | 21.3 ns | 34 ns |
| `encode_string` | 8 bytes | 42.5 ns | 39.1 ns | 50.2 ns |
| `decode` | 8 bytes | 73.9 ns | 66.4 ns | 74.4 ns |
| `decode_vec` | 8 bytes | 87.6 ns | 115 ns | 105 ns |
| `Encoder`, lines of 64 | 8 bytes | 42.1 ns | 89.5 ns | 57.4 ns |
| `Decoder`, lines of 64 | 8 bytes | 170 ns | 180 ns | 238 ns |
| `encode` | 32 bytes | 107 ns | 46.7 ns | 66.6 ns |
| `encode_string` | 32 bytes | 141 ns | 92.1 ns | 93.3 ns |
| `decode` | 32 bytes | 219 ns | 122 ns | 118 ns |
| `decode_vec` | 32 bytes | 250 ns | 141 ns | 132 ns |
| `Encoder`, lines of 64 | 32 bytes | 149 ns | 83.4 ns | 82.2 ns |
| `Decoder`, lines of 64 | 32 bytes | 320 ns | 240 ns | 228 ns |
| `encode` | 1 KiB | 430 ns | 611 ns | 340 ns |
| `encode_string` | 1 KiB | 464 ns | 913 ns | 371 ns |
| `decode` | 1 KiB | 6.36 µs | 2.52 µs | 2.43 µs |
| `decode_vec` | 1 KiB | 6.49 µs | 2.57 µs | 2.47 µs |
| `Encoder`, lines of 64 | 1 KiB | 4.79 µs | 1.72 µs | 2.06 µs |
| `Decoder`, lines of 64 | 1 KiB | 8.5 µs | 4.14 µs | 4.38 µs |
| `encode` | 1 MiB | 382 µs | 786 µs | 311 µs |
| `encode_string` | 1 MiB | 421 µs | 842 µs | 361 µs |
| `decode` | 1 MiB | 6.42 ms | 4.03 ms | 3.23 ms |
| `decode_vec` | 1 MiB | 6.42 ms | 2.59 ms | 3.28 ms |
| `Encoder`, lines of 64 | 1 MiB | 4.75 ms | 2.06 ms | 2.13 ms |
| `Decoder`, lines of 64 | 1 MiB | 8.53 ms | 4.84 ms | 5.78 ms |

For 8 bytes the times are close. From 32 bytes on, decoding is 1.6 to 2.6 times slower than the Rust crate, and the
`Encoder` 1.8 to 2.8 times. Encoding into a slice from 1 KiB on is faster than Rust as rustc builds it by default, and
1.2 to 1.3 times slower than Rust with AVX2. Neither has SIMD code of its own.

## FAQ

**Is it constant time?** Not proved. The source has no branch, early end or table lookup on the bytes or the
characters, as in the crate, but the compiler and the processor decide what runs. If that matters, check the machine
code of your build and measure it. `Decoder` branches on where the line endings are.

**Why does a bad text still change my slice?** The crate writes every group before it looks at the error, so that the
time doesn't depend on where the bad character is. This port does the same, and the contract says which bytes are
written. Throw the slice away after an error.

**Why is `decode_in_place` less strict than `decode`?** It keeps the results of the interface, so that a program can
move from one to the other. Its contract says exactly what it takes: `decode_lax`. Use `decode` where a text must be
the one that `encode` writes.

**Which of the crate's advisories does this rule out?** RustSec lists none for `base64ct`.

## Security

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/base64ct-rattle/security/advisories/new)
and not in a public issue. [SECURITY.md](SECURITY.md) says more.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) says how to build, test and propose a change.

## License and credits

GPL-3.0-only, see [LICENSE](LICENSE). The interface and the arithmetic are those of the Rust crate
[`base64ct`](https://github.com/RustCrypto/formats/tree/master/base64ct) by the RustCrypto developers, under MIT or
Apache-2.0, whose notices are in [`licenses/base64ct`](licenses/base64ct). [THIRD_PARTY.md](THIRD_PARTY.md) has the
details.
