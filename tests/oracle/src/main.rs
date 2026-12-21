// Copyright 2026 The bs58-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `bs58` 0.5.1.
//!
//! A case is a line `KIND ALPHABET CHECK VERSION ROOM INPUT STATUS A B OUTPUT`, with all numbers in base 10. INPUT and
//! OUTPUT are numbers of bytes: those of the input follow the line, then those of the output, and then a line break.
//! The kinds are:
//!
//! - `e` and `g`: `encode`, with `into_vec` and `into_string`
//! - `s`: `encode` with `onto`, to a slice of ROOM bytes that are all 170. The output is what the slice holds then, or
//!   nothing if there is an error.
//! - `v`: `encode` with `onto`, to a `Vec` that holds ROOM bytes of 170
//! - `d`: `decode` with `into_vec`
//! - `t` and `w`: `decode` with `onto`, to a slice and to a `Vec` as above
//! - `m`: `decode`, where the output is the error's text, and then what `{:?}` gives for it
//! - `a`: `Alphabet::new`
//! - `n`: `Alphabet::new`, where the output is the error's text, and then what `{:?}` gives for it
//!
//! ALPHABET is 0 for Bitcoin's, 1 for Monero's, 2 for Ripple's, 3 for Flickr's and 4 for Bitcoin's backwards. CHECK is
//! 0 for none, 1 for `with_check`, 2 for the same with VERSION, 3 for `as_cb58` and 4 for the same with VERSION.
//!
//! STATUS is 0 for `Ok`. The errors, with what A and B are:
//!
//! - 1: `BufferTooSmall`
//! - 2: `InvalidCharacter`, with the character and its index
//! - 3: `NonAsciiCharacter`, with 0 and the index
//! - 4: `InvalidChecksum`, with both checksums, their highest byte first
//! - 5: `InvalidVersion`, with both versions
//! - 6: `NoChecksum`
//! - 7: `DuplicateCharacter`, with the character, and 1000 times the first index and the second

use bs58::{alphabet, decode, encode, Alphabet};
use std::io::Write;

const BITCOIN: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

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

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }

    /// Characters of Bitcoin's alphabet, of which the first ones are often zeros.
    fn text(&mut self, len: usize) -> Vec<u8> {
        let zeros = if self.below(2) == 0 { self.below(len + 1) } else { 0 };
        (0..len).map(|i| if i < zeros { b'1' } else { BITCOIN[self.below(58)] }).collect()
    }
}

type Status = (u32, u64, u64);

fn decode_status(error: &decode::Error) -> Status {
    match *error {
        decode::Error::BufferTooSmall => (1, 0, 0),
        decode::Error::InvalidCharacter { character, index } => (2, character as u64, index as u64),
        decode::Error::NonAsciiCharacter { index } => (3, 0, index as u64),
        decode::Error::InvalidChecksum { checksum, expected_checksum } => {
            (4, u32::from_be_bytes(checksum) as u64, u32::from_be_bytes(expected_checksum) as u64)
        }
        decode::Error::InvalidVersion { ver, expected_ver } => (5, ver as u64, expected_ver as u64),
        decode::Error::NoChecksum => (6, 0, 0),
        _ => panic!("an error that this version doesn't have"),
    }
}

#[derive(Clone, Copy)]
struct Way {
    alphabet: usize,
    check: usize,
    version: u8,
}

struct Cases {
    out: std::io::BufWriter<std::fs::File>,
    alphabets: Vec<Alphabet>,
}

impl Cases {
    fn case(&mut self, kind: char, way: Way, room: usize, input: &[u8], status: Status, output: &[u8]) {
        let Way { alphabet, check, version } = way;
        let (from, to) = (input.len(), output.len());
        let (status, a, b) = status;
        writeln!(self.out, "{kind} {alphabet} {check} {version} {room} {from} {status} {a} {b} {to}").unwrap();
        self.out.write_all(input).unwrap();
        self.out.write_all(output).unwrap();
        self.out.write_all(b"\n").unwrap();
    }

