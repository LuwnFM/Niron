# Reference catalog and research sources

[Русский: исходный каталог](language-core-plan.md#9-исходники-языков-и-куда-в-них-смотреть) · [README](../README.md)

References are design inputs, not dependencies or claims of implemented functionality. Study the exact source version and license before copying any code. Experimental projects do not have representative usage statistics.

<details>
<summary>Language, compiler and research references</summary>

| Reference | What Niron should study | Sources |
| --- | --- | --- |
| Python | Indentation, grammar and parser tests; keep static checks and native packaging. | [github.com 1](https://github.com/python/cpython) |
| Go | Compiler/type-checker separation, test tooling and reproducible builds; measure GC and error-handling trade-offs. | [github.com 1](https://github.com/golang/go) |
| Rust | Diagnostics, related spans, ownership, borrow checking and MIR; avoid unnecessary annotations. | [github.com 1](https://github.com/rust-lang/rust) · [github.com 2](https://github.com/rust-lang/rustc-dev-guide) |
| Java | Compiler tests and self-contained packaging; JNI is a future adapter. | [github.com 1](https://github.com/openjdk/jdk) |
| JavaScript | Distinguish ECMAScript semantics from engine implementation; explicit conversions and event handling. | [github.com 1](https://github.com/tc39/ecma262) · [github.com 2](https://github.com/v8/v8) |
| TypeScript | Symbol/type model shared between compiler and editor; validate external data at runtime. | [github.com 1](https://github.com/microsoft/TypeScript) |
| HTML | Declarative structure, constraints and shared conformance tests; not a native FFI target. | [github.com 1](https://github.com/whatwg/html) · [github.com 2](https://github.com/web-platform-tests/wpt) |
| C / C++ | Native ABI and linker boundary, RAII and resource cleanup; chibicc for a small compiler example. | [github.com 1](https://github.com/llvm/llvm-project) · [github.com 2](https://github.com/gcc-mirror/gcc) · [github.com 3](https://github.com/rui314/chibicc) |
| D (Dlang) | C ABI, @nogc, BetterC, templates and compile-time evaluation; measure resource costs. | [github.com 1](https://github.com/dlang/dmd) · [github.com 2](https://github.com/dlang/phobos) |
| Vale | Generational references and ownership; evaluate stale handle checks only when needed; archived project. | [github.com 1](https://github.com/ValeLang/Vale) |
| Valen | Experimental Rust integration requiring modified rustc; prefer stable C ABI first. | [github.com 1](https://github.com/valen-lang/Valen) |
| Austral | Linear types and capabilities; test ownership of a device and minimal borrowing. | [github.com 1](https://github.com/austral/austral) |
| Mojo | Native code plus Python integration; measure marshaling and packaging overhead. | [github.com 1](https://github.com/modular/modular) |
| Nim | Indentation, native C backend, ARC/ORC and move/destructor rules; distinguish reference counting from cycle collection. | [Memory management](https://nim-lang.org/docs/mm.html) · [Destructors and moves](https://nim-lang.org/docs/destructors.html) |
| Zig | Explicit allocators, C ABI, reuse of audio buffers and behavior tests; no mandatory user toolchain. | [codeberg.org 1](https://codeberg.org/ziglang/zig) · [ziglang.org 2](https://ziglang.org/news/migrating-from-github-to-codeberg/) |
| P | State machines and reproducible failure traces; test competing stop/finish recording events. | [github.com 1](https://github.com/p-org/P) |
| Dafny | Contracts and verification diagnostics; start with testable invariants. | [github.com 1](https://github.com/dafny-lang/dafny) |
| Gleam | Short explicit Result handling; its Erlang/JS targets differ from Niron. | [github.com 1](https://github.com/gleam-lang/gleam) |
| Roc | Platform-provided IO; compare real audio source and WAV adapter. | [github.com 1](https://github.com/roc-lang/roc) |
| Unison | Content-addressed definitions and dependency-aware deterministic test caching. | [github.com 1](https://github.com/unisonweb/unison) |
| Nushell | Structured data in pipelines; keep CSV/JSON structured until output. | [github.com 1](https://github.com/nushell/nushell) |
| Wren | Small embeddable VM and fibers; explicit host capabilities. | [github.com 1](https://github.com/wren-lang/wren) |
| Koka | Effect types and handlers; start with replaceable external actions, not mandatory effect annotations. | [github.com 1](https://github.com/koka-lang/koka) |
| Julia | Type specialization, LLVM JIT and reusable compilation; measure first call and repeated audio analysis. | [github.com 1](https://github.com/JuliaLang/julia) · [docs.julialang.org 2](https://docs.julialang.org/en/v1/devdocs/jit/) |
| Troupe | Message-passing concurrency and dynamic information-flow control; study after bot prototype. | [github.com 1](https://github.com/TroupeLang/Troupe) · [github.com 2](https://github.com/TroupeLang/Troupe/tree/v2-master/compiler) · [github.com 3](https://github.com/TroupeLang/Troupe/tree/v2-master/tests) |
| Jif | Information-flow labels in Java; distinguish authorization to execute from permission to disclose data. | [research.cs.cornell.edu 1](https://research.cs.cornell.edu/jif/) · [cs.cornell.edu 2](https://www.cs.cornell.edu/jif/doc/jif-3.3.0/language.html) |
| Flow Caml | Static tracking of direct and implicit information flow; model secret-dependent logs. | [normalesup.org 1](https://www.normalesup.org/~simonet/soft/flowcaml/) · [gallium.inria.fr 2](https://gallium.inria.fr/~simonet/soft/flowcaml/manual/) |
| ATS | Dependent and linear types; test buffer bounds and ownership with minimal annotation burden. | [cs.bu.edu 1](https://www.cs.bu.edu/~hwxi/atslangweb/) · [github.com 2](https://github.com/githwxi/ATS-Postiats) |
| Epigram | Dependent types and refined pattern matching; model valid recording transitions. | [cambridge.org 1](https://www.cambridge.org/core/journals/journal-of-functional-programming/article/view-from-the-left/F8A44CAC27CCA178AF69DD84BC585A2D) |
| Beluga | Contextual types for formal systems; verify a small type-preservation property. | [complogic.cs.mcgill.ca 1](https://complogic.cs.mcgill.ca/beluga/) · [github.com 2](https://github.com/Beluga-lang/Beluga) |
| EnerJ | Approximate computation; measure audio estimate error, keep metadata exact. | [sampa.cs.washington.edu 1](https://sampa.cs.washington.edu/research/approximation/enerj.html) · [ready.cs.washington.edu 2](https://ready.cs.washington.edu/~luisceze/publications/Enerj-pldi2011.pdf) |
| Quipper | Intermediate representations and resource estimation; no quantum backend planned. | [mathstat.dal.ca 1](https://mathstat.dal.ca/~selinger/quipper/doc/) · [mathstat.dal.ca 2](https://www.mathstat.dal.ca/~selinger/papers/papers/pldi154-green.pdf) |
| Esterel | Synchronous reactive causality; deterministic simultaneous events with mock clocks. | [college-de-france.fr 1](https://www.college-de-france.fr/sites/default/files/documents/gerard-berry/UPL8106359781114103786_Esterelv5_primer.pdf) · [www1.cs.columbia.edu 2](https://www1.cs.columbia.edu/~sedwards/cec/) |
| Dart | Null safety, standalone executable packaging, useful Windows installation feedback. | [dart.dev 1](https://dart.dev/null-safety) · [dart.dev 2](https://dart.dev/tools/dart-compile) · [github.com 3](https://github.com/dart-lang/sdk) |
| Swift | Value semantics, protocols and Windows toolchain; distinguish copying from sharing. | [docs.swift.org 1](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/classesandstructures/) · [swift.org 2](https://www.swift.org/install/windows/) · [github.com 3](https://github.com/swiftlang/swift) |
| Slang | Generic constraints and backend separation; shader target and differentiation are distinct features. | [docs.shader-slang.org 1](https://docs.shader-slang.org/en/latest/) · [github.com 2](https://github.com/shader-slang/slang) |
| Iron | Native C-based toolchain, defer free and channels; compare cleanup in WAV success and failure. | [ironlang.dev 1](https://www.ironlang.dev/) · [ironlang.dev 2](https://www.ironlang.dev/guide/) · [github.com 3](https://github.com/victorl2/iron-lang) |
| Cera (hyeons-lab) | Explicit CPU/accelerator backend selection and failure paths in a Rust inference engine. | [github.com 1](https://github.com/hyeons-lab/cera) · [github.com 2](https://github.com/hyeons-lab/cera/blob/main/cera-cli/Cargo.toml) |

</details>

## Research and developer experience

The target audience is beginners, solo developers and small teams. Public open-source surveys do not represent every private or commercial project. The original 2017–2026 research table is preserved in Russian; samples and questions must not be aggregated into a single trend. The design implications are:
- 2017 GitHub survey: missing or outdated docs → test quick-start commands and link help to definitions.
- 2018 Google code review: small changes and readable review summaries → record behavior and regression tests.
- 2019 Stack Overflow: overhead and staffing → one local build/test/release workflow.
- 2020 LF/Harvard LISH: security maintenance → lock dependency versions and reproduce upgrades.
- 2021 SPACE: productivity is multidimensional → measure time to results and useful diagnostics, not commit counts.
- 2022 Census II/Octoverse: dependency and maintainer risks → expose versions and provenance.
- 2023 DevEx: feedback speed, cognitive load and flow → fast local feedback.
- 2024 Tidelift/DORA: maintainers have limited time; observed AI adoption/stability association is not causal → test release stability.
- 2025 Stack Overflow/METR/DORA: plausible incorrect AI code and debugging overhead → verify changes, not merely code generation.
- 2026 surveys and SWE-bench analysis: review overhead, context loss and incomplete test suites → preserve baseline scenarios and changed expectations. These are survey/experimental results, not universal facts; see exact numbers and caveats in the original Russian section.

## Full source-link inventory

All HTTP(S) Markdown source links from the preserved Russian README and core plan are retained here, including official downloads, language specifications, papers, repos, libraries and visual design references. Link availability has not been exhaustively rechecked.

<details>
<summary>Open all 267 source links</summary>

- [github.com/LuwnFM/Niron/releases](https://github.com/LuwnFM/Niron/releases)
- [github.com/LuwnFM/Niron/actions/workflows/ci.yml?query=branch%3Amain](https://github.com/LuwnFM/Niron/actions/workflows/ci.yml?query=branch%3Amain)
- [learn.microsoft.com/en-us/windows/win32/shell/fa-file-types](https://learn.microsoft.com/en-us/windows/win32/shell/fa-file-types)
- [learn.microsoft.com/en-us/windows/win32/shell/app-registration](https://learn.microsoft.com/en-us/windows/win32/shell/app-registration)
- [www.python.org/downloads/windows/](https://www.python.org/downloads/windows/)
- [adoptium.net/temurin/releases/?arch=x64&os=windows&package=jdk&version=21](https://adoptium.net/temurin/releases/?arch=x64&os=windows&package=jdk&version=21)
- [rustup.rs/](https://rustup.rs/)
- [visualstudio.microsoft.com/visual-cpp-build-tools/](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
- [www.msys2.org/](https://www.msys2.org/)
- [gcc.gnu.org/](https://gcc.gnu.org/)
- [github.com/llvm/llvm-project/releases](https://github.com/llvm/llvm-project/releases)
- [ziglang.org/download/](https://ziglang.org/download/)
- [dotnet.microsoft.com/download](https://dotnet.microsoft.com/download)
- [nodejs.org/en/download](https://nodejs.org/en/download)
- [www.typescriptlang.org/download/](https://www.typescriptlang.org/download/)
- [go.dev/dl/](https://go.dev/dl/)
- [dlang.org/download.html](https://dlang.org/download.html)
- [www.lua.org/download.html](https://www.lua.org/download.html)
- [julialang.org/downloads/](https://julialang.org/downloads/)
- [gcc.gnu.org/fortran/](https://gcc.gnu.org/fortran/)
- [kotlinlang.org/docs/command-line.html](https://kotlinlang.org/docs/command-line.html)
- [github.com/JetBrains/kotlin/releases](https://github.com/JetBrains/kotlin/releases)
- [www.swift.org/install/](https://www.swift.org/install/)
- [www.ruby-lang.org/en/downloads/](https://www.ruby-lang.org/en/downloads/)
- [rubyinstaller.org/](https://rubyinstaller.org/)
- [windows.php.net/download/](https://windows.php.net/download/)
- [dart.dev/get-dart](https://dart.dev/get-dart)
- [www.nasm.us/](https://www.nasm.us/)
- [wasmtime.dev/](https://wasmtime.dev/)
- [github.com/bytecodealliance/wasmtime/releases](https://github.com/bytecodealliance/wasmtime/releases)
- [developer.mozilla.org/](https://developer.mozilla.org/)
- [troupe.cs.au.dk/](https://troupe.cs.au.dk/)
- [troupe.cs.au.dk/userguide.pdf](https://troupe.cs.au.dk/userguide.pdf)
- [github.com/TroupeLang/Troupe](https://github.com/TroupeLang/Troupe)
- [github.com/TroupeLang/Troupe/tree/v2-master/compiler](https://github.com/TroupeLang/Troupe/tree/v2-master/compiler)
- [github.com/TroupeLang/Troupe/tree/v2-master/tests](https://github.com/TroupeLang/Troupe/tree/v2-master/tests)
- [www.ironlang.dev/](https://www.ironlang.dev/)
- [github.com/victorl2/iron-lang](https://github.com/victorl2/iron-lang)
- [docs.julialang.org/en/v1/](https://docs.julialang.org/en/v1/)
- [github.com/JuliaLang/julia](https://github.com/JuliaLang/julia)
- [github.com/python/cpython](https://github.com/python/cpython)
- [github.com/golang/go](https://github.com/golang/go)
- [github.com/rust-lang/rust](https://github.com/rust-lang/rust)
- [github.com/rust-lang/rustc-dev-guide](https://github.com/rust-lang/rustc-dev-guide)
- [github.com/openjdk/jdk](https://github.com/openjdk/jdk)
- [github.com/tc39/ecma262](https://github.com/tc39/ecma262)
- [github.com/v8/v8](https://github.com/v8/v8)
- [github.com/microsoft/TypeScript](https://github.com/microsoft/TypeScript)
- [github.com/whatwg/html](https://github.com/whatwg/html)
- [github.com/web-platform-tests/wpt](https://github.com/web-platform-tests/wpt)
- [github.com/llvm/llvm-project](https://github.com/llvm/llvm-project)
- [github.com/gcc-mirror/gcc](https://github.com/gcc-mirror/gcc)
- [github.com/rui314/chibicc](https://github.com/rui314/chibicc)
- [github.com/dlang/dmd](https://github.com/dlang/dmd)
- [github.com/dlang/phobos](https://github.com/dlang/phobos)
- [github.com/ValeLang/Vale](https://github.com/ValeLang/Vale)
- [github.com/valen-lang/Valen](https://github.com/valen-lang/Valen)
- [github.com/austral/austral](https://github.com/austral/austral)
- [github.com/modular/modular](https://github.com/modular/modular)
- [codeberg.org/ziglang/zig](https://codeberg.org/ziglang/zig)
- [ziglang.org/news/migrating-from-github-to-codeberg/](https://ziglang.org/news/migrating-from-github-to-codeberg/)
- [github.com/p-org/P](https://github.com/p-org/P)
- [github.com/dafny-lang/dafny](https://github.com/dafny-lang/dafny)
- [github.com/gleam-lang/gleam](https://github.com/gleam-lang/gleam)
- [github.com/roc-lang/roc](https://github.com/roc-lang/roc)
- [github.com/unisonweb/unison](https://github.com/unisonweb/unison)
- [github.com/nushell/nushell](https://github.com/nushell/nushell)
- [github.com/wren-lang/wren](https://github.com/wren-lang/wren)
- [github.com/koka-lang/koka](https://github.com/koka-lang/koka)
- [docs.julialang.org/en/v1/devdocs/jit/](https://docs.julialang.org/en/v1/devdocs/jit/)
- [github.com/munificent/craftinginterpreters](https://github.com/munificent/craftinginterpreters)
- [github.com/bytecodealliance/wasmtime/blob/main/cranelift/README.md](https://github.com/bytecodealliance/wasmtime/blob/main/cranelift/README.md)
- [research.cs.cornell.edu/jif/](https://research.cs.cornell.edu/jif/)
- [www.cs.cornell.edu/jif/doc/jif-3.3.0/language.html](https://www.cs.cornell.edu/jif/doc/jif-3.3.0/language.html)
- [www.normalesup.org/~simonet/soft/flowcaml/](https://www.normalesup.org/~simonet/soft/flowcaml/)
- [gallium.inria.fr/~simonet/soft/flowcaml/manual/](https://gallium.inria.fr/~simonet/soft/flowcaml/manual/)
- [www.cs.bu.edu/~hwxi/atslangweb/](https://www.cs.bu.edu/~hwxi/atslangweb/)
- [github.com/githwxi/ATS-Postiats](https://github.com/githwxi/ATS-Postiats)
- [www.cambridge.org/core/journals/journal-of-functional-programming/article/view-from-the-left/F8A44CAC27CCA178AF69DD84BC585A2D](https://www.cambridge.org/core/journals/journal-of-functional-programming/article/view-from-the-left/F8A44CAC27CCA178AF69DD84BC585A2D)
- [complogic.cs.mcgill.ca/beluga/](https://complogic.cs.mcgill.ca/beluga/)
- [github.com/Beluga-lang/Beluga](https://github.com/Beluga-lang/Beluga)
- [sampa.cs.washington.edu/research/approximation/enerj.html](https://sampa.cs.washington.edu/research/approximation/enerj.html)
- [ready.cs.washington.edu/~luisceze/publications/Enerj-pldi2011.pdf](https://ready.cs.washington.edu/~luisceze/publications/Enerj-pldi2011.pdf)
- [mathstat.dal.ca/~selinger/quipper/doc/](https://mathstat.dal.ca/~selinger/quipper/doc/)
- [www.mathstat.dal.ca/~selinger/papers/papers/pldi154-green.pdf](https://www.mathstat.dal.ca/~selinger/papers/papers/pldi154-green.pdf)
- [www.college-de-france.fr/sites/default/files/documents/gerard-berry/UPL8106359781114103786_Esterelv5_primer.pdf](https://www.college-de-france.fr/sites/default/files/documents/gerard-berry/UPL8106359781114103786_Esterelv5_primer.pdf)
- [www1.cs.columbia.edu/~sedwards/cec/](https://www1.cs.columbia.edu/~sedwards/cec/)
- [dart.dev/null-safety](https://dart.dev/null-safety)
- [dart.dev/tools/dart-compile](https://dart.dev/tools/dart-compile)
- [github.com/dart-lang/sdk](https://github.com/dart-lang/sdk)
- [docs.swift.org/swift-book/documentation/the-swift-programming-language/classesandstructures/](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/classesandstructures/)
- [www.swift.org/install/windows/](https://www.swift.org/install/windows/)
- [github.com/swiftlang/swift](https://github.com/swiftlang/swift)
- [docs.shader-slang.org/en/latest/](https://docs.shader-slang.org/en/latest/)
- [github.com/shader-slang/slang](https://github.com/shader-slang/slang)
- [www.ironlang.dev/guide/](https://www.ironlang.dev/guide/)
- [github.com/hyeons-lab/cera](https://github.com/hyeons-lab/cera)
- [github.com/hyeons-lab/cera/blob/main/cera-cli/Cargo.toml](https://github.com/hyeons-lab/cera/blob/main/cera-cli/Cargo.toml)
- [www.julialang.org/blog/2012/02/why-we-created-julia/](https://www.julialang.org/blog/2012/02/why-we-created-julia/)
- [www.csail.mit.edu/news/csails-julia-programming-language-launches-version-10](https://www.csail.mit.edu/news/csails-julia-programming-language-launches-version-10)
- [docs.julialang.org/en/v1/manual/performance-tips/](https://docs.julialang.org/en/v1/manual/performance-tips/)
- [docs.julialang.org/en/v1/manual/unicode-input/](https://docs.julialang.org/en/v1/manual/unicode-input/)
- [docs.julialang.org/en/v1/manual/methods/](https://docs.julialang.org/en/v1/manual/methods/)
- [docs.julialang.org/en/v1/manual/parallel-computing/](https://docs.julialang.org/en/v1/manual/parallel-computing/)
- [juliagpu.org/](https://juliagpu.org/)
- [docs.julialang.org/en/v1/manual/calling-c-and-fortran-code/](https://docs.julialang.org/en/v1/manual/calling-c-and-fortran-code/)
- [juliapy.github.io/PythonCall.jl/stable/pythoncall/](https://juliapy.github.io/PythonCall.jl/stable/pythoncall/)
- [docs.sciml.ai/DiffEqDocs/stable/](https://docs.sciml.ai/DiffEqDocs/stable/)
- [dataframes.juliadata.org/stable/](https://dataframes.juliadata.org/stable/)
- [fluxml.ai/Flux.jl/stable/](https://fluxml.ai/Flux.jl/stable/)
- [www.julialang.org/blog/2023/04/julia-1.9-highlights/](https://www.julialang.org/blog/2023/04/julia-1.9-highlights/)
- [erdani.org/research/hopl.pdf](https://erdani.org/research/hopl.pdf)
- [dlang.org/spec/spec.html](https://dlang.org/spec/spec.html)
- [dlang.org/spec/betterc.html](https://dlang.org/spec/betterc.html)
- [dlang.org/spec/garbage.html](https://dlang.org/spec/garbage.html)
- [dlang.org/spec/function.html](https://dlang.org/spec/function.html)
- [dlang.org/library/core/memory/gc.disable.html](https://dlang.org/library/core/memory/gc.disable.html)
- [dlang.org/spec/interfaceToC.html](https://dlang.org/spec/interfaceToC.html)
- [dlang.org/spec/importc](https://dlang.org/spec/importc)
- [dlang.org/spec/template.html](https://dlang.org/spec/template.html)
- [dlang.org/spec/function.html#interpretation](https://dlang.org/spec/function.html#interpretation)
- [dlang.org/library/core/memory.html](https://dlang.org/library/core/memory.html)
- [doc.rust-lang.org/book/ch04-01-what-is-ownership.html](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
- [dlang.org/areas-of-d-usage.html](https://dlang.org/areas-of-d-usage.html)
- [dconf.org/2016/talks/watson.html](https://dconf.org/2016/talks/watson.html)
- [github.com/eBay/tsv-utils](https://github.com/eBay/tsv-utils)
- [github.com/zesterer/chumsky](https://github.com/zesterer/chumsky)
- [github.com/zkat/miette](https://github.com/zkat/miette)
- [github.com/mitsuhiko/insta](https://github.com/mitsuhiko/insta)
- [lld.llvm.org/windows_support.html](https://lld.llvm.org/windows_support.html)
- [github.com/actions/runner-images](https://github.com/actions/runner-images)
- [github.com/actions/upload-artifact](https://github.com/actions/upload-artifact)
- [github.com/github/spec-kit](https://github.com/github/spec-kit)
- [github.com/keploy/keploy](https://github.com/keploy/keploy)
- [github.com/RustAudio/cpal](https://github.com/RustAudio/cpal)
- [github.com/ruuda/hound](https://github.com/ruuda/hound)
- [github.com/proptest-rs/proptest](https://github.com/proptest-rs/proptest)
- [github.com/rust-fuzz/cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz)
- [github.com/clap-rs/clap](https://github.com/clap-rs/clap)
- [github.com/rust-analyzer/rowan](https://github.com/rust-analyzer/rowan)
- [github.com/rust-lang/rust-analyzer](https://github.com/rust-lang/rust-analyzer)
- [github.com/tree-sitter/tree-sitter](https://github.com/tree-sitter/tree-sitter)
- [github.com/microsoft/language-server-protocol](https://github.com/microsoft/language-server-protocol)
- [learn.microsoft.com/en-us/dotnet/core/deploying/native-aot/interop](https://learn.microsoft.com/en-us/dotnet/core/deploying/native-aot/interop)
- [learn.microsoft.com/en-us/dotnet/standard/native-interop/pinvoke](https://learn.microsoft.com/en-us/dotnet/standard/native-interop/pinvoke)
- [github.com/dotnet/runtime](https://github.com/dotnet/runtime)
- [pkg.go.dev/cmd/cgo](https://pkg.go.dev/cmd/cgo)
- [docs.oracle.com/en/java/javase/21/docs/specs/jni/index.html](https://docs.oracle.com/en/java/javase/21/docs/specs/jni/index.html)
- [kotlinlang.org/docs/native-c-interop.html](https://kotlinlang.org/docs/native-c-interop.html)
- [github.com/JetBrains/kotlin](https://github.com/JetBrains/kotlin)
- [docs.python.org/3/extending/embedding.html](https://docs.python.org/3/extending/embedding.html)
- [docs.python.org/3/c-api/index.html](https://docs.python.org/3/c-api/index.html)
- [nodejs.org/api/n-api.html](https://nodejs.org/api/n-api.html)
- [nodejs.org/api/addons.html](https://nodejs.org/api/addons.html)
- [www.lua.org/manual/5.4/](https://www.lua.org/manual/5.4/)
- [www.lua.org/source/](https://www.lua.org/source/)
- [gcc.gnu.org/onlinedocs/gfortran/Interoperability-with-C.html](https://gcc.gnu.org/onlinedocs/gfortran/Interoperability-with-C.html)
- [docs.ruby-lang.org/en/master/extension_rdoc.html](https://docs.ruby-lang.org/en/master/extension_rdoc.html)
- [github.com/ruby/ruby](https://github.com/ruby/ruby)
- [www.php.net/manual/en/book.ffi.php](https://www.php.net/manual/en/book.ffi.php)
- [github.com/php/php-src](https://github.com/php/php-src)
- [dart.dev/interop/c-interop](https://dart.dev/interop/c-interop)
- [www.swift.org/documentation/](https://www.swift.org/documentation/)
- [learn.microsoft.com/en-us/cpp/build/x64-calling-convention](https://learn.microsoft.com/en-us/cpp/build/x64-calling-convention)
- [gitlab.com/x86-psABIs/x86-64-ABI](https://gitlab.com/x86-psABIs/x86-64-ABI)
- [webassembly.github.io/spec/](https://webassembly.github.io/spec/)
- [wasi.dev/](https://wasi.dev/)
- [component-model.bytecodealliance.org/](https://component-model.bytecodealliance.org/)
- [html.spec.whatwg.org/](https://html.spec.whatwg.org/)
- [www.w3.org/Style/CSS/](https://www.w3.org/Style/CSS/)
- [www.sqlite.org/c3ref/intro.html](https://www.sqlite.org/c3ref/intro.html)
- [zlib.net/manual.html](https://zlib.net/manual.html)
- [curl.se/libcurl/c/](https://curl.se/libcurl/c/)
- [wiki.libsdl.org/SDL3/FrontPage](https://wiki.libsdl.org/SDL3/FrontPage)
- [numpy.org/doc/stable/reference/c-api/](https://numpy.org/doc/stable/reference/c-api/)
- [docs.opencv.org/](https://docs.opencv.org/)
- [onnxruntime.ai/docs/api/c/](https://onnxruntime.ai/docs/api/c/)
- [docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/package-summary.html](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/package-summary.html)
- [github.com/google/gson](https://github.com/google/gson)
- [learn.microsoft.com/en-us/windows/win32/api/](https://learn.microsoft.com/en-us/windows/win32/api/)
- [learn.microsoft.com/en-us/windows/win32/coreaudio/wasapi](https://learn.microsoft.com/en-us/windows/win32/coreaudio/wasapi)
- [www.lua.org/manual/5.4/manual.html#4](https://www.lua.org/manual/5.4/manual.html#4)
- [github.com/LuwnFM/Niron/tree/main](https://github.com/LuwnFM/Niron/tree/main)
- [github.com/LuwnFM/Niron/blob/main/docs/language-core-plan.md](https://github.com/LuwnFM/Niron/blob/main/docs/language-core-plan.md)
- [doc.rust-lang.org/reference/items/external-blocks.html](https://doc.rust-lang.org/reference/items/external-blocks.html)
- [docs.oracle.com/en/java/javase/21/docs/specs/jni/invocation.html](https://docs.oracle.com/en/java/javase/21/docs/specs/jni/invocation.html)
- [rustc-dev-guide.rust-lang.org/mir/index.html](https://rustc-dev-guide.rust-lang.org/mir/index.html)
- [github.com/matiassingers/awesome-readme](https://github.com/matiassingers/awesome-readme)
- [github.com/othneildrew/Best-README-Template](https://github.com/othneildrew/Best-README-Template)
- [github.com/vitejs/vite](https://github.com/vitejs/vite)
- [github.com/tauri-apps/tauri](https://github.com/tauri-apps/tauri)
- [github.com/supabase/supabase](https://github.com/supabase/supabase)
- [github.com/appwrite/appwrite](https://github.com/appwrite/appwrite)
- [github.com/excalidraw/excalidraw](https://github.com/excalidraw/excalidraw)
- [github.com/raycast/extensions](https://github.com/raycast/extensions)
- [github.com/motiondivision/motion](https://github.com/motiondivision/motion)
- [github.com/abhisheknaiidu/awesome-github-profile-readme](https://github.com/abhisheknaiidu/awesome-github-profile-readme)
- [github.com/kautukkundan/Awesome-Profile-README-templates](https://github.com/kautukkundan/Awesome-Profile-README-templates)
- [github.com/elangosundar/awesome-README-templates](https://github.com/elangosundar/awesome-README-templates)
- [github.com/RichardLitt/standard-readme](https://github.com/RichardLitt/standard-readme)
- [github.com/topics/readme-template](https://github.com/topics/readme-template)
- [habr.com/ru/companies/mws/articles/919184/](https://habr.com/ru/companies/mws/articles/919184/)
- [docs.python.org/3/library/functions.html#len](https://docs.python.org/3/library/functions.html#len)
- [go.dev/ref/spec](https://go.dev/ref/spec)
- [doc.rust-lang.org/reference/keywords.html](https://doc.rust-lang.org/reference/keywords.html)
- [docs.oracle.com/en/java/javase/21/language/local-variable-type-inference.html](https://docs.oracle.com/en/java/javase/21/language/local-variable-type-inference.html)
- [developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import)
- [www.typescriptlang.org/docs/handbook/modules/reference.html](https://www.typescriptlang.org/docs/handbook/modules/reference.html)
- [html.spec.whatwg.org/multipage/text-level-semantics.html#the-abbr-element](https://html.spec.whatwg.org/multipage/text-level-semantics.html#the-abbr-element)
- [vale.dev/guide/functions](https://vale.dev/guide/functions)
- [vale.dev/vision/safety-generational-references](https://vale.dev/vision/safety-generational-references)
- [austral-lang.org/spec/spec.html](https://austral-lang.org/spec/spec.html)
- [mojolang.static.modular.com/nightly/docs/reference/function-declarations/](https://mojolang.static.modular.com/nightly/docs/reference/function-declarations/)
- [ziglang.org/documentation/](https://ziglang.org/documentation/)
- [docs.rs/cranelift-object/latest/cranelift_object/struct.ObjectModule.html](https://docs.rs/cranelift-object/latest/cranelift_object/struct.ObjectModule.html)
- [opensourcesurvey.org/2017/](https://opensourcesurvey.org/2017/)
- [research.google/pubs/modern-code-review-a-case-study-at-google/](https://research.google/pubs/modern-code-review-a-case-study-at-google/)
- [survey.stackoverflow.co/2019/#work-_-productivity](https://survey.stackoverflow.co/2019/#work-_-productivity)
- [www.linuxfoundation.org/hubfs/2020FOSSContributorSurveyReport_121020.pdf](https://www.linuxfoundation.org/hubfs/2020FOSSContributorSurveyReport_121020.pdf)
- [www.microsoft.com/en-us/research/publication/the-space-of-developer-productivity-theres-more-to-it-than-you-think/](https://www.microsoft.com/en-us/research/publication/the-space-of-developer-productivity-theres-more-to-it-than-you-think/)
- [www.linuxfoundation.org/research/census-ii-of-free-and-open-source-software-application-libraries](https://www.linuxfoundation.org/research/census-ii-of-free-and-open-source-software-application-libraries)
- [octoverse.github.com/2022/state-of-open-source.html](https://octoverse.github.com/2022/state-of-open-source.html)
- [doi.org/10.1145/3610285](https://doi.org/10.1145/3610285)
- [assets-eu-01.kc-usercontent.com/55017e37-262d-017b-afd6-daa9468cbc30/b68bf5fd-fa26-4bfd-b8b7-b9cffe5907ef/2024-tidelift-state-of-the-open-source-maintainer-report-1.pdf](https://assets-eu-01.kc-usercontent.com/55017e37-262d-017b-afd6-daa9468cbc30/b68bf5fd-fa26-4bfd-b8b7-b9cffe5907ef/2024-tidelift-state-of-the-open-source-maintainer-report-1.pdf)
- [dora.dev/research/2024/dora-report/2024-dora-accelerate-state-of-devops-report.pdf](https://dora.dev/research/2024/dora-report/2024-dora-accelerate-state-of-devops-report.pdf)
- [survey.stackoverflow.co/2025/ai](https://survey.stackoverflow.co/2025/ai)
- [arxiv.org/abs/2507.09089](https://arxiv.org/abs/2507.09089)
- [metr.substack.com/p/2026-02-24-uplift-update](https://metr.substack.com/p/2026-02-24-uplift-update)
- [dora.dev/research/2025/dora-report/](https://dora.dev/research/2025/dora-report/)
- [survey.stackoverflow.co/2026/technology/data](https://survey.stackoverflow.co/2026/technology/data)
- [www.linuxfoundation.org/hubfs/Research%20Reports/Navigating-Open-Source-Software-Development-in-the-Generative-AI-Era.pdf](https://www.linuxfoundation.org/hubfs/Research%20Reports/Navigating-Open-Source-Software-Development-in-the-Generative-AI-Era.pdf)
- [www.linuxfoundation.org/press/new-lf-research-survey-shows-generative-ai-cuts-open-source-coding-time-in-half-but-25-of-incoming-pull-requests-are-considered-ai-slop](https://www.linuxfoundation.org/press/new-lf-research-survey-shows-generative-ai-cuts-open-source-coding-time-in-half-but-25-of-incoming-pull-requests-are-considered-ai-slop)
- [github.blog/news-insights/octoverse/octoverse-commits-pushes-reach-new-highs-in-2026-as-developers-build-with-agents/](https://github.blog/news-insights/octoverse/octoverse-commits-pushes-reach-new-highs-in-2026-as-developers-build-with-agents/)
- [software-lab.org/publications/icse2026_SWE-bench-correctness.pdf](https://software-lab.org/publications/icse2026_SWE-bench-correctness.pdf)
- [survey.stackoverflow.co/2026/technology/data/languages](https://survey.stackoverflow.co/2026/technology/data/languages)
- [packaging.python.org/en/latest/flow/](https://packaging.python.org/en/latest/flow/)
- [docs.python.org/3/library/typing.html](https://docs.python.org/3/library/typing.html)
- [go.dev/blog/survey2024-h1-results](https://go.dev/blog/survey2024-h1-results)
- [go.dev/doc/gc-guide](https://go.dev/doc/gc-guide)
- [doc.rust-lang.org/cargo/guide/](https://doc.rust-lang.org/cargo/guide/)
- [blog.rust-lang.org/2026/03/02/2025-State-Of-Rust-Survey-results/](https://blog.rust-lang.org/2026/03/02/2025-State-Of-Rust-Survey-results/)
- [blog.rust-lang.org/inside-rust/2022/04/04/lang-roadmap-2024/](https://blog.rust-lang.org/inside-rust/2022/04/04/lang-roadmap-2024/)
- [docs.oracle.com/en/java/javase/25/docs/specs/man/jpackage.html](https://docs.oracle.com/en/java/javase/25/docs/specs/man/jpackage.html)
- [developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Equality_comparisons_and_sameness](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Equality_comparisons_and_sameness)
- [www.typescriptlang.org/docs/handbook/2/basic-types.html#erased-types](https://www.typescriptlang.org/docs/handbook/2/basic-types.html#erased-types)
- [developer.mozilla.org/en-US/docs/Web/HTML/Guides/Constraint_validation](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Constraint_validation)
- [ziglang.org/documentation/#C](https://ziglang.org/documentation/#C)
- [www.cisa.gov/sites/default/files/2023-12/The-Case-for-Memory-Safe-Roadmaps-508c.pdf](https://www.cisa.gov/sites/default/files/2023-12/The-Case-for-Memory-Safe-Roadmaps-508c.pdf)
- [isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines)
- [vale.dev/](https://vale.dev/)
- [mojolang.org/docs/manual/python/](https://mojolang.org/docs/manual/python/)
- [ziglang.org/documentation/master/#Memory](https://ziglang.org/documentation/master/#Memory)
- [p-org.github.io/P/advanced/psemantics/](https://p-org.github.io/P/advanced/psemantics/)
- [p-org.github.io/P/getstarted/usingP/](https://p-org.github.io/P/getstarted/usingP/)
- [dafny.org/dafny/DafnyRef/DafnyRef](https://dafny.org/dafny/DafnyRef/DafnyRef)
- [dafny.org/latest/OnlineTutorial/Lemmas](https://dafny.org/latest/OnlineTutorial/Lemmas)
- [gleam.run/](https://gleam.run/)
- [tour.gleam.run/data-types/results/](https://tour.gleam.run/data-types/results/)
- [www.roc-lang.org/docs/main/langref/platforms/](https://www.roc-lang.org/docs/main/langref/platforms/)
- [www.unison-lang.org/docs/the-big-idea/](https://www.unison-lang.org/docs/the-big-idea/)
- [www.unison-lang.org/docs/usage-topics/testing/](https://www.unison-lang.org/docs/usage-topics/testing/)
- [www.nushell.sh/book/pipelines.html](https://www.nushell.sh/book/pipelines.html)
- [wren.io/](https://wren.io/)
- [wren.io/embedding/](https://wren.io/embedding/)
- [go.dev/doc/security/fuzz/](https://go.dev/doc/security/fuzz/)
- [keploy.io/docs/developer/overview/](https://keploy.io/docs/developer/overview/)
- [docs.github.com/en/pull-requests/reference/status-checks](https://docs.github.com/en/pull-requests/reference/status-checks)

</details>

## Additional implementation references

[Native language, FFI, layout and tooling comparison](references-extra.en.md) · [Русский](references-extra.ru.md). These supplement the original reference inventory.
