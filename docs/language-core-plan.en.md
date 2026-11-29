# Niron language core plan

[Русский — оригинальная полная спецификация](language-core-plan.md) · [README](../README.md)

Draft 0.1 specification and implementation plan. Source extensions .niron and .nrn; compiler command niron. General-purpose native programs. First target Windows 10 x64. Application milestones: record five seconds of microphone input, display level and save WAV; then a bot with a command and schedule. Priority: clear semantics, precise diagnostics, replaceable external resources and predictable measured performance.

## 1. Abbreviations and sources

Current pairs are Integer/Int, Boolean/Bool, function/fn, variable/var, public/pub, print/prnt, length/len and to_integer/to_int. Int and Bool are recognized in type positions and remain available as identifiers elsewhere. microphone/mic belongs to the future audio module. length/len count Unicode code points in Text, bytes in Buffer, and elements in IntList; text_bytes counts encoded UTF-8 bytes. Keywords normalize in parsing, library aliases resolve to one symbol, import as creates local name. Formatter preserves spelling; canonical names in help/definitions/JSON, original spelling in diagnostics.

References: Python builtin names; Go variable declarations and package aliases; Rust fn/mut/pub; Java local inference; JavaScript import as; TypeScript imported/exported types; HTML abbr; Vale generational references; Valen Rust interop; Austral linear resources; Mojo argument modes; Zig allocators and comptime. [Full sources and research](references.en.md).

## 2. Prototype syntax

```text
function hello
    print("Hello!")

fn main
    hello()
    var count = 0
    while count < 3
        prnt(count)
        count = count + 1
```

main is entry, no arguments or result; four-space blocks, blank and comment-only lines do not change nesting; LF/CRLF equivalent. No colons or braces for blocks. Calls use parentheses; parameterless declarations omit empty parentheses. Typed declaration: function add(left Integer, right Integer) returns Integer. Local types inferred; parameters explicit; no declared result means Void. Check all return paths. Earlier print without parentheses remains a research alternative, not current syntax. Compare one/multiple arguments, negative values, nested calls and line breaks before reconsidering.

Core: signed i64, Boolean, UTF-8 Text literals, let/var, functions, if/else, while, return, arithmetic and comparisons, print. Checked overflow/division errors, definite initialization, fixed binding type, explicit Boolean conditions, left-to-right evaluation with conventional precedence. Dynamic Text, Buffer and IntList have implemented layouts and resource rules; generic collections remain planned.

## 3. Compiler architecture

```mermaid
flowchart TD
    S[Source] --> L[Lexer/parser AST] --> T[Names and types] --> I[Typed IR]
    I --> B[Cranelift object] --> E[Link/EXE]
    R[Runtime/platform libraries] --> E
```

Preserve spans, comments and original aliases. Collect function declarations before checking bodies. Resolve names to definitions; check arity, types, scope, assignment, entry and returns. Typed operations, calls, control flow and scope exits support future resource availability and cleanup insertion. Rust/Cranelift initially, explicit build vs user requirements. Platform adapters for console/files/time/microphone; compile the same code against real or test inputs.

## 4. Resources, failures and tools

Start with one owner per buffer/device. Move transfers ownership; old binding unavailable until reassignment. Temporary access limited to scope or call; borrowed data cannot escape in first model. Cleanup in reverse order on normal exit, return and handled errors. Device/write failure is a typed result; arithmetic failure separately defined. Document abnormal process termination independently. Select final ownership syntax after device/buffer examples.

Commands build/run/check/format/test. Diagnostic code/message/location/related locations/actionable hint; JSON equivalent. Editor definition lookup and formatter use shared frontend. Mock microphone with WAV, clock with fixed time, bot external service with test adapter.

## 5. Implementation order