    fn encoding(&mut self, way: Way, bytes: &[u8]) -> Vec<u8> {
        let alphabet = self.alphabets[way.alphabet];
        let builder = || {
            let builder = encode(bytes).with_alphabet(&alphabet);
            match way.check {
                0 => builder,
                1 => builder.with_check(),
                2 => builder.with_check_version(way.version),
                3 => builder.as_cb58(None),
                _ => builder.as_cb58(Some(way.version)),
            }
        };
        let text = builder().into_vec();
        self.case('e', way, 0, bytes, (0, 0, 0), &text);
        self.case('g', way, 0, bytes, (0, 0, 0), builder().into_string().as_bytes());
        let len = text.len();
        for room in [len, len + 1, len + 9, len.saturating_sub(1), len / 2, 0] {
            let mut slice = vec![170; room];
            match builder().onto(&mut slice[..]) {
                Ok(count) => {
                    assert_eq!(count, len);
                    self.case('s', way, room, bytes, (0, 0, 0), &slice);
                }
                Err(encode::Error::BufferTooSmall) => self.case('s', way, room, bytes, (1, 0, 0), &[]),
                Err(_) => panic!("an error that this version doesn't have"),
            }
        }
        let mut list = vec![170; 3];
        builder().onto(&mut list).unwrap();
        self.case('v', way, 3, bytes, (0, 0, 0), &list);
        text
    }

    fn decoding(&mut self, way: Way, text: &[u8]) {
        let alphabet = self.alphabets[way.alphabet];
        let builder = || {
            let builder = decode(text).with_alphabet(&alphabet);
            match way.check {
                0 => builder,
                1 => builder.with_check(None),
                2 => builder.with_check(Some(way.version)),
                3 => builder.as_cb58(None),
                _ => builder.as_cb58(Some(way.version)),
            }
        };
        let len = match builder().into_vec() {
            Ok(bytes) => {
                self.case('d', way, 0, text, (0, 0, 0), &bytes);
                bytes.len()
            }
            Err(error) => {
                self.case('d', way, 0, text, decode_status(&error), &[]);
                self.case('m', way, 0, text, decode_status(&error), format!("{error}{error:?}").as_bytes());
                text.len() * 3 / 4
            }
        };
        for room in [len, len + 1, len + 3, len + 4, len.saturating_sub(1), len / 2, 0, text.len()] {
            let mut slice = vec![170; room];
            match builder().onto(&mut slice[..]) {
                Ok(count) => {
                    assert_eq!(count, len);
                    self.case('t', way, room, text, (0, 0, 0), &slice);
                }
                Err(error) => self.case('t', way, room, text, decode_status(&error), &[]),
            }
        }
        let mut list = vec![170; 3];
        match builder().onto(&mut list) {
            Ok(_) => self.case('w', way, 3, text, (0, 0, 0), &list),
            Err(error) => self.case('w', way, 3, text, decode_status(&error), &[]),
        }
    }

