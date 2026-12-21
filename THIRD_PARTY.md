# Third-party sources

New code is licensed under [GPL-3.0-only](LICENSE). Existing works retain their notices and terms.

## Argon2

[RFC 9106](https://www.rfc-editor.org/rfc/rfc9106.html) by Alex Biryukov, Daniel Dinu, Dmitry Khovratovich and
Simon Josefsson describes the algorithm. Its sections 3 and 5.3 supply the definitions and the numerical known
answer. The Rattle implementation and AnTT definitions are original. No reference C code is included.

The raw hash interface and limits follow
[RustCrypto argon2 0.6.0](https://github.com/RustCrypto/password-hashes/tree/b1e0ad6fe229b1ba74e4696c7359ab45d7e931f0/argon2),
by the RustCrypto developers. The Rust oracle and benchmark depend on this crate, downloaded by Cargo. It is
dual licensed under [MIT](licenses/argon2/LICENSE-MIT) or [Apache-2.0](licenses/argon2/LICENSE-APACHE).

## BLAKE2b

[blake2-rattle](https://github.com/jiayaoqijia/blake2-rattle/tree/8aed0d069cdebb3c1d4a9890577327a42e7e9151/blake2)
is included under GPL-3.0-only with the original copyright notices. The changes in `blake2/src/state.rt` and
`blake2/src/lib.rt` expose and re-export `State` so Argon2's variable-length hash can select the digest size.
Its [credits](https://github.com/jiayaoqijia/blake2-rattle/blob/8aed0d069cdebb3c1d4a9890577327a42e7e9151/THIRD_PARTY.md)
describe the code and proofs derived from evm-rattle, openssl-rattle and ripemd-rattle, and the public domain
EIP-152 examples. The algorithm follows [RFC 7693](https://www.rfc-editor.org/rfc/rfc7693.html).
The included API follows RustCrypto blake2 and digest, under
[MIT](licenses/blake2/LICENSE-MIT) or [Apache-2.0](licenses/blake2/LICENSE-APACHE).

## Project files

Build files, documentation templates and the vector reader adapt
[twox-hash-rattle](https://github.com/jiayaoqijia/twox-hash-rattle/tree/5a97e59291ed872cb72e01a6757ee11758f5b83c)
and [murmur3-rattle](https://github.com/jiayaoqijia/murmur3-rattle/tree/e14dcb47f90362b73c47068a9945a3ad1f169361),
GPL-3.0-only. The success and refusal contracts follow the pattern in
[scrypt-rattle](https://github.com/jiayaoqijia/scrypt-rattle/tree/dae58aa49f17921f9f603ea529bc283a8d332582).

[Rattle and AnTT](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
are separate Apache-2.0 dependencies. Binaries include parts of the Rattle standard library.
