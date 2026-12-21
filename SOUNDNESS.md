# Scope of verification

[The public contract](argon2/src/lib.rt) specifies the behavior of `hash_password_into` on every combination of
three unsigned 32-bit costs, four byte slices and a mutable output slice. All statements concern the x86-64 Linux
target and Rattle's execution model.

## Trace from the standard to the program

Compare [RFC 9106](https://www.rfc-editor.org/rfc/rfc9106.html) with these AnTT definitions. The proof starts
with the definitions. Human review is needed to detect any discrepancy between them and the standard.

| RFC 9106 | Model | Connection to code |
|:--|:--|:--|
| §§3.1–3.2 | [Accepted, argon2id](argon2/specs/Lib.antt) | Check costs and lengths, then compute the tag |
| §§3.2–3.3 | [initial, long, start, tag](argon2_hash/specs/Lib.antt) | Frame inputs, expand blocks, encode words |
| §3.4.1 | [addresses, word](argon2/specs/Lib.antt) | Derive the address word or read it from the previous block |
| §3.4.2 | [available, rank, choose, reference](argon2_index/specs/Lib.antt) | Choose a lane and column |
| §§3.5–3.6 | [compress, permute, gb](argon2_block/specs/Lib.antt) | Two passes over the registers, then XOR |
| §3.2 | [passes, slices, lanes, fill, finish](argon2/specs/Lib.antt) | Fill the matrix and XOR lane endings |

The [BLAKE2b model](blake2/specs/Rfc7693.antt) defines the hash used by `initial` and `long`.
The H′ recurrence keeps the first 32 bytes of each full intermediate digest. The last digest uses its own output
length. This matters for tag lengths such as 65, where the last digest is 33 bytes.

The matrix is a list of blocks, each a list of 128 words. The code updates one mutable allocation. The
[loop invariants](argon2/proofs/Invariants.antt) identify its contents after each prefix of lanes, slices and passes.
Within a segment the cached block corresponds to the mathematical address group at the loop index. All array
accesses have bounds obligations, including the reference selected using both halves of a word. The default
argument to the model's list lookup does not provide a fallback for an out-of-range read in the program.

## Limits

The proof covers success and rejection, including the exact bytes stored on success and preservation of every output
byte on error. `Accepted` follows the port's API limits. The salt must contain at least eight bytes and associated
data is limited to 32 bytes, as in the Rust API. The computation uses a single thread even with multiple lanes.

The example's `example_tag` wrapper has a checked contract. The assertion of the RFC answer is a runtime test.
Test drivers, output formatting, Cargo programs and benchmark measurements have no functional correctness proof.
Comparison with the Rust crate covers only the cases run.

There is no claim about security properties, timing, side channels or erasing secrets. Totality assumes successful
allocation and other resources. Allocation failure can abort the process. The memory and work costs can be large
even for valid inputs.

## Trust

Trust extends to the specifications, Rattle's front end, execution model and standard library, AnTT checker, build
system, caches and the machine running the program. The theorem is subject to the limitations described in
[Rattle's threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md).
This is unaudited research. See the [quickstart](README.md#quickstart) to reproduce the normal build. A developer
trial has no final verdict.
