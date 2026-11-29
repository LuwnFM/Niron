# Checked C ABI inventory (development)

[Русский](abi.ru.md)

```text
extern fn sample_mix(a Int, b Float64) returns Float64
```

`niron abi interface.nrn --target linux-x64` checks the same import graph, declarations and function bodies as the compiler but does not require an entry point or tests. It produces JSON with schema_version 1, target, calling_convention, a symbol-sorted imports array and a records array sorted by name and source file ID. Record IDs and module IDs distinguish equally named types within the report; nested fields reference record_id. IDs are local to the report. Each argument and result gives the canonical Niron type and C representation. Integer is int64_t, Float64 is double and absent return is void. There is no source path in successful reports. Invalid declarations receive normal JSON diagnostics, which may contain local paths; sanitize those before publishing.

The inventory describes declarations, not the contents of a linked object or shared library. Matching actual signatures, calling convention and ownership is the caller's responsibility. The niron_ prefix is reserved for internal external symbols (E110). `run --library` accepts object/archive/link inputs just as build does; dynamic libraries still must be discoverable by the OS loader. This is not a loader, sandbox, header parser or DLL exporter.

The scalar record layout preview uses a backend-independent storage model. See [record layout](record-layout.en.md). Scalar internal values, construction, field reads and calls are available in development. Text leaves use internal reference-counted handles, not C pointers with an external ownership contract. Unique collection fields have internal whole-record ownership and cleanup. Field borrows use checked non-overlapping layout ranges. Next: partial moves, methods and tagged alternatives. Keep internal representation separate from the C boundary. Version the interface separately from package and storage formats. Test scalar and later aggregate cases against actual C fixtures and libraries.
