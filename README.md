<p align="center">
  <img src="docs/logo.svg" width="112" alt="Four slices of Argon2 memory above a check mark" />
</p>

<h1 align="center">argon2-rattle</h1>

<p align="center">
  <strong>Argon2id v19 on one thread, with machine-checked byte-level contracts</strong><br />
  A Rattle port of <a href="https://docs.rs/argon2/0.6.0/argon2/">argon2 0.6.0</a>
</p>

<p align="center">
  <a href="#formal-verification"><img alt="Proofs checked" src="https://img.shields.io/badge/proofs-checked-brightgreen" /></a>
  <img alt="No unsafe code" src="https://img.shields.io/badge/unsafe-none-brightgreen" />
  <img alt="No axioms" src="https://img.shields.io/badge/axioms-none-brightgreen" />
  <a href="#tests"><img alt="412 checks passed" src="https://img.shields.io/badge/checks-412-blue" /></a>
  <img alt="Linux x86-64" src="https://img.shields.io/badge/platform-Linux%20x86--64-blue" />
  <a href="LICENSE"><img alt="GPL-3.0-only" src="https://img.shields.io/badge/license-GPL--3.0--only-a42e2b" /></a>
  <a href="#security"><img alt="Research, unaudited" src="https://img.shields.io/badge/status-unaudited-orange" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#formal-verification">Proofs</a> ·
  <a href="#design">Design</a> · <a href="#api">API</a> · <a href="#tests">Tests</a> ·
  <a href="#benchmarks">Benchmarks</a> · <a href="#use-it-with-an-ai-model">AI skill</a> · <a href="#faq">FAQ</a>
</p>

> [!WARNING]
> This is unaudited research built with a preview compiler. Do not use it in production.
> The proofs cover output bytes and rejection. They give no guarantee about timing, secret erasure or security.

