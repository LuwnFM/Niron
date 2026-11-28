# Implementation identity and ecosystem

[Русский](implementation-identity.ru.md) · [Core plan](language-core-plan.en.md)

## Architecture comparison (0.2.2)

The following compares Niron source with the Rust 1.93.0 implementation and public compiler documentation. It establishes architectural distinctions, not exclusive novelty or proof that no source fragments were ever reused.

| Area | Niron implementation | Rust reference and distinction |
| --- | --- | --- |
| Lexer | [lexer.rs](../src/syntax/lexer.rs): line-oriented tokens with indentation and file/line/character spans; ASCII identifiers, UTF-8 text | [rustc_lexer](https://github.com/rust-lang/rust/blob/1.93.0/compiler/rustc_lexer/src/lib.rs) produces a low-level token stream; rustc adds spans and interning in another layer |
| Parser | [parser.rs](../src/syntax/parser.rs): explicit four-space blocks, recursive descent for statements, precedence climbing for expressions, no colon or braces for blocks | [rustc_parse](https://github.com/rust-lang/rust/blob/1.93.0/compiler/rustc_parse/src/parser/mod.rs) parses Rust's token stream, brace-delimited block expressions, patterns, generics and macros |
| AST | [ast.rs](../src/syntax/ast.rs): file imports, functions, statements and a small concrete type set | Rust AST represents its much broader grammar |
| Symbols/types | [semantics.rs](../src/semantics.rs): collect declarations, resolve module aliases, check concrete parameter/result types, infer local type from initializer | Rust includes general constraint inference and trait solving |
| HIR | [hir.rs](../src/hir.rs): resolved local/function IDs, typed expressions, resource operations, named test entries | [rustc HIR](https://github.com/rust-lang/rust/blob/1.93.0/compiler/rustc_hir/src/hir.rs) is a different representation; rustc further lowers to THIR/MIR |
| Resource checking | Track possible moves in structured control flow and active exclusive borrows during call arguments; borrowed owners cannot escape | [rustc_borrowck](https://github.com/rust-lang/rust/blob/1.93.0/compiler/rustc_borrowck/src/lib.rs) operates on MIR with dataflow and region inference |
| Lowering | [codegen.rs](../src/codegen.rs): translate Niron HIR directly to Cranelift IR, assign layouts, insert resource cleanup and call runtime routines | Rust has MIR analyses and optimization before backend code generation; Niron does not yet have a separate MIR or optimizer |
| Formatter | [format.rs](../src/syntax/format.rs): share lexer/parser; preserve original token spelling, comments, BOM and line endings | Rustfmt is a separate Rust-language tool |
| Behavior | [behavior.rs](../src/behavior.rs): named observation comparison with scenario-change detection and structured output | Rust's compiler is not the implementation of this Niron feature |
| Runtime and delivery | [console.c](../runtime/console.c), project CLI, external Cranelift and linkers, portable Windows package | Uses standard platform ABIs and existing tools; not an independent machine-code backend |

Rust references: [lexing/parsing](https://rustc-dev-guide.rust-lang.org/the-parser.html), [compiler overview](https://rustc-dev-guide.rust-lang.org/overview.html), [borrow checker](https://rustc-dev-guide.rust-lang.org/borrow_check.html), [MIR](https://rustc-dev-guide.rust-lang.org/mir/index.html), [block expressions](https://doc.rust-lang.org/reference/expressions/block-expr.html).

Shared techniques (recursive descent, precedence climbing, scoped symbol tables, typed IR, reference counting, FNV-1a, native ABI) are established engineering methods. Niron does not depend on rustc's frontend crates. Rust is the implementation language, not the grammar or semantic engine of Niron. Cranelift, serde, target-lexicon, tempfile, the linker and platform libraries are external dependencies. A file-by-file provenance audit is a separate task; record upstream commit, license and modifications for any imported code.

## Abbreviation contract

| Full form | Short form | Actual context |
| --- | --- | --- |
| function | fn | Declaration |
| variable | var | Mutable binding; let remains immutable |
| public | pub | Public function |
| Integer | Int | Type position; signed 64-bit |
| Boolean | Bool | Type position |
| print | prnt | Same built-in operation |
| length | len | Unicode code points in Text, bytes in Buffer, elements in IntList |
| to_integer | to_int | Checked Float64 conversion, truncation toward zero |
| microphone | mic | Planned only; not accepted as a built-in |

Type aliases normalize to the same enum variants; statement aliases normalize in the parser; built-in aliases share semantic branches and help topics. Int and Bool can also be identifiers outside type positions. Module aliasing through import as is separate. Formatting preserves source spelling; no new type or behavior is introduced by an alias. Diagnostic canonical naming is partial; do not claim a universal alias registry or complete editor support.

The native equivalence regression exercises both declaration spellings, module visibility, type names, binding syntax, print, length and conversion forms; help parity checks all eight implemented pairs. Existing tests cover contextual Bool/Int names and format preservation. A new abbreviation must be recognizable in practical code, avoid ambiguous grammar, share semantics and diagnostics, preserve spelling, and have positive/negative and formatting tests. Avoid aliases just to shorten every word.

## Target niches and adoption

Human-friendly: readable code and predictable syntax. AI-friendly: stable structured diagnostics and behavior reports, explicit resource semantics. Native-first and zero-setup: portable Windows build without separately installed build tools; source builds and other targets have their own requirements. Interop-first: use existing libraries through documented ABI rather than recreate ecosystems. Behavior-first: compare named observations before and after a change, distinguish changed expectations/scenarios from changes in implementation. Current comparison is local and not a sandbox or proof of equivalence; full deterministic replay is planned.

## Ecosystem status and proposed priorities

| Milestone | Main deliverable |
| --- | --- |
| 0.2.3 | Core hardening, signature-driven borrowing, integer ranges and loop control |
| 0.3.0 | Resources, typed errors, memory safety |
| 0.4.0 | Expanded FFI, library integration |
| 0.5.0 | Standard library and practical file/audio/bot applications |
| 0.6.0 | Deterministic behavior comparison, fixed inputs and external adapters |
| 0.7.0 | LSP, editor support, linting using the shared frontend |
| 0.8.0 | Package manifests, dependency resolution, reproducible builds |
| 0.9.0 | Optimization, debugging, profiling and ABI stabilization |
| 1.0.0 | Stable specification, compatibility rules and standard library |

Compiler, CLI, formatter and native test runner work. Modules, runtime/library primitives, FFI and behavior comparison are previews. No package manager, LSP, standalone linting, debugger, profiler, independent MIR optimization pipeline or self-hosting is implemented. Self-hosting remains optional and does not determine whether Niron is a language. Existing Rust/C implementation is deliberate. Proposed versions are not release promises; verify practical use cases, conformance, interoperability, measured performance and regression checks before declaring a milestone complete.

0.2.3 update: the parser marks alias roles for optional `format --style full|short`; preserve remains the default. See [current core rules](core-0.2.3.en.md#formatter-and-optimization-modes).