See [roadmap](../README.md#roadmap) for current status. Stage 0 grammar; 1 first native executable; 2 core, alias equivalence, diagnostics, formatting, test runner; 3 modules, bytes, files, typed errors, ownership/cleanup; 4 actual and mocked audio/WAV; 5 command, scheduling and behavior comparison; 6 native libraries and platform parity. Library inventory: files, JSON, CSV, time, processes, network, SQLite, tests. Optional Python integration measured separately for packaging and calls; Go/Rust reference tooling and concurrency; Java/JS/TS/HTML reference readable tools.

Measure compile time, startup, binary size, RAM, CPU and foreign call latency; compare first and repeated runs. Don't treat one prototype as a universal benchmark.

## 6. Developer experience research 2017–2026

[English research summary and source links](references.en.md#research-and-developer-experience) · [Original evidence table in Russian](language-core-plan.md#6-что-мешало-разработчикам-в-20172026-годах). Surveys have different populations and methodology, not comparable annual metrics. Focus on fast onboarding, current documentation, local reproduction, low cognitive burden, and verifiable changes including AI-assisted contributions.

## 7. Language benefits and trade-offs

[English reference catalog](references.en.md) includes all language/research rows and selected design directions. The original detailed benefit/cost table is retained in Russian. Main choices: Python readability with static checking; Go uniform tooling without requiring its GC; Rust scoped ownership and useful diagnostics without unnecessary annotations; C ABI with unsafe boundaries; C++ RAII-like cleanup; D/Zig controllable allocation; P/Dafny/Roc first behavior experiments; Gleam Result, structured data from Nushell, dependency-aware test caching from Unison; evaluate Wren, Koka, Troupe when practical cases justify them.

## 8. Requirements and PR gate

| User case | Acceptance |
| --- | --- |
| Beginner wants to run example | CI-tested quickstart; clean Windows target with documented requirements |
| Developer/AI cannot understand failure | Local diagnostics with code, location, related definition and actionable hint; JSON parity |
| Return after a month | Pinned tools, reproducible dependency resolution, executable examples; no implicit upgrade during build |
| No microphone/service/clock in CI | Replace with WAV, mock event, fixed clock; success/failure reproducible |
| A code change breaks neighboring rule | Compare same inputs on two versions; show changed expectations separately |
| Niche library integration before beta | Document C ABI, ownership and errors; test on two tool versions |

**Growth risk:** ownership, generics and async must preserve Python-like simplicity. [Design acceptance criteria](design-growth.en.md) required for changes. No untested syntax freeze.

### Behavior comparison experiment

Named scenarios, reproducible inputs and observed differences between two Git versions. References: Dafny contracts, P replay, Go fuzz regression inputs, deterministic recording/replay, Unison dependency-aware caching. Proposed check --against baseline runs the same scenarios against both versions, reports stable IDs, inputs, outputs, errors, state or event traces, and distinguishes changed expectations from unexpected regressions. Use mock resources and deterministic clocks; don't assume arbitrary IO is reproducible. A local named-test observation comparison (`test --against report.json`) is implemented in 0.2.2. The full two-Git-version workflow and deterministic external resource replay remain planned.

## 9. Source and research catalog

[All references](references.en.md) retains 37 reference rows and the original source-link inventory. For detailed original academic discussion of Jif, Flow Caml, ATS, Epigram, Beluga, EnerJ, Quipper, Esterel and tool references Dart, Swift, Slang, Iron and Cera, see the Russian specification. Julia: measure first-call/JIT costs and repeated numerical work, specialize types safely. D: C compatibility, BetterC restrictions, @nogc call-chain constraints and compile-time calculation; measure allocation behavior on audio before choosing features.

## 10. Remaining technical decisions

- Executable grammar, indentation and error recovery: preserve exact source spans and comments.
- Diagnostic quality: stable codes, relevant spans, hints and testable JSON.
- Windows executable route: portable package, native execution, clean-machine tests.
- Reproducible CI artifacts and pinned build inputs, source and binary notices.
- PR scenario format and behavior reports; baseline expectations preserved.
- Audio prototype: CPAL/Hound candidates, device and sample formats, synthetic inputs and failure injection.
- Fuzz malformed input and compiler robustness.
- CLI: Clap candidate; define stable interface and exit codes first.
- Editor after working EXE: shared syntax/symbol model and definition lookup, LSP candidate.

This English edition covers all sections and decisions, with the original Russian research tables retained as authoritative historical detail pending line-by-line translation. The English README is the primary public entry point.

## Development checkpoint: compilation units

Explicit multi-file compilation, source-file identities and cross-file related locations precede the module namespace and import design. This follows sections 3, 5 and 8 without freezing new language grammar. [Decision and verification](multifile.en.md).

## Computational universality checkpoint

Introduce restricted local-owner byte buffers before finishing module namespaces. Two expandable stacks with finite control establish idealized computational universality without additional language grammar. General ownership, dynamic text, arrays and imports remain planned. See [proof and acceptance tests](computability.en.md).

## File-module preview

The development compiler now follows explicit relative file imports, resolves public calls by alias, reports import cycles and preserves the `--source` compilation-unit interface. The backend now uses a byte for logical values and target pointers for Text and Buffer. Static Text retains its eight-byte-aligned length header followed by UTF-8 bytes. Existing C runtime signatures keep 64-bit Boolean values at that boundary. [Rules and example](multifile.en.md#file-module-preview).

## Buffer ownership preview

A Buffer has one owner. Parameters and results transfer ownership, and named owners move explicitly with `move name`. A replaced buffer is freed after evaluating the new value. The checker merges only reachable paths. A buffer that might have moved must be reinitialized before use. Every continuing loop path must restore owners assumed available at the loop header. The condition may run even when the body does not. The existing byte operations access a named owner for the duration of the call. Remaining owners are cleaned up in reverse declaration order on block exit or return. Fatal runtime errors terminate the process. User-defined borrowing, file handles and typed errors remain future work. [Example](../examples/ownership.nrn).

### File I/O preview

`file_read` and `file_write` borrow a named Buffer for a binary file operation. Their `FileStatus` values can be returned, stored, printed and compared. The runtime closes the file on each handled path; on read failure it discards the partial input. [Copy example](../examples/files.nrn). User-owned file handles and general error types remain planned.

## 0.2.0 core preview

Immutable Text uses shared storage with automatic reference counting and keeps UTF-8 valid. Concatenation produces Text. The compiler releases references on ordinary exits and after temporary uses. IntList reuses single-owner movement and release rules. Float64 uses native binary64 arithmetic. Named tests run as isolated native processes with optional JSON. [Release details](releases/0.2.0.md).

## Numeric conversion checkpoint

Explicit `to_float64(Integer)` rounds to the nearest binary64 value, ties to even. `to_integer(Float64)` and its alias `to_int` truncate toward zero; the input must be finite and in the interval [-2^63, 2^63). Invalid values terminate with R009, like checked arithmetic. Conversion names are reserved built-ins; implicit mixed arithmetic remains disallowed. This provides numeric normalization for byte-buffer and future audio calculations without new grammar. Ordinary numeric conversions do not define FFI semantics; the subsequent 0.2.2 checkpoint implements scalar Float64 C ABI.

## 0.2.2 resource and behavior checkpoint

Explicit exclusive call-scoped borrowing for Buffer and IntList, Integer/Float64 C ABI and `niron test --against report.json` are available in this preview. See [the precise contract](core-0.2.2.en.md). General typed results, file handles, shared references, full two-version Git comparison, fixed external resource adapters and application milestones remain open.

## Implementation identity and ecosystem checkpoint

See [implementation identity](implementation-identity.en.md) for the comparison with rustc 1.93.0, verified alias rules, remaining tooling gaps and the proposed sequence through 1.0. This supplements the core plan; no new syntax is declared implemented by the comparison.

## 0.2.3 usability checkpoint

Call-scoped exclusive borrowing is inferred from the parameter mode for an existing named Buffer or IntList; explicit `borrow name` remains valid. Transfers still require `move`. Integer `for index from start to end`, `break` and `continue` use structured control flow and scope cleanup. See [current rules and core-first acceptance gates](core-0.2.3.en.md).

The checkpoint also adds contextual alias normalization and optional Cranelift optimization levels for explicit builds. See the [tooling rules](core-0.2.3.en.md#formatter-and-optimization-modes).

## ABI and aggregate-type preparation

[Additional implementation references](references-extra.en.md) motivate a versioned foreign interface inventory, explicit layouts and ownership contracts, and differential tests. See [development ABI contract](abi.en.md); record layout, aggregate semantics and safe richer FFI remain next milestones.

The development checkpoint implements scalar record declarations and checked layout metadata shared with native lowering. [Record layout preview](record-layout.en.md). Scalar record values are now supported experimentally; unique collection fields remain open.

Inline nested scalar records and field paths are included in the development checkpoint; cyclic layouts are rejected. Unique collection fields remain open.

Text fields now have reference-counted copy, transfer and cleanup semantics in the development branch, including nested records. See [record ownership](record-layout.en.md#text-fields).

Record type lookup is module-scoped and nominal, including qualified public constructors, parameters, results and nested fields. Public signatures cannot expose private records.

Unique records now support whole-record moves and call-scoped field borrows in development. Borrow checking distinguishes disjoint field ranges and rejects overlapping parent/child borrows. Built-in collection operations support field paths. Partial moves remain open.
