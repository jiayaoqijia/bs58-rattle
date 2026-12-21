# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `bs58`

Copyright (c) 2016 The roaring-rs developers, as its license file says, under the [MIT](licenses/bs58/LICENSE-MIT) or
[Apache-2.0](licenses/bs58/LICENSE-APACHE) license, as you choose. Its source is at
[Nullus157/bs58-rs](https://github.com/Nullus157/bs58-rs).

| Files | Follow |
|:--|:--|
| `bs58/src/lib.rt`, `alphabet.rt`, `encode.rt`, `decode.rt` | The interface of version 0.5.1, in its `src`: the names, the signatures, what each function does and the text of each error |
| `bs58/src/digits.rt`, and the loops of `encode.rt` and `decode.rt` | Its method, with the digits in the output and the lowest first. Taking several bytes or characters at once is new |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## SHA-256, from openssl-rattle

The folder `sha256` is `crypto/sha256` of [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle), unchanged, as
commit `0b4a2e3a36cb7e89bdf59c57d762171b687a1cd4` left it. It is under the GPL-3.0 like the rest. Its interface follows
OpenSSL, copyright (c) The OpenSSL Project Authors, under the [Apache License 2.0](licenses/openssl/LICENSE).

## The definitions

`bs58/specs/Base58.antt` was written for this port. It copies no text from elsewhere. Two of the known texts in
`bs58/specs/Lemmas/Laws.antt` and in the tests are the test vectors of the Internet-Draft
[draft-msporny-base58-03](https://datatracker.ietf.org/doc/html/draft-msporny-base58-03), by S. Nakamoto and M. Sporny.
`sha256/specs/Fips.antt` follows FIPS 180-4.

## Base58 elsewhere in Rattle

The [README](README.md) names three other projects that have it. Nothing here comes from them.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
