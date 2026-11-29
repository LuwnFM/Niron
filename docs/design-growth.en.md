# Growth risk: design acceptance criteria

[Русский](design-growth.md)

The principal risk is adding memory ownership, generics and async without losing the Python-like readability promised by Niron. Static typing, safety and unambiguous semantics remain mandatory. Complexity in the compiler is acceptable when it simplifies ordinary source code.

## Required order

1. Modules, symbol tables, typed representation and explicit layout rules first. Do not layer dynamic Text, collections or complex ABI on universal I64.
2. Before dynamic strings and buffers, define minimum ownership, movement, lifetime and cleanup. Start with one owner, temporary access limited to a scope/call, cleanup on normal exits and errors for use after move. Choose syntax after practical examples.
3. Generics after basic types, modules and collections. Infer obvious type arguments; require explicit constraints only where necessary. Test specialization, type errors and binary size.
4. Async after reliable resource management and a working bot scenario. Design tasks, cancellation, errors, resource lifetimes, blocking operations and scheduling before syntax. Test deterministic scenarios using replaceable clocks and adapters.
5. Keep low-level pointers, allocators and FFI in explicit boundaries. Ordinary calls should not need ABI or memory annotations.

## Acceptance gate

Every change to language syntax, typing, ownership or concurrency requires a practical task and before/after example; a relevant Python/Rust/other comparison; positive, negative, nested and combined cases; a documented disambiguation rule; actionable diagnostics; evidence that ordinary code is not burdened with needless annotations and unsafe behavior is not hidden; resource/error-path/ABI checks as applicable; formatter and compatibility checks; and performance measurements when relevant.

Do not add mechanisms merely to resemble another language. Preserve agreed aliases, avoid duplicate syntax without demonstrated benefit, and do not trade safety for convenience. New mechanisms are planned until application and negative tests pass.

## Control examples

- Text, list, file processing: annotation burden and diagnostics.
- Audio buffer/WAV: ownership, write failure, cleanup on every normal exit.
- Generic collection: type inference, incorrect arguments, machine-code size.
- Bot schedule: cancellation, event ordering, errors, resource leaks.

These criteria supplement the [core plan](language-core-plan.en.md); no future syntax is finalized.

## Human-readable, behavior-first design

Niron must remain a coherent general-purpose language. Portable native builds, clear static diagnostics and observable behavior checks should work together. Use named scenarios, distinguish edits to scenarios from changes to implementations, and mark observations that cannot be compared. Observed equality is not formal equivalence. Start with the [local comparison preview](core-0.2.2.en.md); external replay and automatic Git comparison follow deterministic adapters and resource safety.

## Implementation provenance and ecosystem

Use reference languages to compare problems, semantics, trade-offs and tests, not to copy their implementation by default. Document the Niron-specific rationale, alternatives and acceptance cases before adopting a feature. Clearly distinguish project implementation from dependencies, standards and borrowed source. For any imported source, record its upstream URL, exact version or commit, applicable license, notices and changes; preserve attribution. A conventional algorithm or shared syntax is not evidence of exclusive novelty. Avoid claiming independence from Cranelift, the linker or platform libraries. Prioritize a small coherent native toolchain, reproducible behavior checks and usable interop before adding a package registry, editor server, debugger or optimizer. Reuse the frontend for tools instead of creating parallel language semantics. Measure adoption friction with runnable applications rather than speculative popularity claims.

Use the [implementation identity and alias contract](implementation-identity.en.md) when reviewing new grammar, frontend or tooling changes. Test equivalent full and short spellings in native execution, preserve both in formatting, and do not invent abbreviations without demonstrated readability and domain value.

Apply the [core-first acceptance gates](core-0.2.3.en.md) before introducing aggregates, sum types, generics or richer FFI. Preserve explicit ownership transfer, infer only call-scoped borrowing with a known parameter contract, and prefer real utility workloads over feature-count comparisons.

The optional full/short style check is grammar-aware and should not rewrite arbitrary identifiers; preserve mode remains default. Prefer Cranelift's existing optimization levels and reproducible local benchmarks to adding a second backend before there is evidence of need.

## Backend and self-hosting decision

Cranelift remains the only production code-generation backend during core development. Zig CC is a build/cross-compilation aid; no source-to-C backend is implied. A future C backend is conditional on a shared semantic IR, measured portability or optimization benefit, identical checked arithmetic and resource behavior, cross-backend regression tests and acceptable distribution size. C lowering does not remove ABI obligations. LLVM directly and a custom machine-code backend are not current goals. Self-hosting is independent: after language, tooling and library maturity, port frontend/tooling incrementally, keep the Rust bootstrap and use a narrow checked Cranelift adapter if justified. Require repeatable bootstrap builds and conformance before changing the production compiler. No release number is promised for these experiments.