    fn new_alphabet(&mut self, base: &[u8; 58]) {
        let way = Way { alphabet: 0, check: 0, version: 0 };
        let error = match Alphabet::new(base) {
            Ok(_) => return self.case('a', way, 0, base, (0, 0, 0), &[]),
            Err(error) => error,
        };
        let status = match error {
            alphabet::Error::DuplicateCharacter { character, first, second } => {
                (7, character as u64, (first * 1000 + second) as u64)
            }
            alphabet::Error::NonAsciiCharacter { index } => (3, 0, index as u64),
            _ => panic!("an error that this version doesn't have"),
        };
        self.case('a', way, 0, base, status, &[]);
        self.case('n', way, 0, base, status, format!("{error}{error:?}").as_bytes());
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut backwards = *BITCOIN;
    backwards.reverse();
    let mut cases = Cases {
        out: std::io::BufWriter::new(std::fs::File::create(path).unwrap()),
        alphabets: vec![
            *Alphabet::BITCOIN,
            *Alphabet::MONERO,
            *Alphabet::RIPPLE,
            *Alphabet::FLICKR,
            Alphabet::new(&backwards).unwrap(),
        ],
    };
    let mut random = Random { state: 20261221 };
    let plain = Way { alphabet: 0, check: 0, version: 0 };

    // The test vectors of the draft draft-msporny-base58-03, and nothing at all
    for text in ["Hello World!", "The quick brown fox jumps over the lazy dog.", "\0\0\x28\x7f"] {
        cases.encoding(plain, text.as_bytes());
    }
    cases.encoding(plain, &[0, 0, 0x28, 0x7f, 0xb4, 0xcd]);

    // Every way, for every length up to 70 and some that are longer, with zeros in front and without
    for alphabet in 0..5 {
        for check in 0..5 {
            for len in (0..=70).chain([100, 255, 256, 700]) {
                for zeros in [0, 1, random.below(len + 1), len] {
                    let way = Way { alphabet, check, version: random.next() as u8 };
                    let mut bytes = random.bytes(len);
                    bytes[..zeros.min(len)].fill(0);
                    let mut text = cases.encoding(way, &bytes);
                    cases.decoding(way, &text);
                    // Another version, another checksum, a text that is cut off, and other checks
                    let other = Way { version: way.version ^ 1, ..way };
                    cases.decoding(other, &text);
                    cases.decoding(Way { check: (check + 1) % 5, ..way }, &text);
                    if !text.is_empty() {
                        cases.decoding(way, &text[1..]);
                        cases.decoding(way, &text[..text.len() - 1]);
                        let place = random.below(text.len());
                        text[place] = text[random.below(text.len())];
                        cases.decoding(way, &text);
                    }
                }
            }
        }
    }

    // Bytes that are all 255, which make the longest texts
    for len in 0..=80 {
        cases.encoding(plain, &vec![255; len]);
        cases.decoding(plain, &vec![b'z'; len]);
    }

    // Each byte alone, and at every place of a text
    for c in 0..=255 {
        for alphabet in 0..5 {
            cases.encoding(Way { alphabet, ..plain }, &[c]);
            cases.decoding(Way { alphabet, ..plain }, &[c]);
        }
        for place in 0..24 {
            let mut text = random.text(24);
            text[place] = c;
            cases.decoding(plain, &text);
        }
    }

    // Up to four bytes that can be anything, of which the first bad one has to be found
    for len in 1..=150 {
        for count in [0, 1, 1, 2, 4] {
            let mut text = random.text(len);
            for _ in 0..count {
                text[random.below(len)] = random.next() as u8;
            }
            cases.decoding(plain, &text);
            cases.decoding(Way { check: 1, ..plain }, &text);
        }
    }
    for text in ["", "é", "1é", "日本", "0", "O", "I", "l", " 1", "1 ", "1111111111", "1111", "111", "z"] {
        for check in 0..5 {
            cases.decoding(Way { check, version: 0, ..plain }, text.as_bytes());
        }
    }

    // Alphabets: with one character replaced by each byte, and with several
    for c in 0..=255 {
        for _ in 0..4 {
            let mut base = *BITCOIN;
            base[random.below(58)] = c;
            cases.new_alphabet(&base);
        }
    }
    for _ in 0..500 {
        let mut base = *BITCOIN;
        for i in 0..58 {
            base.swap(i, random.below(58));
        }
        cases.new_alphabet(&base);
        for _ in 0..random.below(4) {
            base[random.below(58)] = random.next() as u8;
        }
        cases.new_alphabet(&base);
    }
    cases.new_alphabet(&[b'a'; 58]);
    cases.new_alphabet(&[200; 58]);
}