The [RFC 9106 test](https://www.rfc-editor.org/rfc/rfc9106.html#section-5.3) uses four lanes and three passes
over 32 KiB. The [example](example/src/main.rt) reproduces its tag. Its wrapper has a contract for *every*
password, salt, secret and associated data of those lengths. The small costs below are for testing only.

```rust
use argon2::hash_password_into;

fn example_tag(pwd: &[u8; 32], salt: &[u8; 16], secret: &[u8; 8], ad: &[u8; 12]) -> [u8; 32] {
    let mut tag = [0u8; 32];
    let _ = hash_password_into(32, 3, 4, pwd, salt, secret, ad, &mut tag);
    tag
}
```

| Claim | Evidence |
|:--|:--|
| Every accepted call writes exactly the tag defined by the Argon2id model | **Proved** |
| Every rejected call returns an error and preserves the entire output buffer | **Proved** |
| Termination and absence of panic, including bounds on selected blocks | **Proved** in Rattle's model |
| Agreement with RFC 9106 §5.3 and RustCrypto 0.6.0 | **Tested** |
| Cost per call on one x86-64 Linux machine | **Measured** |
| Cryptographic security, timing, side channels or memory erasure | **No claim** |

## Features

- The caller chooses memory in KiB, passes, lanes and tag length.
- Inputs are byte slices, including the optional secret and associated data.
- Multiple lanes share one allocation. The implementation processes them in order on one thread.
- The same code produces short and long tags, including lengths above 64 bytes.

## Quickstart

Use x86-64 Linux with AVX2, GCC, Python 3, Rust and [Bazelisk](https://bazel.build/install/bazelisk) as `bazel`.
The [Rattle build instructions](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
cover the one-time compiler setup. If Rattle is already built at the pinned commit, start at the second clone.
The last two commands use Cargo to produce expected answers and Bazel to check them.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/argon2-rattle.git
cd argon2-rattle
bazel build //...
bazel run //example
mkdir -p tests/vectors
cargo run --release --manifest-path tests/oracle/Cargo.toml > tests/vectors/argon2.txt
bazel run //tests/vector_test -- "$PWD/tests/vectors/argon2.txt"
```

Look for `RFC 9106 section 5.3 passed` and `vector_test: 412 passed, 0 failed`.

In another Rattle project, add the `argon2_rattle` Bazel module with a local path to this checkout and use
`@argon2_rattle//argon2` as a dependency. Keep Rattle pinned as in [MODULE.bazel](MODULE.bazel).

## Formal verification

The [formal model](argon2/specs/Lib.antt) translates [RFC 9106 §3](https://www.rfc-editor.org/rfc/rfc9106.html#section-3)
into equations on lists and natural numbers. The [public contract](argon2/src/lib.rt) relates the caller's
mutable output buffer to the value of `argon2id`. It requires no assumptions about the inputs.

```mermaid
flowchart LR
    code["Rattle functions and contracts"] --> goals["Proof obligations"]
    spec["AnTT hash definition"] --> goals
    goals --> checker{"AnTT"}
    answers["Loop invariants and proofs"] --> checker
    checker -->|All closed| pass["Verified build"]
    checker -->|Open goal| fail["Build fails"]
    style pass fill:#d3f9d8,stroke:#2b8a3e,color:#16213a
    style fail fill:#ffe3e3,stroke:#c92a2a,color:#16213a
```

### What is proved

The implementation writes one matrix in place. The model describes the matrix after zero or more transformations.
For every index, the [invariants](argon2/proofs/Invariants.antt) equate the current contents to the modeled prefix.

| Step | Checked property |
|:--|:--|
| Frame the input | H0 includes all four length-prefixed inputs and the original memory cost |
| Seed the matrix | Columns zero and one in every lane contain their respective H′ outputs |
| Select a reference | Both halves of the address word select the specified block, within the allocation |
| Fill a segment | The address cache matches the group of 128 words containing the current index |
| Compress | The row and column rounds and final XOR give G on two blocks |
| Finish | H′ of the XOR of the final blocks produces precisely the requested tag |

The [example contract](example/src/main.rt) specializes the success guarantee to the sizes used in §5.3.
Printing and checking the known answer happen at run time.

### What the proofs rest on

The definitions, Rattle front end and execution model, standard library, AnTT checker, toolchain and caches
form the trust boundary. Review must establish that the equations describe the standard. An allocation failure
can abort the program. See [SOUNDNESS.md](SOUNDNESS.md) for the correspondence with the RFC and the limits.

### What it took

Counts cover `src`, `specs` and `proofs`, excluding comments and blank lines. The vendored `blake2/lemmas`
adds another 40 lines outside these directories. The library adds no axioms, unsafe code or proof exemptions.

| Library | Rattle code | Contracts | Definitions | Proofs |
|:--|--:|--:|--:|--:|
| Four Argon2 packages | 387 | 119 | 201 | 267 |
| Included BLAKE2b package | 752 | 151 | 141 | 970 |

## Design

The requested memory cost goes into H0 as supplied. The allocation rounds down to a multiple of four times the
lane count. For example, 35 KiB and four lanes allocate 32 blocks, but H0 still includes 35.

```mermaid
flowchart TD
    inputs["Costs, length and four byte strings"] --> h["Initial BLAKE2b digest H0"]
    h --> seed["Seed two blocks per lane using H′"]
    seed --> order["Next block in pass, slice and lane order"]
    order --> mode{"First two slices of pass zero?"}
    mode -->|Yes| cache["Read word from address block"]
    mode -->|No| prev["Read first word of previous block"]
    cache --> ref["Select reference lane and column"]
    prev --> ref
    ref --> g["G of previous and reference blocks"]
    g --> put["After pass zero, XOR with old block. Store result."]
    put -->|More blocks| order
    put -->|Finished| last["XOR final column across lanes"]
    last --> tag["H′ to requested output length"]
    style ref fill:#d0ebff,stroke:#1971c2,color:#16213a
    style tag fill:#d3f9d8,stroke:#2b8a3e,color:#16213a
```

## API

`hash_password_into(m, t, p, pwd, salt, secret, ad, out) -> Result<(), Error>` is a free function.
The first three arguments are `u32`, the next four are `&[u8]` and the last is `&mut [u8]`.

| Argument | Accepted values |
|:--|:--|
| `m` | Memory in KiB, at least 8 times the lane count |
| `t` | One or more passes |
| `p` | 1 through 16,777,215 lanes |
| `pwd`, `secret` | 0 through 2³² − 1 bytes each |
| `salt` | 8 through 2³² − 1 bytes |
| `ad` | 0 through 32 bytes of associated data |
| `out` | 4 through 2³² − 1 bytes |

Use empty slices for absent secret and associated data. Check the result before reading the tag.
An invalid call returns `Err(Error)` and leaves `out` unchanged. Set practical resource limits in the caller.

## What is missing

This port covers the raw Argon2id v19 operation. It omits Argon2d, Argon2i, version 16, multithreading, PHC
strings, Rust traits, context and parameter builders, detailed errors, supplied workspaces and salt generation.
The minimum salt length and maximum associated data length follow the crate and restrict the RFC input domain.

## Use it with an AI model

The [skill](skills/argon2-rattle/SKILL.md) describes dependency setup, inputs and proof obligations.
The [plugin metadata](.claude-plugin) points to this repository.

## Layout

| Directory | Contents |
|:--|:--|
| [argon2](argon2) | Public function, memory schedule and loop invariants |
| [argon2_block](argon2_block) | G, BlaMka arithmetic, row and column permutations |
| [argon2_index](argon2_index) | Segment sizes, reference area and index mapping |
| [argon2_hash](argon2_hash) | Input framing, H′ and little-endian block conversion |
| [blake2](blake2) | BLAKE2b with its existing proofs |
| [example](example) | Checked wrapper and RFC known answer |
| [tests](tests) and [bench](bench) | Comparison and timing drivers |

## Tests

The [oracle](tests/oracle) produces 404 cases with `argon2 = "=0.6.0"`. These include the §5.3 inputs, six lane
counts with one to four passes, lengths around the H′ boundaries, 127–129 and 255–257 blocks per segment, and
a 19 MiB allocation. The [reader](tests/vector_test) compares every output byte. Eight additional invalid calls
test both refusal and preservation of the original bytes. The example checks the published tag independently.

### Planted bugs

Twelve temporary builds each changed one implementation detail without changing the specification.
All twelve failed. Ten failed at a contract or value proof as shown below. Both restored copies built successfully.

| Change | Refusals counted |
|:--|--:|
| Use the salt in place of the secret, or reject a valid four-byte tag | 2 |
| Repeat the first lane block, or combine with the old block on the wrong pass | 2 |
| Put the lane in the counter field, or start the address counter at two | 2 |
| Include only two previous slices, or extract the lane selector with a 31-bit shift | 2 |
| Rotate by 62 instead of 63, or select a wrong word for a diagonal round | 2 |

The other two changes altered the version or selected the wrong half of an H′ digest. Those builds hit proof
search limits, so they are excluded from the ten counted refusals.

## Benchmarks

Nanoseconds per complete 32-byte tag, best of nine batches, on x86-64 Linux with a 2.20 GHz Intel Xeon.
Both drivers use the [same timing loop](bench/src/times.rs), single-threaded with AVX2. Each call includes
matrix allocation. Rattle uses O3. Rust 1.97.1 uses release mode, LTO and one code generation unit.

| KiB | Passes | Lanes | Calls per batch | Rattle | Rust + AVX2 |
|--:|--:|--:|--:|--:|--:|
| 32 | 3 | 4 | 100 | 165,332 | 113,464 |
| 1,024 | 2 | 1 | 12 | 1,820,498 | 1,108,713 |
| 19,456 | 2 | 1 | 2 | 45,402,731 | 29,355,775 |
| 65,536 | 3 | 4 | 1 | 298,546,108 | 216,843,205 |

The Rattle version took 38% to 64% longer on these inputs. The checksums agreed for all four rows.
These figures vary with CPU and system load.

```bash
bazel run //bench
RUSTFLAGS="-C target-feature=+avx2" cargo run --release --manifest-path bench/rust/Cargo.toml
```

## FAQ

**Do four lanes require four threads?** No. This implementation processes the lanes of a slice in order.
All lanes finish the slice before the next slice begins.

**Can I derive a shorter tag by truncating a long one?** The requested length enters H0 as well as H′.
Supply the desired output buffer length when calling the function.

**Does a checked build establish suitability for production?** No. The proof establishes functional behavior
under the stated assumptions. This is unaudited research.

## Security

See [SECURITY.md](SECURITY.md) for private reporting and resource limits. Never include real secrets in a report.

## Contributing

Follow the [contribution guide](CONTRIBUTING.md) to check changes and document the results.

## License and credits

[GPL-3.0-only](LICENSE). Argon2 is due to Alex Biryukov, Daniel Dinu and Dmitry Khovratovich. RustCrypto's
`argon2` supplies the reference outputs. [THIRD_PARTY.md](THIRD_PARTY.md) records licenses and prior Rattle work.
