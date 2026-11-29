# Record values, layout and resource ownership (development)

[Русский](record-layout.ru.md) · [ABI inventory](abi.en.md)

```text
struct Sample
    active Bool
    count Int
    ratio Float64
    done Bool
```

Run `niron abi examples/record-layout.nrn --target windows-x64` or select linux-x64. Both current targets use the same scalar storage model. The checked report includes record name, size, alignment and ordered fields with canonical type, byte offset, size and alignment. Scalar records also support internal value operations, but the layout is not a C struct import/export contract.

| Field | Offset | Size | Alignment |
| --- | ---: | ---: | ---: |
| active | 0 | 1 | 1 |
| count | 8 | 8 | 8 |
| ratio | 16 | 8 | 8 |
| done | 24 | 1 | 1 |

Size is 32 bytes including tail padding; alignment is 8. The compiler preserves field order, rounds each field offset to its alignment, rounds final size to maximum field alignment and checks all arithmetic for overflow. Storage classification is shared with native lowering; layout does not depend on the host Rust struct representation or Cranelift. No packed fields or implicit reordering.

The preview accepts nonempty top-level struct declarations with Integer/Int, Boolean/Bool, Float64, immutable Text, Buffer, IntList and nested record fields. Field names must be distinct; record names must be distinct within their module and may not collide with built-in types. E100 identifies duplicate names; E121 identifies unsupported field types and layout overflow. Struct is a reserved keyword. Partial moves, methods and foreign aggregate arguments are not supported. The formatter normalizes field type aliases only in the type position. Executable programs still need main; the ABI report can check declaration-only sources.

Next acceptance criteria: implement partial-move analysis; validate C-facing layouts and call conventions separately. Keep checked layout shared between future backends rather than duplicate it.

## Value operations

See [the runnable example](../examples/records.nrn). Construction uses the record name with positional arguments in field declaration order. Copyable records can be bound using let or var, copied into another binding or assigned as whole values to var. Unique records follow the ownership rules below. Read a scalar field through a local or parameter with `value.field`. Function parameters are immutable; a record can be returned from a function. Construction checks arity and field types. Mutable local records additionally support `value.field = expression` with exact field-type checking. Immutable bindings and parameters reject mutation; copy or move an owning parameter into a local var to modify it. No implicit conversion, record equality, arbitrary expression projection is provided. Unique records can be borrowed during a call. Record names also cannot conflict with a function in the same module or a built-in.

The native backend uses aligned stack slots, field-by-field copies for bindings/assignments and caller-owned return storage passed by an internal hidden pointer. Owning record arguments are temporary copies or moves; parameters release their resource leaves on exit. Borrowed parameters do not release their caller's resources. No record storage reference escapes into source-level values. Scalar-only records require no heap allocation; Text retains its existing allocation and reference-counting rules. Padding is not observable or serialized. The internal call convention is not an exported C ABI. Each record is limited to 65,536 bytes and 8,192 terminal fields in the current implementation. These rules are experimental.

Nested records are stored inline with their own alignment and tail padding. Forward declarations are resolved by a topological dependency pass; unknown types receive E103 and recursive inline layouts E121. The compiler copies leaves rather than nested-record pointers or padding. Text leaves carry reference-counted handles. Read and assign nested paths such as `value.inner.count` or entire nested fields. See `examples/nested-records.nrn`. Record identity is nominal and module-scoped.

## Text fields

See [text-records.nrn](../examples/text-records.nrn). Each Text leaf occupies an eight-byte internal handle on x64, not inline UTF-8 bytes or a C string. Text is immutable and shared by reference counting. Reading a copyable record, a copyable nested record or a Text field creates an owned temporary, retaining every copied Text reference. Construction, initialization, field replacement, whole-record assignment, argument passing and return transfer temporary ownership to the destination. Old field/record references are released only after the right-hand side is evaluated, so self-assignment and overlapping nested projections are safe. Locals and parameters release their Text leaves in reverse field order on normal scope exit, return, break or continue. Discarded record results are cleaned up as well. Text payloads remain immutable; modifying a field replaces the handle without modifying previous copies.

The internal layout is not a foreign ABI. Unique collections use the restricted move/borrow semantics below. The tests exercise nested copies, field and whole-value self-assignment, discarded results, recursion, and loop exits. The Linux sanitizer fixture instruments the C runtime; it is not a proof of all generated machine-code memory safety.

## Module visibility

Declare `pub struct Value` or `public struct Value` to export the type and positional constructor. An imported file is a separate module; explicitly supplied `--source` files share the root namespace, as functions do. Use `alias.Value` for a type annotation or field type and `alias.Value(...)` for a constructor. Unqualified names resolve within the current module; different modules can define distinct types with the same spelling. A type is private by default. Importing or constructing a private type from another module, or exposing a private record in a public record field or public function signature, is rejected (E115). All fields of a public record are accessible; field-level visibility is not implemented. See [module example](../examples/module-records.nrn).

The ABI inventory includes an integer `id` and `module` for each record, and `record_id` on nested-record fields. These identify declarations within one report; IDs are not stable across source graph changes and are not an ABI fingerprint. No filesystem paths appear in a successful report.

## Unique collection fields

See [owned-records.nrn](../examples/owned-records.nrn). A record containing Buffer or IntList at any depth is a unique owner. Construct into `var`, transfer with `move name`, and restore a moved binding by assigning a complete new value. The compiler rejects implicit copies, reads through moved records, moving borrowed parameters and independently copying or moving unique fields. The entire record is the unit of move tracking. Whole-value moves transfer resource handles and clear the source handles; drops accept those empty slots. Replacement of a live field releases the previous resource. A field can be passed directly to a function whose corresponding parameter is `borrow Buffer`, `borrow IntList` or a borrowed unique record. Borrowing reserves only the selected place during argument evaluation and the call. A place is a local binding or its nested field, represented by the root local and a checked inline byte range. Disjoint fields can be borrowed simultaneously, including fields nested at different depths. The same field, a parent and descendant, or a whole-record move overlapping a borrowed field are rejected with E119. Unrelated scalar reads and collection operations remain legal. Both `name.field` and `borrow name.field` work for borrowed parameters; borrows cannot escape into bindings or returns. Collection operations (Buffer, IntList, length and file read/write) accept field paths directly. Partial moves are still unsupported. See [field-borrows.nrn](../examples/field-borrows.nrn). Internal ownership does not imply a C ABI.
