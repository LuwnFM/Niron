# Scalar record layout preview (development)

[Русский](record-layout.ru.md) · [ABI inventory](abi.en.md)

```text
struct Sample
    active Bool
    count Int
    ratio Float64
    done Bool
```

Run `niron abi examples/record-layout.nrn --target windows-x64` or select linux-x64. Both current targets use the same scalar storage model. The checked report includes record name, size, alignment and ordered fields with canonical type, byte offset, size and alignment. This is a declaration and layout checkpoint, not a fully implemented value type or a C struct import/export contract.

| Field | Offset | Size | Alignment |
| --- | ---: | ---: | ---: |
| active | 0 | 1 | 1 |
| count | 8 | 8 | 8 |
| ratio | 16 | 8 | 8 |
| done | 24 | 1 | 1 |

Size is 32 bytes including tail padding; alignment is 8. The compiler preserves field order, rounds each field offset to its alignment, rounds final size to maximum field alignment and checks all arithmetic for overflow. Storage classification is shared with native lowering; layout does not depend on the host Rust struct representation or Cranelift. No packed fields or implicit reordering.

The preview accepts nonempty top-level struct declarations with Integer/Int, Boolean/Bool and Float64 fields. Field names must be distinct; record names must be distinct across the project and may not collide with built-in types. E100 identifies duplicate names; E121 identifies unsupported field types and layout overflow. Struct is a reserved keyword. Module-scoped record types, nested records, owned fields, construction, field access, assignment, function passing/return, methods and foreign aggregate arguments are not supported. The formatter normalizes field type aliases only in the type position. Executable programs still need main; the ABI report can check declaration-only sources.

Next acceptance criteria: represent records as semantic types, resolve names by module, define initialization and field access, implement scalar copying, then owned fields and cleanup; validate C-facing layouts and call conventions separately. Keep checked layout shared between future backends rather than duplicate it.
