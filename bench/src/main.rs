// Copyright 2026 The argon2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

fn tag(m: u32, t: u32, p: u32, pwd: &[u8], salt: &[u8], out: &mut [u8]) {
    assert!(argon2::hash_password_into(m, t, p, pwd, salt, &[], &[], out).is_ok());
}

fn main() {
    times::all();
}
