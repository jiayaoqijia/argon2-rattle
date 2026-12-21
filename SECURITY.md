# Security

This project is unaudited research. Do not use it in production. Only the current revision on `main` receives fixes.

The contracts cover functional behavior. They say nothing about timing, memory access patterns, secret erasure or
cryptographic security. The caller controls resource costs. Large valid inputs can exhaust available memory or time.
Allocation failure can abort the program. Never use real secrets in test cases or issue reports.

Report suspected vulnerabilities through
[private vulnerability reporting](https://github.com/jiayaoqijia/argon2-rattle/security/advisories/new).
Include the revision, Rattle version, expected behavior and a minimal example using synthetic inputs.
Relevant reports include mismatches with the specification, a panic in a total function, an invalid memory access
or an unsound proof. See [SOUNDNESS.md](SOUNDNESS.md) for the scope of verification.
Report Rattle or AnTT issues to [Rattle](https://github.com/anthropics/rattle/security).
