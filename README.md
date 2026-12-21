<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">bs58-rattle</h1>

<p align="center">
  <strong>Base58 and Base58Check, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/Nullus157/bs58-rs"><code>bs58</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20bs58%200.5.1-656%2C203%20cases-blue" alt="tested against bs58 0.5.1: 656,203 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/Nullus157/bs58-rs"><img src="https://img.shields.io/badge/port%20of-bs58-dea584?logo=rust&amp;logoColor=white" alt="port of: bs58" /></a>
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
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and nobody
> has audited this code for security. Don't use it with real private keys: how long a call takes depends on the data.
>
> The texts, the bytes, the errors and the checksums are proved. That the results are also those of the Rust crate, and
> the messages of the errors, are only tested. The targets `str`, `SmallVec`, `ArrayVec` and `SliceVec` and the `const`
> functions of the Rust crate are [missing](#what-is-missing).

Base58 writes bytes with 58 letters and digits, without those that look alike. Bitcoin addresses, Solana's keys and
IPFS's older names are such texts. All the bytes are taken as one large number, and the text is that number in base 58.
So no part of the text belongs to a part of the bytes, and code has to divide a number that can be of any length. Here
it is proved that the code gives the digits of that number, and that reading them gives the same bytes back.

```rust
use bs58::decode::Error;

assert!(bs58::encode("Hello World!").into_string() == "2NEpo7TZRRrLZSi2U");
assert!(bs58::decode("2NEpo7TZRRrLZSi2U").into_vec() == Ok(b"Hello World!".to_vec()));
assert!(bs58::encode(&[0, 0, 40, 127, 180, 205]).into_string() == "11233QC4");

assert!(bs58::decode("1230").into_vec() == Err(Error::InvalidCharacter { character: '0', index: 3 }));

let text = bs58::encode(&[1, 2, 3]).with_check_version(5).into_string();
assert!(bs58::decode(&text).with_check(Some(5)).into_vec() == Ok(vec![5, 1, 2, 3]));
```

| Claim | Basis |
|:--|:--|
| Each function gives exactly the text, the bytes or the error that the definition says, for every input and every alphabet, and nothing reads or writes memory that it shouldn't | **Proved** |
| It gives the same results as the Rust crate, in 656,203 cases | **Tested** |
| For 32 bytes, encoding is 3.5 times and decoding 2.9 times as fast as with the Rust crate | **Measured**, on one machine |

**Related work.** Others have Base58 in Rattle too:

- [LJ-XRPL/challenger](https://github.com/LJ-XRPL/challenger/tree/549d368061d4008b4b41cca9c60bc32692dae770/experimental/rattle/xrpl-base58-rattle)
  has it with the alphabet of the XRP Ledger, proved against a definition with numbers as here, and with proved round
  trips for addresses and seeds. Its code also compiles as Rust, and needs no memory from the heap.
- [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36/base58)
  has a `base58` with Bitcoin's alphabet and exact contracts. Its definition follows the steps of the code.
- [BastianMIllan/rattlesnake](https://github.com/BastianMIllan/rattlesnake/tree/e1e64daaab56727fb781c96eefd8a75c8b6f721a)
  writes Solana's keys in it, in an interpreter.

This one has the interface of the Rust crate: any alphabet, errors with their places, and the checksums of Base58Check
and CB58.

## Features

- **Proved from a definition with numbers**, for inputs of every length. The definition doesn't mention how the code
  works.
- **Any alphabet**: the four of the Rust crate, and each other list of 58 different ASCII characters. The proofs hold
  for all of them.
- **Errors are proved too**: which character is wrong, at which place, and which error comes first if there are several
  reasons.
- **Base58Check and CB58**, on a SHA-256 that is proved from FIPS 180-4.
- **Proved laws for callers**: decoding undoes encoding, encoding undoes decoding, and different bytes have different
  texts.
- **The builders of the Rust crate**, with the same names.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/bs58-rattle.git
cd bs58-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/bs58.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/bs58.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute or two more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "bs58_rattle")
local_path_override(module_name = "bs58_rattle", path = "../bs58-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@bs58_rattle//bs58",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the definition that the
contracts rest on, from [`bs58/specs/Base58.antt`](bs58/specs/Base58.antt). Texts and slices are lists of bytes, `∷`
puts one in front of a list, and `++` joins two:

```
number base [] = 0                                                     -- the highest digit comes first
number base (digit ∷ rest) = digit * base ^ length rest + number base rest

lowest_first base zero n = []                                          -- at most so many digits
lowest_first base (suc steps) n = cond (eqb n 0) [] (n % base ∷ lowest_first base steps (n / base))

digits base n = reverse (lowest_first base n n)                        -- none for 0, and no zero in front

recode from to items = replicate (leading 0 items) 0 ++ digits to (number from items)

encode alphabet bytes = symbols alphabet (recode 256 58 bytes)
decode alphabet text = recode 58 256 (values alphabet text)

read alphabet text =
    elim (first_bad alphabet 0 text) [
      | none ↦ Ok (decode alphabet text)
      | some at ↦ Err (refusal (get_or text at 0) at)
    ]
```

`leading` counts zeros in front, `symbols` and `values` go from digits to characters and back, and `first_bad` is the
place of the first character that isn't in the alphabet.

```mermaid
flowchart LR
    src["<b>bs58/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>bs58/specs</b><br/>what a text stands for"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>bs58/proofs</b><br/>answers to the goals"] --> antt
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
| `encode(…).into_string()`, `.into_vec()` | The result is `encode` of the bytes, in the alphabet of the builder |
| `encode(…).onto(…)` | A `Vec` or a `String` gets that text at its end. A slice or an array gets it at its beginning and is otherwise as it was, or the result is `BufferTooSmall`, exactly if the text is longer than the slice |
| `decode(…).into_vec()` | The result is `read` of the text: the bytes, or the first character that isn't in the alphabet with its place |
| `decode(…).onto(…)` | The same for a `Vec`, which an error leaves as it was. For a slice there is also `BufferTooSmall`, exactly if the bytes don't fit. If a character is wrong, that is so if the number before it doesn't fit, without zeros in front |
| `with_check`, `with_check_version`, `as_cb58` | The bytes that are encoded are the version, the bytes, and the first four bytes of the double SHA-256 of both, or for CB58 the last four of the single one. Decoding compares them, and gives `NoChecksum`, `InvalidChecksum` or `InvalidVersion` in this order |
| `Alphabet::new` | The alphabet, or the first character that isn't ASCII or stands there for the second time |
| `BITCOIN`, `MONERO`, `RIPPLE`, `FLICKR` | They are the four lists of the definition |

Nothing panics, and every call ends. [`bs58/specs/Lemmas/Laws.antt`](bs58/specs/Lemmas/Laws.antt) has laws for callers:

| Lemma | Says |
|:--|:--|
| `read-encode` | Decoding undoes encoding, for all bytes and every alphabet |
| `encode-read` | Encoding what was decoded gives the text again, so no two texts have the same bytes |
| `encode-once` | No two lists of bytes have the same text |
| `read-checked` | Decoding undoes encoding with each kind of check, and gives the version and the bytes |
| `alphabet-accepts`, `alphabet-accepted` | `Alphabet::new` accepts 58 ASCII characters that are all different, and nothing else |

[`example`](example) uses the first one for a function that brings a text from one alphabet to another.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`bs58/src`](bs58/src), the definition above, and that of
  [SHA-256](sha256/specs/Fips.antt). The proof checker also computes [known texts](bs58/specs/Lemmas/Laws.antt) from
  the definition.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes or what can be learnt from its timing. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `bs58` | 567 | 324 | 2,939 |
| `sha256`, from [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle) | 213 | 148 | 939 |

Most of the proofs in `bs58` are about numbers: that a list of digits with no zero at its end is the only one for its
number, and that a buffer which holds one number holds the next one after a step. The builders and the messages of the
errors are more than half of the code, and need hardly any proof.

## Design

**The number stays in base 58 while the bytes go in**, and no large number is ever made. The digits lie in the output
itself, the lowest first. For each new byte, every digit is multiplied by 256, and the carry moves on. The Rust crate
does this one byte at a time. Here seven bytes go in at once, since a digit times 256<sup>7</sup> still fits in 64 bits,
and in the other direction nine characters do:

```mermaid
flowchart LR
    in["bytes"] -- "7 at a time" --> num["<b>one number</b><br/>below 256⁷"]
    num -- "digit · 256⁷ + carry" --> low["<b>digits in the output</b><br/>the lowest first"]
    low -- "next 7" --> num
    low -- "at the end" --> zero["a digit 0 for each<br/>leading zero byte"]
    zero --> chars["digits become<br/>characters"]
    chars --> rev["turned around"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class num,low,zero,chars step
    class rev done
```

**Reading** looks each character up in a table of 128, and stops at the first that isn't in the alphabet. A check is
looked at when all the bytes are there:

```mermaid
flowchart LR
    text["text"] --> look{"in the<br/>alphabet?"}
    look -- "no" --> bad["InvalidCharacter or<br/>NonAsciiCharacter, with its place"]
    look -- "yes" --> room{"room?"}
    room -- "no" --> small["BufferTooSmall"]
    room -- "yes, up to the end" --> check{"checksum and<br/>version right?"}
    check -- "yes, or no check" --> out["the bytes"]
    check -- "no" --> wrong["NoChecksum, InvalidChecksum<br/>or InvalidVersion"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class look,room,check step
    class out done
    class bad,small,wrong bad
```

Both directions take time that grows with the square of the length, as in the Rust crate. Base58 is meant for keys and
addresses, and not for long data.

## API

| Part | Available |
|:--|:--|
| Encoding | `encode`, `with_alphabet`, `with_check`, `with_check_version`, `as_cb58`, `into_string`, `into_vec`, `onto` |
| Decoding | `decode`, `with_alphabet`, `with_check`, `as_cb58`, `into_vec`, `onto` |
| `onto` takes | `&mut [u8]`, `&mut [u8; N]`, `&mut Vec<u8>`, and for encoding also `&mut String` |
| `Alphabet` | `new`, `BITCOIN`, `MONERO`, `RIPPLE`, `FLICKR`, `DEFAULT`, and `characters`, which the Rust crate doesn't have |
| Errors | `encode::Error`, `decode::Error` and `alphabet::Error`, with `Clone`, `Copy`, `Debug`, `Display`, `PartialEq`, `std::error::Error` |

The input is anything with an `AsRef<[u8]>`: `&str`, `&[u8]`, `String`, `Vec<u8>`, arrays and references to them.

### What is missing

- The targets `str`, `SmallVec`, `ArrayVec` and `SliceVec` of `onto`.
- `into_array_const`, `into_array_const_unwrap`, `new_unwrap` and `unwrap_const`, which work while a program is
  compiled. `Alphabet::new` can be used in a constant.
- `Debug` for `Alphabet`, the features, and a `no_std` build. The checks are always there.

### What is different

- After an error, `onto` leaves a `Vec` as it was. The Rust crate leaves it with more bytes at its end.
- After an error, a slice may hold other leftovers than with the Rust crate, and no contract says which.
- The traits `EncodeTarget` and `DecodeTarget` get the bytes and the alphabet, and not a closure. That matters only to
  those who write an `impl` of their own.
- The enum `Check` is public, because the contracts mention it.

In some details the Rust crate does something else than its documentation says, and this port does what the code does.
In `InvalidChecksum`, `checksum` is the one that was worked out and `expected_checksum` the one in the text, which the
documentation has the other way round. And `onto` with a check writes the four bytes of the checksum to a slice too,
behind the bytes that it counts.

One more detail is kept. If the text has nothing but the four bytes of a checksum, a version is compared with the first of
these.

## Use it with an AI model

[`skills/bs58-rattle`](skills/bs58-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/bs58-rattle
/plugin install bs58-rattle@bs58-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/bs58-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read a Bitcoin address from the command line, and prove that one with a wrong checksum is refused.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`bs58/src`](bs58/src) | The code, with its contracts |
| [`bs58/specs`](bs58/specs) | The definition of the text, and laws for callers |
| [`bs58/proofs`](bs58/proofs) | The proofs |
| [`sha256`](sha256) | SHA-256 with its proofs, from openssl-rattle |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 656,203 cases, and compares each with what the Rust crate 0.5.1 gave: the text or the bytes,
the error with its characters and places, its message, and what a slice or a `Vec` holds then. After an error it doesn't
compare what is left in a slice. Among the cases are five alphabets with each kind of check for all lengths up to 70 and
four longer ones, with no, one, some or only zeros in front, slices that fit, that are one byte too short and that are
longer, texts with another version, a wrong checksum or a character less, each of the 256 bytes at each of 24 places,
and 1,500 texts with up to four random bytes. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- in the digits:
  - a new group is added to the wrong number
  - a highest digit of 1 is dropped
  - zeros are written as ones
  - the zeros at the end aren't counted in the length
  - the items that aren't zero are counted, and not the zeros
- in encoding:
  - leading ones are counted, and not leading zeros
  - bytes are read in base 255
  - the first digit isn't turned into a character
  - a `Vec` gets too little room for a long text
  - a `Vec` is cut at the wrong place
  - the version is always 0
  - `with_check` gives a checksum of CB58
- in decoding:
  - characters are read in base 57
  - the power of 58 that goes with a group grows by 57
  - byte 128 is taken for ASCII, which reads outside the table
  - the error for a wrong character has the number of bytes so far for its place
  - the error for a character that isn't ASCII has that number too
  - the second character of the alphabet counts as a leading zero
  - an error leaves a byte in the `Vec`
- in the checks:
  - too few bytes for a checksum give the wrong error
  - the last byte of the checksum is compared with the wrong one
  - the version is refused if it is right
  - the two checksums of an error change places
  - a checksum has a wrong byte of the hash
  - the checksum of CB58 begins one byte too early
- in the alphabets:
  - byte 128 is allowed
  - the two places of a character that comes twice change places
  - a character that isn't ASCII always has the place 0
  - another value is kept in place of each character
  - two characters of Ripple's alphabet change places

Each was refused because a contract was no longer proved, or a proof no longer fitted a value in the code. Eight more
were refused too, but they aren't counted: some proofs name the steps of the code, and those may have failed only
because a step had another name, and two bugs stopped the program that works out the constants. The sources without the bugs
build again.

The messages of the errors have no contract. The build accepted a wrong word in one and two places that were swapped in
another, and the tests found both.

</details>

## Benchmarks

One call, and the lower the better. The length is that of the bytes. `Rust` is `bs58` 0.5.1, compiled by rustc 1.97 with
LTO. Rattle always assumes a processor with AVX2, and the last column lets rustc assume it too.

| Call | Length | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `encode`, `into_string` | 8 bytes | **94.0 ns** | 149 ns | 153 ns |
| | 32 bytes | **466 ns** | 1.64 µs | 1.64 µs |
| | 256 bytes | **18.1 µs** | 111 µs | 111 µs |
| | 4 KiB | **4.38 ms** | 28.1 ms | 28.1 ms |
| `encode`, `onto` a slice | 8 bytes | **63.9 ns** | 108 ns | 110 ns |
| | 32 bytes | **409 ns** | 1.61 µs | 1.60 µs |
| | 256 bytes | **18.0 µs** | 111 µs | 111 µs |
| | 4 KiB | **4.37 ms** | 28.1 ms | 28.1 ms |
| `decode`, `into_vec` | 8 bytes | **70.3 ns** | 106 ns | 110 ns |
| | 32 bytes | **210 ns** | 618 ns | 620 ns |
| | 256 bytes | **4.68 µs** | 39.0 µs | 39.2 µs |
| | 4 KiB | **1.09 ms** | 9.92 ms | 10.0 ms |
| `decode`, `onto` a slice | 8 bytes | **40.7 ns** | 76.9 ns | 78.1 ns |
| | 32 bytes | **157 ns** | 582 ns | 582 ns |
| | 256 bytes | **4.61 µs** | 39.2 µs | 39.4 µs |
| | 4 KiB | **1.09 ms** | 9.94 ms | 9.96 ms |
| `encode`, `with_check`, `into_string` | 8 bytes | **804 ns** | 1.10 µs | 1.09 µs |
| | 32 bytes | **1.29 µs** | 2.96 µs | 2.93 µs |
| | 256 bytes | **21.0 µs** | 118 µs | 118 µs |
| | 4 KiB | **4.40 ms** | 28.2 ms | 28.2 ms |
| `decode`, `with_check`, `into_vec` | 8 bytes | **738 ns** | 988 ns | 984 ns |
| | 32 bytes | **912 ns** | 1.58 µs | 1.58 µs |
| | 256 bytes | **6.83 µs** | 42.8 µs | 42.7 µs |
| | 4 KiB | **1.11 ms** | 9.97 ms | 9.98 ms |

These are the best of 27 runs on a shared cloud machine (Intel Xeon at 2.2 GHz) with other work on it, so small
differences mean little. The bytes are random. The Rust crate takes one byte or character at a time, and here seven or
nine go in together, which is most of the difference. For short inputs with a check, most of the time goes to SHA-256 in
both. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I use it for private keys?

No, not for real ones. Bitcoin's private keys are often written in Base58Check, but here the characters are looked up in
a table, the loops end where the digits end, and reading stops at the first wrong character. So the time of a call
depends on the data, and nothing is proved about timing. The memory isn't wiped either. The Rust crate makes no promise
about this.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `bs58` there.

### Does a right checksum mean that an address is right?

No. It says that the last four bytes fit to those before them, and that is what is proved. A text with a mistake can
still have a right checksum, though rarely: for a random one the chance is one in 2<sup>32</sup>.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //bs58:bs58.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/bs58-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

bs58-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`bs58`](https://github.com/Nullus157/bs58-rs), which is under the MIT or Apache-2.0 license, as you
choose. Its authors have no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
