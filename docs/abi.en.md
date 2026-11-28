# Checked C ABI inventory (development)

[Русский](abi.ru.md)

```text
extern fn sample_mix(a Int, b Float64) returns Float64
```

`niron abi interface.nrn --target linux-x64` checks the same import graph, declarations and function bodies as the compiler but does not require an entry point or tests. It produces JSON with schema_version 1, target, calling_convention and a symbol-sorted imports array. Each argument and result gives the canonical Niron type and C representation. Integer is int64_t, Float64 is double and absent return is void. There is no source path in successful reports. Invalid declarations receive normal JSON diagnostics, which may contain local paths; sanitize those before publishing.

The inventory describes declarations, not the contents of a linked object or shared library. Matching actual signatures, calling convention and ownership is the caller's responsibility. The niron_ prefix is reserved for internal external symbols (E110). `run --library` accepts object/archive/link inputs just as build does; dynamic libraries still must be discoverable by the OS loader. This is not a loader, sandbox, header parser or DLL exporter.

Next: define alignment, padding and overflow-checked aggregate layouts independently of Cranelift; keep internal representation separate from the C boundary. Specify scalar/record/owned-field semantics, tag representation, initialization, copying and cleanup before adding source-level struct/enum. Version the interface separately from package and storage formats. Test scalar and later aggregate cases against actual C fixtures and libraries.
