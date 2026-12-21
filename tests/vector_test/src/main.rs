// Copyright 2026 The argon2-rattle Authors
// Copyright 2026 The murmur3-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use argon2::hash_password_into;

fn field(data: &[u8], from: usize) -> (Vec<u8>, usize) {
    let (n, mut pos) = number(data, from);
    let mut bytes = Vec::new();
    for _ in 0..n {
        let (value, next) = number(data, pos);
        bytes.push(value as u8);
        pos = next;
    }
    (bytes, pos)
}

fn refuses(m: u32, t: u32, p: u32, salt: usize, ad: usize, size: usize) {
    let mut out = vec![123; size];
    let err = hash_password_into(m, t, p, &[], &vec![2; salt], &[], &vec![4; ad], &mut out);
    assert!(err.is_err());
    assert!(out == vec![123; size]);
}

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (u64, usize) {
    let mut i = from;
    let mut value: u64 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as u64;
        i += 1;
    }
    (value, i + 1)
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
        let (m, next) = number(&data, from);
        let (t, next) = number(&data, next);
        let (p, next) = number(&data, next);
        let (pwd, next) = field(&data, next);
        let (salt, next) = field(&data, next);
        let (secret, next) = field(&data, next);
        let (ad, next) = field(&data, next);
        let (tag, next) = field(&data, next);
        let mut out = vec![123; tag.len()];
        let result = hash_password_into(m as u32, t as u32, p as u32, &pwd, &salt, &secret, &ad, &mut out);
        if result.is_ok() && out == tag {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong result at byte {}, m = {}, t = {}, p = {}", from, m, t, p);
        }
        from = next;
    }
    refuses(8, 1, 0, 8, 0, 32);
    refuses(0xffff_ffff, 1, 0x100_0000, 8, 0, 32);
    refuses(8, 0, 1, 8, 0, 32);
    refuses(15, 1, 2, 8, 0, 32);
    refuses(8, 1, 1, 7, 0, 32);
    refuses(8, 1, 1, 8, 33, 32);
    refuses(8, 1, 1, 8, 0, 3);
    refuses(8, 1, 1, 8, 0, 0);
    println!("vector_test: {} passed, {} failed", passed + 8, failed);
    if failed != 0 || passed != 404 {
        std::process::exit(1);
    }
}
