# 0.2 design checkpoint: compilation units before modules

[Русский](multifile.ru.md)

Historical checkpoint before file modules. The current experimental relative imports and aliases are documented in the [core plan](language-core-plan.en.md) and [README](../README.md).

## Plan traceability

Core plan sections 3 (collect declarations before bodies), 5 (modules/resources), and 8 (precise diagnostics and reproducible checks), plus growth criteria order 1 (modules, symbols, typed representation). The previous compiler checked one file. This step introduces file identity and an explicitly supplied set of files, preserving the existing grammar and ABI. It is not a new import system.

## Practical case

Before: put main and all helper functions in one source.
After: separate a reusable arithmetic helper and main; invoke the compiler with a single additional flag per file.

```text
# main.niron
fn main
    print(add(20, 22))
```

```text
# helpers.nrn
function add(a Integer, b Integer) returns Integer
    return a + b
```

```text
niron run main.niron --source helpers.nrn
```

Expected stdout: 42 followed by newline. Python imports and Rust modules offer namespaces and visibility; neither is copied at this checkpoint. The CLI file-list option is a provisional development interface, not final module syntax. One shared symbol table, deterministic source order, no implicit imports, duplicate declarations rejected by existing rules. One valid main in the supplied set. Each file retains its own indentation, BOM and Unicode coordinates. File identity is internal; JSON retains old coordinate objects and adds a related_file field when needed.

## Acceptance

- Execute a helper called across files (including a path containing a space); check with JSON.
- Duplicate main across files: E100, correct primary and related file and coordinates.
- Malformed indentation in an additional file: E001 points to that file.
- Repeated source path: tool error 2. Output cannot overwrite any supplied source.
- All existing single-file, formatter, typed local, ABI and portable package checks must still pass.
- No new runtime or external compiler dependency. No new ownership, type, or async semantics. Compile performance impact not yet measured; files are loaded once in explicit order and existing semantic/backend passes are reused.

Tests are added in tests/cli.rs; passing status comes from CI, not from this design record. Before completing modules, define import resolution, cycles, namespace visibility and aliases, and test with real file/library scenarios. Do not mark modules complete based on this checkpoint.

## File-module preview

A file can import another Niron file by path under an explicit alias:

```text
# main.niron
import "math.nrn" as math

fn main
    print(math.add(20, 22))
```

```text
# math.nrn
public fn add(a Integer, b Integer) returns Integer
    return a + b
```

Run `niron run main.niron`. The compiler follows imports recursively. Paths use `/` and are relative to the importing file's physical directory. Both source extensions work, including paths with spaces and Unicode. A file reached through different paths is resolved once by canonical path. Cycles report the closing import and a related import when one is available.

Each file owns its alias table. Qualified calls can reach only declarations marked `public` or `pub` in the named file. Imported files can call their own private functions. Their imports are available inside that file, so callers use a direct import to call a dependency themselves. The patterns `import "…" as name` and the `public`/`pub` modifier are contextual and keep existing identifiers usable. Calls across modules use the same ABI as calls within one Niron file. Native `extern` declarations remain unique by external symbol name.

The entry file and explicitly passed `--source` files share their legacy function namespace and entry point. Imports discovered from them use their own namespaces and cannot provide the program entry point. When a file is both imported and listed explicitly, the alias exposes only its public functions while the explicit files retain access to their shared namespace. Formatting requires only the file being formatted.

This preview chooses file paths so a reader can trace each dependency without a manifest, package registry or module search path. This is useful for splitting small CLI applications while package and standard-library conventions are still being designed.
