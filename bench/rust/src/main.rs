// Copyright 2026 The argon2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use argon2::{Algorithm, Argon2, Params, Version};

mod times {
    include!("../../src/times.rs");
}

fn tag(m: u32, t: u32, p: u32, pwd: &[u8], salt: &[u8], out: &mut [u8]) {
    let params = Params::new(m, t, p, Some(out.len())).unwrap();
    let context = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    context.hash_password_into(pwd, salt, out).unwrap();
}

fn main() {
    times::all();
}
