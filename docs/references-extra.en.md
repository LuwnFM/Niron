# Additional implementation references

[Русский](references-extra.ru.md) · [Original catalog](references.en.md)

These public repositories are design references reviewed at README level. No source was imported, and their feature and benchmark claims have not been independently reproduced. Verify exact source revisions and licenses before any reuse.

| Project | Niron design question |
| --- | --- |
| [Hike](https://github.com/kanryu/hike-lang) | Native shared libraries and source-level debugging across native/Wasm targets; keep the Niron backend and test ABI separately. |
| [Odin](https://github.com/odin-lang/odin) | Data-oriented types, collection access and layout; compare scalar and aggregate representations before freezing record semantics. |
| [Myrissa](https://github.com/tinyBigGAMES/Myrissa) | Archived historical example of integrated native PE/ELF generation; compact delivery is relevant, replacing Cranelift is not required. |
| [PaskalCPP](https://github.com/tinyBigGAMES/PaskalCPP) | Bundled Zig toolchain, source diagnostics and C/C++ integration; Niron should retain native lowering and explicit FFI contracts rather than transpile to C++. |
| [Mathless](https://github.com/xzawed/Mathless) | Native loadable modules and host-side tests; consider DLL/SO export after safe import contracts, not claims of binary secrecy. |
| [Impor](https://github.com/Everett131113/impor-lang) | Executable support matrix, reproducible diagnostics and cross-backend output comparisons; keep Niron aliases with style policy rather than remove them. |
| [Nullprt](https://github.com/chl12172025-code/Nullprt) | Toolchain checklist, LSP/DAP and generated API docs as design references; distinguish scaffolding from working tools. |
| [Ratatui FFI](https://github.com/holo-q/ratatui-ffi) | Opaque handles, structured spans, batching, terminal-independent snapshots; future TUI integration after ABI layouts and ownership. |
| [Zova](https://github.com/ata-sesli/zova) | Separate package, ABI and storage-format versions; explicit migrations and independent validation; SQLite is a useful first real library target. |
| [zIPC](https://github.com/PassByYou888/zIPC) | Shared-memory IPC with control messages, cleanup, timeouts and cancellation; compare measured costs with persistent workers; do not assume advertised performance. |
| [Bebop FFI](https://github.com/hyperpolymath/bebop-ffi) | Explicit header contract for alignment, ownership, errors and framing; implementation is still developing. |
| [ITHMB Codec](https://github.com/B67687/ithmb-codec) | A Rust codec exposed as CLI and C ABI library; bounded binary input and golden fixtures for future Buffer/FFI use. |
| [zig-notify](https://github.com/Jesssullivan/zig-notify) | Small platform adapters and lifecycle contracts; current platforms macOS/Linux, not proof of Windows support. |
| [zig-keychain](https://github.com/Jesssullivan/zig-keychain) | OS-managed credential storage behind a small C ABI; isolate secrets and never include them in logs or behavior reports. |
| [Rust/C/Fortran](https://github.com/suvayu/rust-c-to-fortran-toy-ex) | Cross-language calling via the C boundary; later verify scalars and arrays with the Fortran C interoperability contract. |
| [Handl kernel](https://github.com/handl-lang/kernel) | Separate semantic kernel, tagged values and operation ABI; use Niron-owned typed representations rather than a universal foreign runtime. |
| [Handl Cranelift](https://github.com/handl-lang/exec-cranelift) | Compare native results with a reference evaluator; useful for differential tests, not a dependency. |
| [Handl equality saturation](https://github.com/handl-lang/engine-eqsat) | Bounded rewrite search, provenance and deterministic extraction; defer until independent IR and correctness tests justify optimization. |

## Adoption sequence

1. First: checked scalar ABI inventory, reserved compiler/runtime symbol namespace, direct linking tests and a versioned machine-readable interface.
2. Next: one Niron-owned layout model for records and tagged alternatives, then explicit safe foreign buffer/view and handle contracts, including allocation/free pairing and error representation.
3. Validate with SQLite, then structured terminal snapshots and binary codecs. Add exports and portable host integrations after symbol and runtime ownership rules are specified.
4. Later: persistent workers/IPC, debugging metadata, package manifests, optional platform adapters, and differential optimization tests. Keep audio, bots and WASM as acceptance workloads rather than competing core tracks.

For ABI, use separate source-language types, foreign C representation, ownership direction, calling convention and compatibility version. Internal Niron layouts are not automatically C ABI-compatible. Native machine code does not establish safety of external functions; validate declarations against upstream headers and test the actual library.
