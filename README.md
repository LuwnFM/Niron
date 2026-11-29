<p align="center">
  <img src="docs/assets/niron-readme-en.png" alt="Niron — Readable source. Native execution. Portable toolchain." width="640">
</p>
<p align="center">English · <a href="README.ru.md">Русский</a></p>
<p align="center">
  <a href="https://github.com/LuwnFM/Niron/actions/workflows/ci.yml"><img alt="Compiler checks" src="https://github.com/LuwnFM/Niron/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/LuwnFM/Niron/releases"><img alt="Release" src="https://img.shields.io/github/v/release/LuwnFM/Niron?label=release"></a>
</p>
<p align="center">
  <img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-2575b9">
  <img alt="Linux x64" src="https://img.shields.io/badge/Linux-x64-59636e">
  <a href="LICENSING.md"><img alt="MIT or Apache 2.0 or GPLv3" src="https://img.shields.io/badge/license-MIT%20%2F%20Apache%202.0%20%2F%20GPLv3-168a80"></a>
</p>
<p align="center"><strong><a href="https://github.com/LuwnFM/Niron/releases/latest/download/Niron-Windows-x64.zip">Download Windows x64 (ZIP)</a></strong> · <a href="https://github.com/LuwnFM/Niron/releases">Releases</a></p>
<p align="center"><a href="#windows-x64-installation">Get started</a> · <a href="#language">Language</a> · <a href="#roadmap">Roadmap</a></p>
<p align="center"><a href="https://luwnfm.github.io/Niron/">Website</a> · <a href="docs/language-core-plan.en.md">Specification</a> · <a href="CONTRIBUTING.md">Contribute</a> · <a href="https://github.com/LuwnFM/Niron/issues">Issues</a></p>

**Release notes** [v0.2.3](docs/releases/0.2.3.md)

