# Third-party components and release obligations

Niron's public licenses cover original licensable material only. Dependencies are not relicensed. Review the exact Cargo.lock, transitive packages, Rust toolchain, rust-lld/LLVM and any Zig-produced objects or import libraries. The build downloads Zig for development/CI; it is not shipped as a standalone compiler in the portable ZIP. Windows system DLLs are supplied by Windows and not bundled.

Source references: [Rust 1.93.0](https://github.com/rust-lang/rust/tree/1.93.0), [LLVM](https://github.com/llvm/llvm-project), [Cranelift/Wasmtime](https://github.com/bytecodealliance/wasmtime), [Zig 0.15.2](https://ziglang.org/download/). Exact Rust commit, dependency license expressions and build inputs should be recorded with each release. Cargo metadata alone is not a legal review or an SBOM.

For GPL compiler binaries, provide corresponding source including relevant build scripts and required source for linked dependencies, as applicable under GPLv3. Future release workflow prepares a source archive with vendored Cargo dependencies. Separately include applicable third-party license/notice files, verify actual contents and document any system-library exceptions and separate tool distributions. Do not claim compliance solely from a successful compile. Prior releases are not silently replaced or retroactively declared compliant.

The project has not yet completed a file-by-file provenance audit or legal review of all dependencies and toolchain redistribution obligations. See [intellectual property plan](docs/intellectual-property.md).
