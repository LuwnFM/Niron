# Core usability and acceptance gates

[Русский](core-0.2.3.ru.md) · [Core plan](language-core-plan.en.md)

## Borrowing and loops

```text
fn append(bytes borrow Buffer, value Int)
    buffer_push(bytes, value)

fn main
    var bytes = buffer()
    for i from 0 to 5
        append(bytes, i)
    print(len(bytes))
```

A declared `borrow` parameter selects exclusive call-scoped access. A bare named Buffer or IntList argument now uses that mode automatically; the explicit form `borrow bytes` is still accepted. Do not infer ownership transfer: an owning parameter still requires `move` for an existing owner. Nested reborrowing is supported. Overlap, use after move, escaped references, borrowed-to-owning transfers and temporary collection arguments remain errors.

Integer ranges evaluate start and end once, left to right, before entering the loop. The exclusive end is not included; start >= end gives zero iterations. The counter is an immutable loop-local binding. Increment cannot overflow because it happens only after a counter strictly below the end. `break` exits the innermost loop; `continue` advances the innermost loop (rechecks a while condition or increments a for counter). Both run scope cleanup in reverse order. A collection live before a loop must be restored before break, continue or the back edge; this conservative rule avoids ambiguous owner states. A return exits the function normally. The loop may be skipped, so a return inside it alone does not establish a function result. E120 diagnoses loop control outside a loop. The new words for, break and continue are reserved; from/to are contextual. Collection iteration, custom step and descending ranges are not implemented. See [loop example](../examples/loops.nrn).

## Core-first acceptance gates

The language should serve readable, native utility code and make its changes easy to verify. Keep the existing backend. [Cranelift](https://cranelift.dev/) and [its comparison with LLVM](https://github.com/bytecodealliance/wasmtime/blob/main/cranelift/docs/compare-llvm.md) describe design trade-offs, not universal speed ratios. Measure build latency, execution, size and foreign-call overhead with fixed input and repeatable commands. Consider an optional LLVM backend only if those measurements justify its packaging and maintenance cost. Do not implement a machine-code backend solely for novelty.

| Priority | Next design | Acceptance before stabilization |
| --- | --- | --- |
| 1 | User-defined records (struct) | Deterministic field order/layout/alignment; construction, field access, function passing, value and ownership semantics; test nested Text/owned fields and cleanup; methods can follow ordinary functions |
| 2 | Tagged alternatives (enum), match, Result and Option | Explicit tags and payload layout; exhaustive matching and ownership cleanup on every branch; one error model; no magic values or null; propagation syntax chosen after comparison of examples |
| 3 | Generic List and Map | Explicit instantiation and specialization in Niron's type checker; consistent layout/drop across scalar, Text and aggregate elements; bounds errors, ownership and iteration tests; no universal I64 representation |
| 4 | Safe FFI | Pointer/length and ownership contracts, explicit layouts and lifetime-limited views; scalar status plus output contract exposed as typed results; test both directions on Windows/Linux, and integrate one real C library before adding more runtimes |
| 5 | Ecosystem | Minimal project manifest, deterministic resolution and lockfile, shared frontend for editor/lint tools; measure setup friction; avoid rewriting existing libraries |

Process-based Python/Java adapters remain isolated demos; their i64::MIN sentinel is not a suitable general error ABI. Replace it with a typed result when the result and FFI contract exist. Embedded CPython/JVM or persistent workers are later options; native calls and managed-language calls have different startup, marshaling and runtime overhead. No latency guarantee is assumed.

Do not freeze final syntax for structures, enums, matching, generics or error propagation until layout, ownership and user-facing examples have passed tests. Existing FileStatus remains for compatibility while the shared result model is developed. Preserve full and short spellings. The formatter now provides opt-in, syntax-aware project style checks instead of a global search-and-replace of contextual names. Audio, bots, WASM and additional adapters are deferred as implementation tracks until the core and interop criteria are met; keep them as acceptance workloads and preserve the behavior-first plan.

## Formatter and optimization modes

`niron format file.nrn --style full` or `--style short` normalizes the eight existing alias pairs. `--style preserve` is the default. The shared parser marks actual declaration keywords, type positions and unqualified built-in calls; contextual identifiers (including Int and Bool), module aliases, qualified calls, comments and string contents are not replaced. Use `--check --style full` or `short` in project CI. This is a per-file command, not yet a persistent project-manifest setting. Valid programs should retain behavior; format still checks syntax, not imported-module semantics.

`niron build file.nrn --opt none` retains the compile-latency-oriented default. `--opt speed` requests execution-speed optimization, and `--opt size` maps to Cranelift speed_and_size. They affect generated code, not the language's safety rules or C runtime build settings. Run/test/launch keep the default; explicit optimized builds are checked for equal observations. `scripts/benchmark.py` measures a small fixed integer-loop workload with repeated native builds/runs, checks output and reports medians and file sizes. The workload is not representative of all applications; process startup and linking are included. No second backend or universal performance ranking is implied.
