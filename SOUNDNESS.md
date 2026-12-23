# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Encoding gives exactly the text of the bytes**, for every slice of bytes, in each of the eight alphabets. The
contracts are in [`base64ct/src/encoding.rt`](base64ct/src/encoding.rt), and the text is defined in
[`base64ct/specs/Rfc.antt`](base64ct/specs/Rfc.antt), with the alphabets in
[`Alphabets.antt`](base64ct/specs/Alphabets.antt). If the slice is too short, or `4 * len` doesn't fit in a `usize`,
the error is `InvalidLengthError` and the slice stays as it was.

**Decoding gives exactly the bytes, or exactly the error.** `decode` and `decode_vec` give what `decode` of the
definition gives. It tests the length of a padded text, then the room, then the characters and the padding, then the
last group, so each error is the one that the crate gives. `decode_in_place` gives `decode_lax`, the same without the
last check of the unused bits.

**Decoding undoes encoding, and `decode` takes no other text.**
[`base64ct/specs/Lemmas`](base64ct/specs/Lemmas/Laws.antt) proves `round-trip`, `round-trip-in-place` and
`only-encodings` for every alphabet that meets the laws of `Alphabet`, and the eight of the crate are proved to meet
them.

**A slice is left as the contract says**, also after an error: it keeps its length, and after the bytes that may be
written it is as it was.

**`Encoder` writes exactly the text.** After each call, what the slice holds and what the encoder keeps is `pushed` of
[`base64ct/specs/Stream.antt`](base64ct/specs/Stream.antt), and `finish` gives `finished`: the text of `encode`, with a
line ending where a line is full. When it doesn't fit, the error is `InvalidLength`, and the encoder is as it was.

**`Decoder` never panics and never overflows**, every call ends, and `remaining_len` is smaller by the length of each
slice that `decode` fills. Its constructors give `InvalidLength` for an empty text or lines shorter than 4.

**No function panics, and every call ends.** The library is marked `#![total]`. The one exception is `encode_string`,
which panics, as in the crate, only if `4 * len` doesn't fit in a `usize`.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- Three calls are `unsafe`: they make a `&str` or a `String` of a text without checking it. The build asks for a proof
  that the text is valid UTF-8, and has it, since every character is ASCII. No crate calls foreign code, sets
  `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does the time depend on the data? | **Nothing is proved or measured.** The source has no branch, early end or table lookup on the bytes or the characters of a text, as in the crate, but nothing checks the machine code, and the compiler may add branches. `Decoder` branches on where the line endings are |
| Which bytes does `Decoder` give? | It is tested against the crate. The contracts say only what is above |
| Is an error's message right? | It has no contract. The messages are those of the crate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 1,245,511 cases give the same results. The contracts say nothing of the crate |
| What if the input to `decode` is of a type of your own, with an `AsRef<[u8]>`? | The contract speaks of the bytes that its `as_ref_gives` allows. If you leave that out, the contract says little |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of the text.** `Rfc.antt` is about 200 lines, and the alphabets and the lines of `Encoder` about
  100 more. The laws of `Alphabet` are checked for each of the eight, by trying every value and every character.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
