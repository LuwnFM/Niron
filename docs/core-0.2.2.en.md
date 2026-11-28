# Core preview: resources and behavior

[Русский](core-0.2.2.ru.md) · [Core plan](language-core-plan.en.md)

Niron combines readable native source, explicit resource semantics, a portable compiler and observable behavior checks for changes made by people or automated tools. These mechanisms are experimental.

## Scoped borrowing

Previously a helper consuming a Buffer had to return its owner:

```text
fn append(bytes Buffer, value Int) returns Buffer
    buffer_push(bytes, value)
    return move bytes
```

A helper can now temporarily access the resource without transferring ownership:

```text
fn append(bytes borrow Buffer, value Int)
    buffer_push(bytes, value)

fn main
    var bytes = buffer()
    append(borrow bytes, 42)
    print(buffer_pop(bytes))
```

The contextual word `borrow` selects exclusive call-scoped access to Buffer or IntList. At the call site use `borrow name` directly as the argument. Plain parameters continue to consume owners. The callee can use collection operations, return unrelated values and reborrow in nested calls. It cannot copy, move, replace or return the borrowed resource. No reference value can be stored or returned. Arguments evaluate left to right; later arguments cannot access an already exclusively borrowed resource. Overlaps fail with E119 and a related span, moved owners with E116, type mismatch with E103. The callee's cleanup list excludes borrowed parameters; the owner remains responsible for release. No additional runtime allocation is needed. FFI cannot borrow Niron resources. Shared references and longer lifetimes remain planned.

References: [Rust ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html), [Austral borrowing](https://austral-lang.org/tutorial/borrowing), [Nim moves](https://nim-lang.org/docs/destructors.html). This preview limits borrowing to a call and requires no lifetime annotations. [Native example](../examples/borrow.nrn), [positive tests](../examples/core-tests.nrn), negative compile cases and Linux sanitizer checks are included.

## C ABI

Integer = C int64_t / Rust i64; Float64 = C double / Rust f64. Both may be parameters and results; no result is also allowed. The signature must match the export exactly. Native C fixtures exercise mixed registers and stack arguments; the portable Windows test exercises a Rust DLL through C ABI. [Example](../examples/interop/float.nrn). Pointers, resources, strings, structs, callbacks, variadic calls, foreign exceptions and a stable error ABI are not supported. Foreign code is trusted and can violate safety assumptions.

## Behavior comparison

Save a UTF-8 JSON baseline before modifying code, then run `niron test suite.nrn --against baseline.json --json`. In Windows PowerShell:

```powershell
$report = niron test suite.nrn --json
[IO.File]::WriteAllText((Join-Path $PWD 'baseline.json'), ($report -join "`n"), [Text.UTF8Encoding]::new($false))
```

Reports contain a schema version, compiler version, platform, filter, names, source paths, results and test-definition fingerprint. Names must be unique for comparison; host platform and filter must match. Older reports without metadata must be regenerated.

| Status | Meaning |
| --- | --- |
| unchanged | Same fingerprint, exit status, stdout and stderr |
| changed | Same fingerprint but at least one observation changed |
| scenario_changed | Test definition text changed |
| missing | Baseline case absent from candidate selection |
| added | New candidate case |
| not_comparable | Invalid UTF-8 output prevents reliable text comparison |

Failed candidate tests, changed observations, changed definitions, missing tests and incomparable cases require review (exit 1). Successful added tests do not fail comparison. Invalid or incompatible report inputs give exit 2. JSON includes changed fields and baseline observations for cases requiring review.

FNV-1a fingerprints detect changes to the test declaration/body with normalized line endings, not cryptographic integrity. Helpers and external fixtures are not separately classified. Equality of observations does not prove equivalence or identical inputs/environment. Native tests run in temporary working directories, not a sandbox. Timeouts, external-input replay, comparison of files and side effects, automatic baseline Git checkout, cryptographic dependency fingerprints and controlled clock/device adapters remain planned. Removing every test declaration is rejected by ordinary test validation. Keep baselines independent of candidate edits. Review/redact local paths and output before sharing.

Design inputs: [P traces](https://p-org.github.io/P/getstarted/usingP/), [Dafny contracts](https://dafny.org/latest/OnlineTutorial/guide), [Unison test caching](https://www.unison-lang.org/docs/usage-topics/testing/), [Go fuzz regression corpus](https://go.dev/doc/security/fuzz/), [Keploy replay](https://keploy.io/docs/developer/record/). These references do not establish global novelty; the goal is useful integration into Niron's own language and toolchain.
