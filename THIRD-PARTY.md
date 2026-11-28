# Third-party components and release obligations

Niron's open-source license options cover original licensable material only. Dependencies are not relicensed. Review the exact Cargo.lock, transitive packages, Rust toolchain, rust-lld/LLVM and any Zig-produced objects or import libraries. Zig is downloaded for development/CI but is not shipped as a standalone compiler in the portable ZIP. Windows system DLLs are supplied by Windows and not bundled.

Source references: [Rust 1.93.0](https://github.com/rust-lang/rust/tree/1.93.0), [LLVM](https://github.com/llvm/llvm-project), [Cranelift/Wasmtime](https://github.com/bytecodealliance/wasmtime), [Zig 0.15.2](https://ziglang.org/download/). Record exact dependency license expressions and build inputs with each release. Cargo metadata alone is not a legal review or an SBOM.

The release workflow provides a source archive with vendored Cargo dependencies. Preserve all applicable third-party license and notice files, and verify actual redistribution requirements. Where GPL applies, comply with its corresponding-source requirements and other terms. MIT and Apache-2.0 options for original Niron material do not override third-party requirements. Previous releases retain their original terms. A successful build alone does not establish legal compliance.

A complete file-by-file rights and toolchain redistribution audit has not yet been performed.
