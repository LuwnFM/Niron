# Niron development history

- 2026-11-28: public repository created; initial native compiler prototype 0.1.0, portable Windows x64 distribution and Rust/Python/Java adapter smoke tests.
- 2026-11-28: 0.1.1 release published with source file launch, per-user file association registration, portable package and SHA-256 manifest.
- 2026-11-28: initial component licensing superseded for current original project material by MIT OR Apache-2.0 OR GPL-3.0-only in 0.2.2; previous public grants remain in effect.

Primary records: [commits](https://github.com/LuwnFM/Niron/commits/main/), [releases](https://github.com/LuwnFM/Niron/releases), [language plan](language-core-plan.md). Dates record project activity, not patent priority or a government registration. AI-assisted implementation and documentation have been used; retain actual records of human decisions and rights provenance.

- 2026-11-28: split syntax into AST/lexer/parser modules, extracted typed HIR, retained local types and centralized scalar representation. Website uses latest-release links rather than a hard-coded release version. Existing ABI unchanged by design; CI verification required.

- 2026-11-28: corrected all three rustfmt differences from the initial frontend split; Ubuntu checks passed before the next change was prepared. Added explicit source sets and file-aware diagnostics as the next planned module foundation. Windows and new multi-file CI must be confirmed before treating this checkpoint as released.

- 2026-11-28: after multi-file CI succeeded, implemented restricted local-owner byte buffers and lexical cleanup to establish the idealized two-stack universality construction. Added native examples, negative tests and Linux sanitizer checks; implementation verification pending CI. Full imports and general ownership remain planned.

- 2026-11-28: CI confirmed 18 integration tests on Windows and Linux, 27 portable-package checks, and Linux sanitizer checks. Prepared 0.1.2 as the computational-universality checkpoint, not completion of the 0.2 roadmap. Publication is gated by fresh CI.
