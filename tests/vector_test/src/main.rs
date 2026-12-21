// Copyright 2026 The bs58-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use bs58::Alphabet;

type Status = (usize, usize, usize);

const FINE: Status = (0, 0, 0);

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

fn joined(bytes: &[u8; 4]) -> usize {
    ((bytes[0] as usize) << 24) + ((bytes[1] as usize) << 16) + ((bytes[2] as usize) << 8) + bytes[3] as usize
}

// The numbers that stand for an error in the file.
fn numbers(error: &bs58::decode::Error) -> Status {
    match *error {
        bs58::decode::Error::BufferTooSmall => (1, 0, 0),
        bs58::decode::Error::InvalidCharacter { character, index } => (2, character as u32 as usize, index),
        bs58::decode::Error::NonAsciiCharacter { index } => (3, 0, index),
        bs58::decode::Error::InvalidChecksum { checksum, expected_checksum } => {
            (4, joined(&checksum), joined(&expected_checksum))
        }
        bs58::decode::Error::InvalidVersion { ver, expected_ver } => (5, ver as usize, expected_ver as usize),
        bs58::decode::Error::NoChecksum => (6, 0, 0),
    }
}

fn encoder<'a>(
    input: &'a [u8],
    alpha: &'a Alphabet,
    check: usize,
    version: u8,
) -> bs58::encode::EncodeBuilder<'a, &'a [u8]> {
    let builder = bs58::encode(input).with_alphabet(alpha);
    match check {
        0 => builder,
        1 => builder.with_check(),
        2 => builder.with_check_version(version),
        3 => builder.as_cb58(None),
        _ => builder.as_cb58(Some(version)),
    }
}

fn decoder<'a>(
    input: &'a [u8],
    alpha: &'a Alphabet,
    check: usize,
    version: u8,
) -> bs58::decode::DecodeBuilder<'a, &'a [u8]> {
    let builder = bs58::decode(input).with_alphabet(alpha);
    match check {
        0 => builder,
        1 => builder.with_check(None),
        2 => builder.with_check(Some(version)),
        3 => builder.as_cb58(None),
        _ => builder.as_cb58(Some(version)),
    }
}

fn new_alphabet(input: &[u8], is_text: bool) -> (Status, Vec<u8>) {
    let mut base = [0; 58];
    base.copy_from_slice(input);
    match Alphabet::new(&base) {
        Ok(alphabet) => {
            assert!(alphabet.characters() == &base);
            (FINE, Vec::new())
        }
        Err(error) => {
            let status = match error {
                bs58::alphabet::Error::DuplicateCharacter { character, first, second } => {
                    (7, character as u32 as usize, first * 1000 + second)
                }
                bs58::alphabet::Error::NonAsciiCharacter { index } => (3, 0, index),
            };
            let mut output = Vec::new();
            if is_text {
                output = format!("{}{:?}", error, error).into_bytes();
            }
            (status, output)
        }
    }
}

// What this library gives for a case.
fn answer(kind: u8, alpha: &Alphabet, check: usize, version: u8, room: usize, input: &[u8]) -> (Status, Vec<u8>) {
    if kind == b'a' || kind == b'n' {
        return new_alphabet(input, kind == b'n');
    }
    let mut buffer: Vec<u8> = vec![170; room];
    if kind == b'e' {
        return (FINE, encoder(input, alpha, check, version).into_vec());
    }
    if kind == b'g' {
        return (FINE, encoder(input, alpha, check, version).into_string().into_bytes());
    }
    if kind == b's' || kind == b'v' {
        let result = if kind == b's' {
            encoder(input, alpha, check, version).onto(&mut buffer[..])
        } else {
            encoder(input, alpha, check, version).onto(&mut buffer)
        };
        return match result {
            Ok(_) => (FINE, buffer),
            Err(bs58::encode::Error::BufferTooSmall) => ((1, 0, 0), Vec::new()),
        };
    }
    if kind == b't' || kind == b'w' {
        let result = if kind == b't' {
            decoder(input, alpha, check, version).onto(&mut buffer[..])
        } else {
            decoder(input, alpha, check, version).onto(&mut buffer)
        };
        return match result {
            Ok(_) => (FINE, buffer),
            Err(error) => {
                // A `Vec` stays as it was.
                assert!(kind == b't' || buffer == vec![170; room]);
                (numbers(&error), Vec::new())
            }
        };
    }
    match decoder(input, alpha, check, version).into_vec() {
        Ok(bytes) => (FINE, bytes),
        Err(error) => {
            let mut output = Vec::new();
            if kind == b'm' {
                output = format!("{}{:?}", error, error).into_bytes();
            }
            (numbers(&error), output)
        }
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
    let backwards = match Alphabet::new(b"zyxwvutsrqponmkjihgfedcbaZYXWVUTSRQPNMLKJHGFEDCBA987654321") {
        Ok(alphabet) => alphabet,
        Err(_) => std::process::exit(1),
    };
    let mut from = 0;
    while from < data.len() {
        let kind = data[from];
        let (alphabet, next) = number(&data, from + 2);
        let (check, next) = number(&data, next);
        let (version, next) = number(&data, next);
        let (room, next) = number(&data, next);
        let (input, next) = number(&data, next);
        let (status, next) = number(&data, next);
        let (a, next) = number(&data, next);
        let (b, next) = number(&data, next);
        let (output, start) = number(&data, next);
        let middle = start + input;
        let end = middle + output;
        let alpha = match alphabet {
            0 => Alphabet::BITCOIN,
            1 => Alphabet::MONERO,
            2 => Alphabet::RIPPLE,
            3 => Alphabet::FLICKR,
            _ => &backwards,
        };
        let (error, list) = answer(kind, alpha, check, version as u8, room, &data[start..middle]);
        if error == (status, a, b) && list.as_slice() == &data[middle..end] {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", from);
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