> [!NOTE]
> Niron is an early prototype, not a stable language specification. See [the latest published release](https://github.com/LuwnFM/Niron/releases/latest) for the current downloadable version. Planned features are distinguished from implemented behavior.

Niron is a general-purpose programming language developed by **LuwnFM**. The Rust compiler checks source code, Cranelift generates native object code, and a linker produces console executables. Niron aims to make code readable for humans and easy to check after changes by humans or automated coding tools. Its behavior-first experiment begins with comparison of named native test observations. Windows 10 x64 is the first target; Linux x64 is also supported and tested. The portable Windows compiler needs no separately installed Rust, Zig, Visual Studio Build Tools or Windows SDK.

```text
function add(a Integer, b Integer) returns Integer
    return a + b

fn main
    print(add(20, 22))
```

**Start now:** extract the binary ZIP, run `Niron-Associate.cmd` if desired, open `examples/hello.niron`, then run `Niron-Check.cmd` for diagnostics.

## Contents

- [Current capabilities](#current-capabilities)
- [Windows installation](#windows-x64-installation)
- [Runtimes and compilers for testing](#runtimes-and-compilers-for-testing)
- [Build from source](#build-from-source)
- [Formatting and language](#formatting)
- [External libraries](#external-libraries)
- [Architecture and tests](#architecture-and-tests)
- [Design growth risk](#design-growth-risk)
- [Roadmap](#roadmap)
- [Contributing and licensing](#contributing)
- [References and research](#references)
- [Architecture audit and development plan](#architecture-audit-and-development-plan)
- [Detailed core plan](docs/language-core-plan.en.md) · [complete original Russian README](README.ru.md) · [original Russian specification](docs/language-core-plan.md)

## Current capabilities

| Area | Implemented |
| --- | --- |
| Compiler | Rust 1.93.0, Cranelift 0.128.3, native PE/EXE on Windows x64 and ELF on Linux x64; Zig-based cross-compilation to Windows from Linux |
| Language | Functions, modules, Integer, Float64, Boolean, UTF-8 Text, owned Buffer and IntList, control flow and checked integer arithmetic |
| CLI | check, check --json, build, run, launch, direct source path, format, format --check, test, test --json, test --against, help |
| Tests | Native execution, negative diagnostics, formatting, portable package and file association checks in CI |

## Windows x64 installation

Download **[Niron-Windows-x64.zip](https://github.com/LuwnFM/Niron/releases/latest/download/Niron-Windows-x64.zip)** from Releases → Assets. Do not download the automatically generated Source code archives: they have no niron.exe. If needed, use the ZIP inside the latest successful [Compiler checks artifact](https://github.com/LuwnFM/Niron/actions/workflows/ci.yml?query=branch%3Amain).

```text
Niron-Windows-x64/
├── niron.exe
├── Niron-Associate.cmd
├── Niron-Check.cmd
├── START-HERE.txt
├── README.md
├── toolchain/
│   ├── rust-lld.exe
│   ├── console.obj
│   ├── kernel32.lib
│   └── ucrtbase.lib
├── examples/
│   ├── hello.niron
│   ├── control.nrn
│   └── interop/
├── docs/
└── licenses/
```

Extract the entire archive once to a permanent directory; keep the compiler and toolchain together. Compare the SHA-256 with the release's SHA256SUMS.txt if desired.

```powershell
Get-FileHash .\Niron-Windows-x64.zip -Algorithm SHA256
```

From inside the extracted folder:

```powershell
.\niron.exe build .\examples\hello.niron -o hello.exe
.\hello.exe
```

```text
Hello from Niron!
42
```

Ordinary builds and execution work offline without separately installed language toolchains. Generated EXEs depend on Windows system DLLs including Universal CRT. The portable compiler needs its adjacent toolchain folder.

Run Niron-Check.cmd to test compilation, native execution, Unicode, JSON diagnostics, formatting, errors and interop. It uses a system-only PATH and unavailable Zig/C compiler paths for core checks, restoring optional runtimes for adapter tests. It creates a local Niron-Check-*.zip containing a summary, commands and full stdout/stderr. Review personal paths and redact sensitive information before sharing. Missing optional runtimes are SKIP, not a core failure.

Compatibility validation includes native Windows and Linux execution and optional Python and Java adapter checks. CI uses Windows Server 2022 and Ubuntu 24.04. A completely clean Windows installation and Explorer integration remain separate compatibility checks.

### Double-click source files

1. Extract the complete package, retaining toolchain/ next to niron.exe.
2. Run Niron-Associate.cmd once. It registers .niron and .nrn for the current user without admin rights.
3. Double-click a trusted sample. Interactive launch keeps the console open until Enter.

If Windows already uses another application, choose Niron or niron.exe with Open with. The script does not forcibly modify protected UserChoice. Rerun after moving the package; use Niron-Associate.cmd --remove to remove the registration. Change an existing default manually in Windows settings.

```powershell
.\niron.exe run .\examples\hello.niron
.\niron.exe launch .\examples\hello.niron
.\niron.exe .\examples\hello.niron
```

run does not wait for Enter. launch and direct paths pause only with interactive input and output, so redirected CI does not block. Sources are text, not executable binaries; run only trusted source. Registration is voluntary. [Windows file types](https://learn.microsoft.com/en-us/windows/win32/shell/fa-file-types) · [Application registration](https://learn.microsoft.com/en-us/windows/win32/shell/app-registration).

## Runtimes and compilers for testing

**Only the binary ZIP is required for basic use.** Python and Java are optional for the full current adapter suite; the Rust demo DLL is prebuilt. Other compilers are for source development or future fixtures, not a requirement for using Niron.

<details>
<summary>Current adapter checks and source build prerequisites</summary>

| Component | Official download | Purpose | Check |
| --- | --- | --- | --- |
| Python | [Windows](https://www.python.org/downloads/windows/) | Optional adapter, CI 3.12 | python --version |
| Java | [Temurin JDK 21 x64](https://adoptium.net/temurin/releases/?arch=x64&os=windows&package=jdk&version=21) | Optional adapter, JDK rather than JRE | java -version |
| Rust/Cargo | [rustup](https://rustup.rs/) | Source build, pinned 1.93.0 | rustc --version |
| MSVC and Windows SDK | [Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) | Windows source build, Desktop development with C++ | cl in developer prompt |
| GCC | [MSYS2](https://www.msys2.org/) · [GCC](https://gcc.gnu.org/) | C ABI fixtures / Linux C11; not a replacement for MSVC Rust target | gcc --version |
| Clang | [LLVM](https://github.com/llvm/llvm-project/releases) | Alternative fixture compiler | clang --version |
| Zig | [Downloads](https://ziglang.org/download/) | 0.15.2, packaging and cross-compilation | zig version |

</details>

Add Python and Java to PATH, optionally JAVA_HOME; adapters also accept NIRON_PYTHON and NIRON_JAVA. Do not install other runtimes just to run current tests.

<details>
<summary>Future optional interop environments</summary>

| Language | Official download | Planned check |
| --- | --- | --- |
| C#/.NET | [.NET SDK](https://dotnet.microsoft.com/download) | Native AOT / P/Invoke |
| JavaScript | [Node.js](https://nodejs.org/en/download) | IPC / Node-API |
| TypeScript | [TypeScript](https://www.typescriptlang.org/download/) | Compiled JS; Node/npm |
| Go | [Go](https://go.dev/dl/) | cgo / exports; may need C compiler |
| D | [D](https://dlang.org/download.html) | DMD/LDC C ABI |
| Lua | [Lua](https://www.lua.org/download.html) | Embedded VM; official source |
| Julia | [Julia](https://julialang.org/downloads/) | C API, numerical libraries |
| Fortran | [MSYS2](https://www.msys2.org/) · [GNU Fortran](https://gcc.gnu.org/fortran/) | ISO_C_BINDING |
| Kotlin | [CLI](https://kotlinlang.org/docs/command-line.html) · [Releases](https://github.com/JetBrains/kotlin/releases) | JVM/JDK and Kotlin/Native |
| Swift | [Install](https://www.swift.org/install/) | C interop, target SDK |
| Ruby | [Downloads](https://www.ruby-lang.org/en/downloads/) · [RubyInstaller](https://rubyinstaller.org/) | runtime / IPC |
| PHP | [Windows](https://windows.php.net/download/) | FFI / IPC |
| Dart | [SDK](https://dart.dev/get-dart) | FFI |
| Assembly | [NASM](https://www.nasm.us/) · [LLVM](https://github.com/llvm/llvm-project/releases) | object files and ABI |
| WebAssembly | [Wasmtime](https://wasmtime.dev/) · [Releases](https://github.com/bytecodealliance/wasmtime/releases) | future runtime |
| HTML/CSS | [MDN](https://developer.mozilla.org/) | UI markup; no native compiler needed |

</details>

Research languages are design references, not required installs. Check OS support before installing any future SDK; not all versions support Windows 10. CI will pin versions and build test fixtures as integrations are added.

## Build from source

Windows: install rustup for x64 MSVC, Visual Studio C++ Build Tools, and Zig 0.15.2 on PATH. rust-toolchain.toml pins Rust 1.93.0; Cargo.lock pins dependencies.

```powershell
cargo build --locked
.\target\debug\niron.exe check examples\hello.niron --json
.\target\debug\niron.exe build examples\hello.niron -o hello.exe
.\hello.exe
```

Linux x64: use a C11 compiler supporting checked arithmetic (GCC or Clang); Zig is required for Windows cross-builds.

```sh
cargo run --locked -- run examples/control.nrn
cargo run --locked -- build examples/hello.niron --target windows-x64 -o hello.exe
```

NIRON_ZIG selects Zig; CC selects the Linux C compiler. build writes an EXE/ELF; run builds a temporary executable and returns its exit code. check performs syntax and type checking without linking.

## Formatting

```sh
cargo run --locked -- format examples/control.nrn
cargo run --locked -- format examples/control.nrn --check
```

format writes formatted source to stdout. By default it preserves comments, alias spellings, string literals, BOM and line endings. Use `--style full` or `--style short` to normalize only grammatical aliases; identifiers and qualified calls are preserved. `--check` returns 0 if unchanged, 1 for formatting differences or syntax errors. Combine `--check --style full` (or `short`) to enforce one project convention.

## Language

```text
function Niron returns Text
    return "Hello from Niron!"

fn main
    print(Niron())
    let result = 6 * 7
    prnt(result)
```

- Source extensions: .niron and .nrn. Both appear in [examples](examples).
- Entry main has no parameters or return value. Calls use parentheses. A typed declaration is function add(left Integer, right Integer) returns Integer.
- Four spaces per block; blank lines and # comments do not change nesting; LF/CRLF supported. No block colons or braces.
- let declares immutable locals; variable/var mutable locals. Initializers determine local types. Block scope, case-sensitive names.
- Integer is signed i64; Boolean; Text literals are UTF-8. Arguments and operands evaluate left to right with standard arithmetic precedence. Integer division truncates toward zero. R001 = overflow; R002 = division/remainder by zero.
- if/else, while, for index from start to end, break, continue, return. Conditions require Boolean. Integer ranges are half-open, bounds are evaluated once, and the index is immutable and local. Return analysis treats a loop as potentially skipped.
- Short forms are `Int` for `Integer`, `Bool` for `Boolean`, `fn` for `function`, `var` for `variable`, `pub` for `public`, and `prnt` for `print`. Run `niron help Int` or `niron help pub` for the canonical names.

check --json includes ok, path and diagnostics with code, message and range. Coordinates are one-based; columns count Unicode characters; end column is exclusive. Process exit codes: 0 success, 1 source or arithmetic error, 2 tool invocation or linking failure. Binary file I/O and named test scenarios are available; microphone access remains planned.

## External libraries

```text
extern function sample_add(left Integer, right Integer) returns Integer

fn main
    print(sample_add(19, 23))
```

```powershell
.\niron.exe build .\examples\interop\native.nrn --library .\examples\interop\niron_demo_bridge.lib -o native.exe
Copy-Item .\examples\interop\niron_demo_bridge.dll .
.\native.exe
```

Windows accepts object files, static libraries and import .lib files. Put the demo DLL next to the executable. Linux inputs must match ELF x64. Repeat --library as required. check validates signatures; build resolves symbols with the linker.

**Native Rust and C-compatible libraries:** the declaration must match the C ABI export. Integer corresponds to signed int64_t/i64. Float64 corresponds to C double/Rust f64. Results may be Integer, Float64 or Void. Strings, pointers, callbacks and structs are not supported yet. Do not depend on Rust's unstable native ABI.

**Python/Java:** the Rust demo adapter invokes installed Python 3.8+ or JDK 11+ as separate processes using PATH or NIRON_PYTHON / NIRON_JAVA. Java's Bridge.java must accompany the generated EXE. These are standard-library demonstrations, not direct package or JAR imports. CPython embedding and JNI are planned separately.

## Architecture and tests

```mermaid
flowchart TD
    S[Source] --> P[syntax.rs: lexer, parser, AST]
    P --> H[semantics.rs: names, types, typed tree]
    H --> C[codegen.rs: Cranelift IR, COFF or ELF]
    C --> L[Linker]
    R[runtime/console.c] --> L --> X[Native EXE or ELF]
```

Runtime implements entry, output and checked arithmetic. Windows console uses Unicode API; redirected output is UTF-8.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```


### Core implementation

The frontend is separated into AST, lexer, parser and formatter modules. The typed HIR is independent of semantic checking and code generation; local slots retain source types. The backend uses one-byte Boolean values in Niron calls and locals, signed 64-bit Integer values, and native pointers for Text and Buffer. The external C ABI supports signed 64-bit integers and binary64 floating-point numbers. File modules, scoped collection ownership and reference-counted Text are available as a development preview. Exclusive call-scoped borrowing is available for Buffer and IntList; shared references, generics and async remain planned. See [growth criteria](docs/design-growth.en.md).


### Multiple source files (development preview)

The compiler can explicitly combine source files into one compilation unit without changing the existing function syntax:

```text
niron check main.niron --source helpers.nrn --json
niron run main.niron --source helpers.nrn
niron build main.niron --source helpers.nrn -o app.exe
```

Repeat `--source` to add files. Declarations are collected before bodies are checked; they currently share one function namespace and require exactly one valid main across the supplied files. No implicit directory scanning or package resolution occurs. Format operates on individual files. JSON reports the actual diagnostic file in `file` and adds `diagnostics[0].related_file` for a related location in another file; single-file coordinates and exit codes are unchanged. Repeated canonical paths and outputs resolving to any input source are rejected. To load a separate module automatically, use `import "math.nrn" as math` and call its `public fn` functions as `math.add(20, 22)`. [File-module syntax and examples](docs/multifile.en.md#file-module-preview).

### Buffer ownership (development preview)

```text
fn next_byte(bytes Buffer) returns Int
    return buffer_pop(bytes)

fn main
    var bytes = buffer()
    buffer_push(bytes, 42)
    print(next_byte(move bytes))
```

A `Buffer` parameter takes ownership. Write `move bytes` to transfer an existing owner, or pass a new buffer or a call returning `Buffer`. A function declared `returns Buffer` transfers ownership back to its caller. A mutable local can take a new buffer after a move or replace an existing allocation. The checker reports E116 when a buffer may already have moved. Still-owned buffers are released on block exit or return. [Example with branches, loops and returned owners](examples/ownership.nrn).

### Exclusive call-scoped borrowing

```text
fn append(bytes borrow Buffer, value Int)
    buffer_push(bytes, value)

fn main
    var bytes = buffer()
    append(bytes, 42)
    print(buffer_pop(bytes))
```

The parameter declaration specifies borrowing; a named argument is borrowed automatically, or may still be written as `borrow bytes`. Ownership transfer still requires `move`. Borrowed parameters do not take ownership. They cannot be moved, stored as owners or returned as references. Another argument cannot access the same exclusively borrowed collection. Nested reborrowing is allowed. [Current rules](docs/core-0.2.3.en.md#borrowing-and-loops).

### Files and typed status

`file_read(path, bytes)` appends bytes to a named Buffer. `file_write(path, bytes)` creates or truncates the output and writes bytes in insertion order. Both use the buffer for the call and return `FileStatus`. Compare with `FileStatus.ok` or handle `not_found`, `permission_denied`, `invalid_path` and `io_error`. A failed read leaves the buffer unchanged. A write failure can leave partial output. Relative paths start at the running program's working directory. [Binary copy example](examples/files.nrn).

### Scalars, text, collections and tests

`Float64` accepts decimal literals such as `1.25`, supports IEEE 754 arithmetic and comparisons, and has no implicit conversion from `Int`. Use `to_float64(Integer)` for binary64 rounding to nearest, ties to even, and `to_integer(Float64)` (short form `to_int`) for truncation toward zero. NaN, infinity and out-of-range values fail with R009. Text is immutable UTF-8. Use `+` to concatenate it, `length` or `len` to count Unicode code points, and `text_bytes` to count encoded bytes.

`int_list()` creates an owning `IntList`. Use `list_push`, `list_pop`, `list_get` and `list_set` on a named list. Indices start at zero. `length` also counts list elements or bytes in `Buffer`. Invalid indices and popping an empty list fail with R008.

Use `test name` and `assert(condition)` to write tests. Run all declared tests with `niron test examples/core-tests.nrn`. Use `--filter` for a name substring and `--json` for structured results. Each test runs in a fresh process and temporary working directory. A test-only source needs no `main`.

[Executable example](examples/core.nrn) · [Test suite](examples/core-tests.nrn)

### Behavior-first preview

```sh
niron test examples/core-tests.nrn --json > baseline.json
niron test examples/core-tests.nrn --against baseline.json --json
```

Save the baseline in UTF-8 before changing code. For Windows PowerShell 5, use the explicit UTF-8 save command in the [comparison contract](docs/core-0.2.2.en.md#behavior-comparison). Uniquely named tests are compared by exit status and output, distinguishing changed definitions and observations. Full two-version Git comparison, fixed external inputs and side-effect comparisons remain planned. Tests are not a sandbox.

### Computational universality (development checkpoint)

A restricted local-owner byte buffer introduces expandable storage: `var tape = buffer()`, `buffer_push(tape, 42)`, `buffer_pop(tape)`, `buffer_empty(tape)`. Two independent buffers plus the existing finite control simulate a Turing-machine tape in the idealized unbounded-storage model. No extra toolchain, general move/borrow syntax, generics or async is needed. The implementation is covered by native examples, cleanup sanitizer checks and portable-package validation. [Proof, constraints and tests](docs/computability.en.md) · [Русский](docs/computability.ru.md).

## Implementation identity and ecosystem

Niron has its own line-oriented lexer, indentation parser, AST, type/resource checker, typed HIR, native lowering, formatter and behavior comparison. These implement Niron's semantics; Cranelift and the linker remain external components. Conventional algorithms are deliberately reused where suitable. The objective is a coherent readable native language with explicit resource boundaries, equivalent full/short names and built-in behavior checks, not novelty in every algorithm.

[Implementation comparison with Rust 1.93.0, abbreviation contract, tool status and roadmap](docs/implementation-identity.en.md) · [Русский](docs/implementation-identity.ru.md).

### Development ABI inventory

`niron abi interface.nrn --target windows-x64` emits the checked scalar C ABI imports as versioned JSON, without linking or requiring main. `niron run main.nrn --library fixture.o` accepts explicit link inputs. See [ABI contract](docs/abi.en.md). The same command reports experimental `struct` declarations with field offsets, size and alignment. [Record layout preview](docs/record-layout.en.md). Record construction, field reading, whole-value copies, nested fields and internal function arguments/results are implemented in this development checkpoint. Integer, Boolean, Float64 and immutable reference-counted Text are supported as leaves. Mutable local fields are assignable; module-qualified public types and constructors are supported; unique Buffer/IntList fields support whole-record moves, disjoint field borrowing and direct collection operations; methods, partial moves and aggregate FFI remain planned. These are development-branch additions; release notes identify published versions.

### Core-first priorities

Keep Cranelift and measure actual compile time, startup, executable size and runtime before considering another backend. The immediate work is aggregate layouts, uniform typed failures, generic collections and safe FFI boundaries; platform-specific audio/bot examples remain acceptance scenarios, not simultaneous product tracks. [Core-first acceptance gates and current loop rules](docs/core-0.2.3.en.md).

Build profiles: `niron build file.nrn --opt none|speed|size` (choose one value; default none). These configure Cranelift rather than adding a backend. The test suite checks identical output across the three modes. For local measurements, run `python3 scripts/benchmark.py --compiler <path-to-niron>` from the source checkout. It reports build and run medians and executable sizes; no universal speedup is promised.

## Design growth risk

**Ownership, generics and async must not erode Python-like readability.** Safety and static semantics remain non-negotiable. Establish modules, type representation and minimal resource lifetime/cleanup before dynamic strings and collections. Add generics after core types; infer obvious arguments and demand explicit constraints only where necessary. Introduce async after resource safety and a real bot use case, with clear cancellation, error and scheduling semantics.

Every significant feature needs before/after practical examples, positive and negative tests, actionable diagnostics, an unambiguous semantic rule, compatibility and formatter checks, and performance measurements where relevant. Avoid needless annotations and hidden unsafe behavior. See [design acceptance criteria](docs/design-growth.en.md) · [Русский](docs/design-growth.md).

## Roadmap

| Stage | Status | Completion criterion |
| --- | --- | --- |
| 0 Grammar/examples | Prototype works | Declarations, calls, blocks, control flow and aliases covered |
| 1 First EXE | Portable package verified | Native output, Unicode, exit codes; clean Windows still open |
| 2 Core/tooling | Preview | Named scenarios run with `niron test`. |
| 3 Resources/files | Partial | File modules, buffer ownership, exclusive call-scoped borrowing and byte I/O with FileStatus work. General results and file handles remain planned. |
| 4 Microphone/WAV | Planned | Five-second recording, level display, device and mock tests |
| 5 Bot/behavior | Comparison preview | Named test observation comparison is available; commands, scheduling, mock clock and full Git-based check --against baseline remain planned |
| 6 Platforms/C ABI | Partial | Same semantic/application tests on both OSes; ownership/error conventions |

Version proposals: 0.1 foundation; 0.2 core/modules/dynamic strings/numbers/collections/test; 0.3 resource safety/FFI; 0.4 interop ecosystem; 0.5 applications; 0.6 deterministic behavior comparisons; 0.7–0.9 tools, optimization, packages, stable ABI and platforms; 1.0 stable specification, stdlib and compatibility rules. These are planning milestones, not promises or final syntax.

## Contributing

Choose a stage and corresponding specification rule. For new behavior, propose examples before changing semantics. Trace syntax → semantics → codegen and add executable or negative regression cases, including diagnostic code/range. Verify format idempotence and behavior preservation. Run the tests above; record exact commit, commands, platforms and remaining limitations. See [CONTRIBUTING.md](CONTRIBUTING.md), [governance](GOVERNANCE.md), [security](SECURITY.md) and [privacy](PRIVACY.md).

### Licensing and authorship

Original Niron materials (compiler, runtime, tools, examples, documentation, website and artwork) are available under **MIT OR Apache-2.0 OR GPL-3.0-only**, at your option. See [LICENSE](LICENSE), [full license texts](LICENSES) and [LICENSING.md](LICENSING.md).

- Public maintainer: LuwnFM.
- No separate contributor agreement, royalties, activation or compulsory commercial contact.
- Independently authored applications may be closed-source or commercial; respect the licenses of any included components.
- Third-party materials retain their own licenses and notices. Existing releases retain their original terms. A license grant covers only material the licensors are authorized to license.
- Contributions follow the same open-source terms; see [CONTRIBUTING.md](CONTRIBUTING.md).

## References

[Additional native language and FFI references](docs/references-extra.en.md) · [Русский](docs/references-extra.ru.md).

[Complete English reference catalog, research summary and source inventory](docs/references.en.md) · [Original detailed Russian references](docs/language-core-plan.md#9-исходники-языков-и-куда-в-них-смотреть).

Primary references: Python (readability), Go (tooling), Rust/Austral/D (resources), C/C++/Zig (ABI), Java/JavaScript/TypeScript (tooling and interop), Julia/Mojo/Valen (interop), P/Dafny/Roc/Gleam/Unison (behavior and errors), Nushell/Wren/Koka/Troupe (structured IO, embedding, effects and concurrency). Research: Vale, Jif, Flow Caml, ATS, Epigram, Beluga, EnerJ, Quipper, Esterel, Dart, Swift, Slang and Iron; Cera is an inference engine, not a language. HTML/CSS inform declarative interfaces.

Compiler and source research includes CPython, Go compiler, rustc/MIR, OpenJDK, ECMAScript/V8, TypeScript, WHATWG/WPT, LLVM/Clang, GCC/chibicc, DMD/Phobos, Zig, Cranelift. Exact source links and original trade-off descriptions are preserved in the linked catalog. Other tools and candidate dependencies: CPAL/Hound, Clap, parser/grammar testing, fuzzing, editor integration and release automation. Do not copy external code without verifying rights and the source version.

## Architecture audit and development plan

The native compiler and core tooling work, with several resource and interoperability features still experimental. The following sections describe the current architecture and development priorities. See [README.ru.md](README.ru.md) for the Russian edition.

### 1. Interoperability priorities

Prefer a common ABI/API rather than a separate compiler implementation for every language.

```mermaid
flowchart LR
    N[Niron] --> C[C ABI: C, C++, Rust, D, Zig, Go]
    N --> R[Runtime API: Python, JVM, .NET, Lua]
    N --> I[IPC / RPC: JS and other languages]
    N -. future .-> W[WebAssembly]
```

<details>
<summary>Full interoperability priority matrix</summary>

| Language | Route | Priority |
| --- | --- | --- |
| C | C ABI | Required |
| C++ | C-compatible wrappers | Required |
| Rust | extern C, DLL, static library | Required |
| Python | CPython API / process | Required |
| Java | JNI / process | High |
| C#/.NET | Native AOT / P/Invoke | High |
| JavaScript | Node.js / process / embedded engine | High |
| TypeScript | Compiled JavaScript | High |
| Go | C ABI / process | High |
| Zig | C ABI | High |
| D | C ABI | High |
| Lua | Embedded interpreter | Medium |
| Julia | C API, numerical libraries | Medium |
| Fortran | ISO_C_BINDING | Medium |
| Kotlin | JVM or Kotlin/Native | Medium |
| Swift | C-compatible interfaces | Medium |
| Ruby | Runtime API / IPC | Low |
| PHP | Runtime API / IPC | Low |
| Dart | FFI / IPC | Low |
| Assembly | Object files / ABI | High |
| WebAssembly | Separate execution environment | Future |

</details>

HTML/CSS are useful for UI, not direct native calls. C++ and Rust require stable C boundaries. .NET Native AOT can export native entry points. Plan bidirectional interop rather than only calling foreign code from Niron.

### 2. Interoperability depth

| Capability | Status |
| --- | --- |
| Import external integer functions and DLL | Working |
| Static library linkage | Supported; dedicated tests needed |
| Python and Java process adapters | Working |
| Direct CPython embedding, JVM/JNI, package/JAR imports | Not implemented |
| Niron exports, DLL generation, wrapper generation | Not implemented |
| Float64 C ABI | Implemented and tested |
| FFI strings, arrays, structs, pointers, callbacks | Not implemented |
| External memory ownership and typed errors | Not implemented |

Python: optional CPython API, reference and thread handling, package loading and overhead measurements. Java: JNI Invocation API, objects, JAR and exception handling. Rust: expand C ABI to data, callbacks and explicit errors. C/C++: test real libraries using C-compatible interfaces.

<details>
<summary>Practical library fixtures</summary>

| Library | Exercise |
| --- | --- |
| [SQLite](https://www.sqlite.org/c3ref/intro.html) | Queries, strings, handles, errors and cleanup |
| [zlib](https://zlib.net/manual.html) | Buffers, compression/decompression |
| [libcurl](https://curl.se/libcurl/c/) | Local HTTP, callbacks and failure |
| [SDL3](https://wiki.libsdl.org/SDL3/FrontPage) | Windows, input/events, devices |
| [NumPy](https://numpy.org/doc/stable/reference/c-api/) | Arrays, dtype, ownership |
| [OpenCV](https://docs.opencv.org/) | Images and C wrappers |
| [ONNX Runtime](https://onnxruntime.ai/docs/api/c/) | Models, tensors, CPU/GPU, errors |
| [Java Collections](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/package-summary.html) | Objects, lists, strings |
| [Gson](https://github.com/google/gson) | JSON and third-party JAR |
| [Windows API](https://learn.microsoft.com/en-us/windows/win32/api/) · [WASAPI](https://learn.microsoft.com/en-us/windows/win32/coreaudio/wasapi) | Native system calls, files and audio |
| [Lua](https://www.lua.org/manual/5.4/) | Embedded VM, errors, cleanup |

</details>

Start with SQLite after the necessary types and ownership conventions. All external runtimes remain optional.

### 3. Requirements status

<details>
<summary>Detailed implemented and planned requirements</summary>

| Requirement | Status |
| --- | --- |
| .niron/.nrn, native EXE, Windows x64 | Implemented and tested |
| Linux x64 | Implemented |
| Integer/Int, Boolean/Bool, function/fn, print/prnt, variable/var, public/pub | Implemented |
| microphone/mic | Planned |
| length/len | Implemented for Text, Buffer and IntList |
| Indentation, no braces, local type inference, static typing | Implemented |
| Integer arithmetic, overflow, functions, parameters | Implemented |
| Branches, while, integer range for, break, continue, immutable bindings | Implemented |
| UTF-8 Text | Immutable dynamic text, concatenation and reference-counted cleanup |
| Explicit multi-file compilation | Implemented with relative imports and aliases |
| Modules/imports | Experimental relative file imports, aliases and public functions |
| Ownership, borrow, automatic cleanup | Buffer and IntList moves, exclusive call-scoped borrowing and scoped cleanup; shared references planned |
| Typed errors | FileStatus implemented; general Result/Option planned |
| Separate IR | Own typed HIR and Cranelift IR; independent MIR/optimization pipeline planned |
| JSON diagnostics, formatter | Implemented |
| Alias help and style | Eight implemented alias pairs; optional full/short style checks |
| `niron test` | Implemented for named source tests |
| `check --against` | Full Git-based workflow planned; local `test --against` preview implemented |
| Mock external resources | Planned |
| File IO/stdlib | Binary file read/write via Buffer and FileStatus; broader library planned |
| Microphone/WAV, scheduled bot | Planned |
| Benchmarks | Local build/run/size measurement script available |
| Definition lookup, editor integration | Planned |

</details>

Original stages 0 and 1 are prototype-complete; 2, 3, 5 and 6 have partial implementations, and 4 (audio) is planned. Research ideas are not implemented just because they are referenced.

### 4. Compiler architecture

Current limitations: file modules with explicit relative paths, Integer/Boolean/Float64, immutable Text, single-owner Buffer and IntList, FileStatus; no generic collections or shared/persistent references (exclusive call-scoped borrowing is available), first diagnostic only, Integer/Float64 external parameters and Integer/Float64/Void external results, minimal C runtime, process adapters return i64::MIN on failure (ambiguous sentinel). The current tests/cli.rs contains Rust integration tests, including direct launch, typed-local and multi-file regression tests; the portable diagnostic suite has separate checks. Do not confuse test functions with package checks.

Proposed gradual separation (not a rewrite):

```mermaid
flowchart TD
    S[Project sources] --> F[Frontend: lexer, parser, AST, imports, types]
    F --> H[Typed HIR]
    H --> M[MIR: control flow, ownership, errors, optimization]
    M --> B[Cranelift backend] --> L[Linker] --> X[Windows / Linux]
    M -. future .-> W[Wasm]
    R[Runtime, stdlib, FFI] --> L
    D[Diagnostics, CLI, test, LSP] --- F
```

```text
src/
  frontend/   lexer, parser, AST, source positions
  semantic/   symbols, types, modules
  hir/        typed tree
  mir/        control flow, cleanup, ownership
  backend/    Cranelift, targets, linker
  diagnostics/
  cli/
runtime/      platform, allocation, resource/FFI support
stdlib/       files, collections, time, JSON, audio
interop/      native, Python, JVM, .NET, IPC adapters
tools/        formatter, tests, editor/LSP
tests/        compiler, ABI, runtime, integration
benchmarks/   compile and runtime measurements
examples/
docs/
```

Reuse the current typed tree as HIR; add MIR only when needed. Avoid empty abstractions and dozens of placeholders. Define actual type layouts before dynamic memory or complex ABI; improve diagnostic recovery and file-aware spans. Keep Cranelift as the initial backend.

### 5. Simplicity

```python
def add(a: int, b: int) -> int:
    return a + b

print(add(20, 22))
```

```text
function add(a Integer, b Integer) returns Integer
    return a + b

fn main
    print(add(20, 22))
```

Prioritize readability, not character count. Infer types where unambiguous; use one import model, automatic cleanup on normal paths, short explicit errors, one project manifest, one build command, built-in test tooling, unified profiling, generated docs, aliases with one canonical meaning and generated FFI wrappers. The following is illustrative **future syntax**, not valid current code:

```text
import filesystem as fs
let content = fs.read_text("notes.txt")
import python.numpy as np
let values = np.array([1, 2, 3])
```

Resource ownership and error propagation must be defined before these examples are finalized.

### 6. Language feature priorities

| Priority | Features |
| --- | --- |
| Critical | Dynamic strings, arrays/lists, byte buffers, modules, Float32/Float64 |
| High | Integer widths, structs, enums, maps, logic, Option/Result, ownership/borrowing, generic collections, interfaces and collection iteration |
| Medium | Pattern matching, closures, threads, async/await |
| Later | Compile-time evaluation, SIMD, GPU |
| Requires decision | Macros |
| Optional | Class inheritance, garbage collector |

Apply the growth gate above: implement layout and ownership foundations first, then collections and generic abstractions, then async.

### 7. Independence

Four separate goals: running normal user programs without Rust/Python/Zig (achieved); compiling with a portable Windows distribution without separate build tools (achieved); writing an in-house linker/backend (not implemented and not currently necessary); self-hosting the compiler in Niron (not implemented, optional long-term). Source builds still use Rust, C and Zig as applicable. A portable toolchain is not a claim that the project contains no third-party code.

### 8. Extended test plan

All 30 selected future checks are retained below. Checkboxes track tasks, not passed results.

**Compiler**
- [ ] All CLI commands
- [ ] Valid and invalid programs
- [ ] Formatting idempotence
- [ ] Random and malformed sources
- [ ] Multi-file builds

**Interoperability**
- [ ] C and C++
- [ ] Rust, Go, Zig and D
- [ ] Python and Java
- [ ] C#/.NET
- [ ] JavaScript/Node.js
- [ ] Callbacks and exports
- [ ] Strings, structs and buffers

**Memory and reliability**
- [ ] Memory leaks
- [ ] Array bounds
- [ ] Double free
- [ ] Use after free
- [ ] Foreign library errors
- [ ] Recovery after failure

**Platform**
- [ ] Offline
- [ ] Windows 10 and 11
- [ ] Linux x64
- [ ] Paths with spaces and Cyrillic
- [ ] No administrator privileges
- [ ] Completely clean OS

**Performance**
- [ ] Compile time
- [ ] Launch time
- [ ] Executable size
- [ ] RAM usage
- [ ] CPU load
- [ ] Foreign-call latency

CI should build language fixtures and optional integrations. End users should retain one comprehensive Niron-Check.cmd.

### 9. Release planning

See [Roadmap](#roadmap): 0.2 core; 0.3 resource safety; 0.4 interop; 0.5 practical applications; 0.6 behavior comparison; 0.7–0.9 stabilization; 1.0 stable language. Versions are proposals.

### 10. Project principles

Human-friendly (readable syntax), AI-friendly (precise semantics and machine-readable errors), interop-first (existing libraries), standalone (portable native distribution), behavior-first (check changes in observable behavior), native-first (measured performance). The distinctive opportunity is to make verification of changes, including AI-generated changes, as convenient as writing code.

ABI tests must cover both directions, layout/alignment, call conventions, ownership, explicit errors instead of sentinels, load/version failures and exception containment. Test real libraries and synthetic fixtures. Preserve the implemented Text and collection resource contracts; define layout, allocation failure and cleanup before extending them to aggregate and generic types. Shared references remain planned.

[Core plan](docs/language-core-plan.en.md) · [Growth policy](docs/design-growth.en.md) · [All original references](docs/references.en.md).

## Documentation design references

[awesome-readme](https://github.com/matiassingers/awesome-readme), [Best-README-Template](https://github.com/othneildrew/Best-README-Template), [Vite](https://github.com/vitejs/vite), [Tauri](https://github.com/tauri-apps/tauri), [Supabase](https://github.com/supabase/supabase), [Appwrite](https://github.com/appwrite/appwrite), [Excalidraw](https://github.com/excalidraw/excalidraw), [Raycast](https://github.com/raycast/extensions), [Motion](https://github.com/motiondivision/motion). Own logo, working release links, grouped badges, Mermaid and collapsible technical tables; no fictional stats or demos.

English is the primary public documentation language. Russian remains supported. The Russian edition retains detailed research; the English edition reorganizes repetitive material and links to the underlying studies. See [translation status](docs/localization.md).

## Release validation

Windows and Linux CI checks native execution, compiler diagnostics, resource cleanup and interoperability. Windows package self-checks are separate from Rust integration tests. See [the latest release](https://github.com/LuwnFM/Niron/releases/latest) and the release notes linked at the top for version-specific verification; historical results are recorded in the release notes. The computational-universality argument concerns idealized semantics, not infinite physical memory.

Development checkpoint: inline nested records support forward type references, nested field paths, value copies and reference-counted Text fields. See [record layout and cleanup](docs/record-layout.en.md). Record names are scoped by module; `pub struct` exposes a type and its constructor. Unique collection fields support whole-record ownership and field-sensitive borrowing; independent fields can be borrowed simultaneously.
