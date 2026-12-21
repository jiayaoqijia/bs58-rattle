---
name: bs58-rattle
description: "Use bs58-rattle, proved Base58 and Base58Check encoding and decoding for Rattle. Use when Rattle code (.rt files) writes bytes as Base58 text or reads it, such as Bitcoin addresses, Solana keys, Ripple addresses and CB58, when porting Rust code that uses the `bs58` crate, or when a proof has to say what a Base58 text stands for."
license: GPL-3.0-only
---

# bs58-rattle

Base58 in any alphabet, with the checksums of Base58Check and CB58. Its contracts are proved, so your own proofs can
build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `bs58-rattle`. If there is none, clone `https://github.com/jiayaoqijia/bs58-rattle.git` beside
   the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "bs58_rattle")
   local_path_override(module_name = "bs58_rattle", path = "../bs58-rattle")
   ```

3. Add `"@bs58_rattle//bs58"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use bs58::decode::Error;
use bs58::Alphabet;

let text = bs58::encode("Hello World!").into_string();          // "2NEpo7TZRRrLZSi2U"
let bytes = bs58::decode("2NEpo7TZRRrLZSi2U").into_vec();       // Ok(b"Hello World!".to_vec())
let other = bs58::encode(&[1, 2, 3]).with_alphabet(Alphabet::RIPPLE).into_string();

let mut buffer = [0xFF; 8];
let count = bs58::decode("11233QC4").onto(&mut buffer);         // Ok(6), and the last two bytes are still 0xFF

let address = bs58::encode(&[1, 2, 3]).with_check_version(5).into_string();
let inside = bs58::decode(&address).with_check(Some(5)).into_vec();     // Ok(vec![5, 1, 2, 3])
```

- **The alphabet** is Bitcoin's unless you call `with_alphabet`. There are `BITCOIN`, `MONERO`, `RIPPLE` and `FLICKR`,
  and `Alphabet::new(&[u8; 58])` makes others.
- **`onto`** takes `&mut [u8]`, `&mut [u8; N]` and `&mut Vec<u8>`, and for encoding also `&mut String`. A `Vec` and a
  `String` get the result at their end, and a slice or an array at its beginning.
- **With a check, a slice needs room for the four bytes of the checksum too**, also for decoding. They are written
  behind the bytes that are counted.
- **The version is part of what is decoded**, as in the Rust crate. Take the first byte away if you don't want it.
- **Spaces and line breaks are wrong characters.** Take them away first.
- **Errors of decoding**: the first wrong character comes first, then the checksum, then the version. The `index` counts
  bytes. After an error a `Vec` is as it was, and a slice may hold anything.
- **Time grows with the square of the length.** Limit the length of texts that come from others.
- **It isn't for real private keys**, since the time of a call depends on the data.
- **`into_array_const` and the other `const` functions of the Rust crate are missing.** Write `onto(&mut array)`.

## Prove with it

`Rattle.bs58.specs` has the definitions, on lists of bytes:

| Word | Meaning |
|:--|:--|
| `encode alphabet bytes` | The text of the bytes |
| `read alphabet text` | `Ok` of the bytes, or `Err` of the first character that isn't in the alphabet |
| `decode alphabet text` | The bytes, if all characters are in the alphabet |
| `checked check bytes` | The version, the bytes and their checksum, or just the bytes for `Disabled` |
| `then_unchecked check result` | The result without the checksum, or an error if that or the version is wrong |
| `new_alphabet characters` | What `Alphabet::new` gives |
| `IsAlphabet characters` | 58 different ASCII characters |
| `bitcoin`, `monero`, `ripple`, `flickr` | The alphabets |
| `number base digits` | The number that digits stand for, the highest first |

`Rattle.bs58.types` has `Check`, with `Disabled`, `Enabled` and `CB58`, and the errors.

A builder's contract speaks of its fields, `input`, `alpha` and `check`. So a proof goes through the calls in order:

| After | The fact is |
|:--|:--|
| `bs58::encode(input)` | `(result.input ≡ input) × (result.alpha.now ≡ bitcoin) × (result.check ≡ Disabled)` |
| `.with_alphabet(alpha)` | The same with `result.alpha.now ≡ alpha.now`, and the other two are those of `self` |
| `.into_vec()` of `encode` | `(bytes : List ℕ) × as_ref_gives self.input bytes × (result ≡ encode self.alpha.now (checked self.check bytes))` |
| `.into_vec()` of `decode` | `(text : List ℕ) × as_ref_gives self.input text × (result ≡ then_unchecked self.check (read self.alpha.now text))` |

For a `&str` or a slice, `as_ref_gives` says that the list is `.now`.

`Rattle.bs58.specs.Lemmas.Laws` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `read-encode alphabet bytes is small` | `read alphabet (encode alphabet bytes) ≡ Ok bytes`, where `small : Below 256 bytes` |
| `encode-read alphabet text bytes is ok` | `encode alphabet bytes ≡ text`, if `read alphabet text ≡ Ok bytes` |
| `encode-once alphabet xs ys is small small' same` | `xs ≡ ys`, if their texts are the same |
| `read-checked alphabet bytes check is small version-small` | Decoding with a check undoes encoding with it, and gives the version and the bytes |
| `encode-plain`, `read-plain` | What the builders promise if the check is `Disabled`, without `checked` and `then_unchecked` |
| `alphabet-accepts`, `alphabet-accepted` | When `new_alphabet characters ≡ Ok characters` |
| `bitcoin-is`, `monero-is`, `ripple-is`, `flickr-is` | `IsAlphabet` of each |

`is` is always `IsAlphabet alphabet`. For an `Alphabet` of which nothing is known, a call of `alpha.characters()`
ensures that it has 58 characters which `new_alphabet` accepts. `each-below` in `Rattle.bs58.specs.Lemmas.Lists` turns
what Rattle knows of the items of a `Vec<u8>` into `Below 256`.

[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) uses `read-encode` after a `match`, and shows how to go
through the calls of a builder.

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
