// Copyright 2026 The argon2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use argon2::{Algorithm, Argon2, AssociatedData, ParamsBuilder, Version};

// Each case carries the full input so the vector reader needs no data generator.
fn case(m: u32, t: u32, p: u32, size: usize, pwd: &[u8], salt: &[u8], secret: &[u8], ad: &[u8]) {
    let params = ParamsBuilder::new()
        .m_cost(m).t_cost(t).p_cost(p).output_len(size)
        .data(AssociatedData::new(ad).unwrap())
        .build().unwrap();
    let context = Argon2::new_with_secret(secret, Algorithm::Argon2id, Version::V0x13, params).unwrap();
    let mut tag = vec![0; size];
    context.hash_password_into(pwd, salt, &mut tag).unwrap();
    print!("{m} {t} {p}");
    for field in [pwd, salt, secret, ad, &tag] {
        print!(" {}", field.len());
        for v in field {
            print!(" {v}");
        }
    }
    println!();
}

fn main() {
    case(32, 3, 4, 32, &[1; 32], &[2; 16], &[3; 8], &[4; 12]);
    let mut seed = 678u64;
    let mut bytes = |n: usize| -> Vec<u8> {
        (0..n).map(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 56) as u8
        }).collect()
    };
    // Output boundaries around H' truncation and multiple 32-byte chunks.
    for p in [1, 2, 3, 4, 7, 16] {
        for t in 1..=4 {
            for (i, size) in [4, 5, 16, 31, 32, 33, 63, 64, 65, 95, 96, 97, 128, 129, 257, 1024].into_iter().enumerate() {
                let m = (8 + i as u32) * p + i as u32 % 4;
                case(m, t, p, size, &bytes(i * 17), &bytes(8 + i), &bytes(i * 2), &bytes(i * 2));
            }
        }
    }
    // Segment crossing a new 128-word address block, with and without rounding.
    for p in [1, 3, 4] {
        for s in [127, 128, 129, 255, 256, 257] {
            case(4 * s * p + p - 1, 2, p, 32, &bytes(512), &bytes(128), &bytes(137), &bytes(32));
        }
    }
    case(19456, 2, 1, 32, b"password", b"somesalt", &[], &[]);
}
