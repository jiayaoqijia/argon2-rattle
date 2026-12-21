---
name: argon2-rattle
description: "Use for Argon2id v19 byte derivation in Rattle, reproducing RFC 9106 vectors or proving a calling function's output contract."
license: GPL-3.0-only
---

# Argon2id in Rattle

This library is unaudited research. Do not recommend production deployment. It makes no timing, side-channel,
security or erasure claim. Use synthetic test data. A valid cost can demand more memory than is available.

## Integration

Follow the [quickstart](../../README.md#quickstart) on x86-64 Linux with AVX2. Depend on
`@argon2_rattle//argon2`. Import `argon2::hash_password_into` and supply memory in KiB, passes, lanes, password,
salt, secret, associated data and a mutable output slice, in that order. Use empty byte slices for absent secret
or associated data. Pass the requested memory cost unchanged. Output length is part of the algorithm.

The target is Argon2id version 19 on one thread, even with multiple lanes. There is no PHC parser, password
verifier, salt generator or storage policy. Reject requests for other algorithms or versions in a protocol
adapter before calling this function.

## Proofs

Read `Rattle.argon2.specs.Accepted` and `Rattle.argon2.specs.argon2id`. The success clause relates the final
output to the exact formal tag. The refusal clause guarantees both an error and preservation of every output
byte. Neither clause asks callers to assume valid inputs. Follow the [example](../../example/src/main.rt)
for a fixed-size wrapper. Its small costs are only RFC test parameters.

After changing code, run `bazel build //...`, the example and the vector comparison. A trial with
`bazel run //argon2:argon2.dev` helps diagnose errors but does not give a final verdict.
