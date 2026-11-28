mod abi;
mod behavior;
mod codegen;
mod diagnostic;
mod hir;
mod layout;
mod semantics;
mod source;
mod syntax;

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use codegen::{Optimization, Target};
use diagnostic::Diagnostic;
use syntax::AliasStyle;

const USAGE: &str = "Usage:
  niron check <file.niron|file.nrn> [--source <file>]... [--json]
  niron build <file.niron|file.nrn> [--source <file>]... [-o <file>] [--target windows-x64|linux-x64] [--opt none|speed|size] [--library <file>]...
  niron test <file.niron|file.nrn> [--source <file>]... [--filter <name>] [--against <report.json>] [--json] [--library <file>]...
  niron abi <file.niron|file.nrn> [--source <file>]... [--target windows-x64|linux-x64]
  niron run <file.niron|file.nrn> [--source <file>]... [--library <file>]...
  niron launch <file.niron|file.nrn> (pause in an interactive console)
  niron <file.niron|file.nrn> (same as launch)
  niron format <file.niron|file.nrn> [--check] [--style preserve|full|short]
  niron help [function|fn|print|prnt|variable|var|public|pub|Integer|Int|Boolean|Bool|Text|Buffer|buffer|move|borrow|FileStatus|file_read|file_write|IntList|Float64|to_float64|to_integer|to_int|length|len|text_bytes|test|assert|for|break|continue]
";

enum Action {
    Abi,
    Check,
    Build,
    Run,
    Test,
    Format,
}

struct Options {
    action: Action,
    source: PathBuf,
    additional_sources: Vec<PathBuf>,
    output: Option<PathBuf>,
    libraries: Vec<PathBuf>,
    target: Option<Target>,
    json: bool,
    format_check: bool,
    alias_style: AliasStyle,
    optimization: Optimization,
    filter: Option<String>,
    against: Option<PathBuf>,
}

fn options(action: Action, arguments: Vec<OsString>) -> Result<Options, String> {
    let mut source = None;
    let mut additional_sources = Vec::new();
    let mut output = None;
    let mut libraries = Vec::new();
    let mut target = None;
    let mut json = false;
    let mut format_check = false;
    let mut alias_style = None;
    let mut optimization = None;
    let mut filter = None;
    let mut against = None;
    let mut flags = true;
    let mut arguments = arguments.into_iter();
    while let Some(argument) = arguments.next() {
        match (flags, argument.to_str()) {
            (true, Some("--")) => flags = false,
            (true, Some("--json")) if matches!(action, Action::Check | Action::Test) && !json => {
                json = true
            }
            (true, Some("--filter")) if matches!(action, Action::Test) && filter.is_none() => {
                let name = arguments
                    .next()
                    .and_then(|value| value.into_string().ok())
                    .filter(|value| !value.is_empty())
                    .ok_or("expected a nonempty UTF-8 test name filter")?;
                filter = Some(name);
            }
            (true, Some("--against")) if matches!(action, Action::Test) && against.is_none() => {
                against = Some(PathBuf::from(
                    arguments.next().ok_or("expected a baseline report path")?,
                ));
            }
            (true, Some("--style"))
                if matches!(action, Action::Format) && alias_style.is_none() =>
            {
                alias_style = Some(match arguments.next().as_deref().and_then(OsStr::to_str) {
                    Some("preserve") => AliasStyle::Preserve,
                    Some("full") => AliasStyle::Full,
                    Some("short") => AliasStyle::Short,
                    _ => return Err("expected a style of preserve, full or short".into()),
                });
            }
            (true, Some("--opt")) if matches!(action, Action::Build) && optimization.is_none() => {
                optimization = Some(match arguments.next().as_deref().and_then(OsStr::to_str) {
                    Some("none") => Optimization::None,
                    Some("speed") => Optimization::Speed,
                    Some("size") => Optimization::Size,
                    _ => return Err("expected an optimization of none, speed or size".into()),
                });
            }
            (true, Some("--check")) if matches!(action, Action::Format) && !format_check => {
                format_check = true;
            }
            (true, Some("-o" | "--output"))
                if matches!(action, Action::Build) && output.is_none() =>
            {
                output = Some(PathBuf::from(
                    arguments.next().ok_or("expected an output path")?,
                ));
            }
            (true, Some("--source")) if !matches!(action, Action::Format) => {
                let path = arguments
                    .next()
                    .ok_or("expected an additional source path")?;
                additional_sources.push(PathBuf::from(path));
            }
            (true, Some("--library"))
                if matches!(action, Action::Build | Action::Test | Action::Run) =>
            {
                let path = arguments.next().ok_or("expected a library path")?;
                libraries.push(PathBuf::from(path));
            }
            (true, Some("--target"))
                if matches!(action, Action::Build | Action::Abi) && target.is_none() =>
            {
                target = Some(match arguments.next().as_deref().and_then(OsStr::to_str) {
                    Some("windows-x64") => Target::Windows,
                    Some("linux-x64") => Target::Linux,
                    _ => return Err("expected a target of windows-x64 or linux-x64".into()),
                });
            }
            (true, Some(flag)) if flag.starts_with('-') => {
                return Err(format!("unexpected option '{flag}'"));
            }
            _ if source.is_none() => source = Some(PathBuf::from(argument)),
            _ => return Err("expected exactly one source file".into()),
        }
    }
    Ok(Options {
        action,
        source: source.ok_or("expected a source file")?,
        additional_sources,
        output,
        libraries,
        target,
        json,
        format_check,
        alias_style: alias_style.unwrap_or_default(),
        optimization: optimization.unwrap_or_default(),
        filter,
        against,
    })
}

fn report(file: &Path, related_file: Option<&Path>, error: &Diagnostic, json: bool) {
    if json {
        let mut result = serde_json::json!({
            "ok": false, "file": file.to_string_lossy(), "diagnostics": [error]
        });
        if let Some(related_file) = related_file
            && related_file != file
        {
            result["diagnostics"][0]["related_file"] =
                serde_json::json!(related_file.to_string_lossy());
        }
        println!("{result}");
    } else {
        let span = error.span;
        eprintln!(
            "{}:{}:{}: error [{}]: {}",
            file.display(),
            span.line,
            span.column,
            error.code,
            error.message
        );
        if let Some(related) = &error.related {
            eprintln!(
                "  related: {}:{}:{}",
                related_file.unwrap_or(file).display(),
                related.line,
                related.column
            );
        }
        if let Some(help) = &error.help {
            eprintln!("  help: {help}");
        }
    }
}

fn write_error(path: &Path, error: io::Error) -> String {
    format!("{}: {error}", path.display())
}

fn link(
    program: &hir::Program,
    entry: hir::FunctionId,
    target: Target,
    directory: &Path,
    libraries: &[PathBuf],
    optimization: Optimization,
) -> Result<PathBuf, String> {
    let object = directory.join("program.o");
    let executable = directory.join(if target == Target::Windows {
        "program.exe"
    } else {
        "program"
    });
    let libraries = libraries
        .iter()
        .map(|path| {
            if !path.is_file() {
                return Err(format!("library file not found: {}", path.display()));
            }
            std::path::absolute(path).map_err(|error| write_error(path, error))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let bytes = codegen::object(program, entry, target, optimization)
        .map_err(|error| format!("native code generation failed: {error}"))?;
    fs::write(&object, bytes).map_err(|error| write_error(&object, error))?;

    let toolchain = std::env::current_exe()
        .map_err(|error| format!("could not locate the compiler: {error}"))?
        .with_file_name("toolchain");
    let (mut command, tool) = if target == Target::Windows && toolchain.is_dir() {
        portable_linker(&toolchain, &object, &executable)?
    } else {
        source_linker(target, directory, &object, &executable)?
    };
    let output = command
        .args(libraries)
        .output()
        .map_err(|error| format!("could not start {}: {error}", tool.to_string_lossy()))?;
    if !output.status.success() {
        return Err(format!(
            "linking failed ({}):\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(executable)
}

fn portable_linker(
    toolchain: &Path,
    object: &Path,
    executable: &Path,
) -> Result<(Command, OsString), String> {
    let linker = toolchain.join("rust-lld.exe");
    let runtime = toolchain.join("console.obj");
    let kernel = toolchain.join("kernel32.lib");
    let crt = toolchain.join("ucrtbase.lib");
    for file in [&linker, &runtime, &kernel, &crt] {
        if !file.is_file() {
            return Err(format!(
                "incomplete Niron toolchain: {} is missing",
                file.display()
            ));
        }
    }
    let mut destination = OsString::from("/out:");
    destination.push(executable);
    let mut command = Command::new(&linker);
    command
        .args([
            "-flavor",
            "link",
            "/nologo",
            "/machine:x64",
            "/subsystem:console",
            "/entry:niron_start",
            "/nodefaultlib",
        ])
        .arg(destination)
        .arg(object)
        .args([runtime, kernel, crt]);
    Ok((command, linker.into_os_string()))
}

fn source_linker(
    target: Target,
    directory: &Path,
    object: &Path,
    executable: &Path,
) -> Result<(Command, OsString), String> {
    let runtime = directory.join("console.c");
    fs::write(&runtime, include_bytes!("../runtime/console.c"))
        .map_err(|error| write_error(&runtime, error))?;
    let (mut command, tool) =
        if target == Target::Linux && Target::host().ok() == Some(Target::Linux) {
            let tool = std::env::var_os("CC").unwrap_or_else(|| "cc".into());
            (Command::new(&tool), tool)
        } else {
            let tool = std::env::var_os("NIRON_ZIG").unwrap_or_else(|| "zig".into());
            let triple = match target {
                Target::Windows => "x86_64-windows-gnu",
                Target::Linux => "x86_64-linux-gnu",
            };
            let mut command = Command::new(&tool);
            command.args(["cc", "-target", triple]);
            (command, tool)
        };
    if target == Target::Linux {
        command.arg("-no-pie");
    }
    command
        .args(["-std=c11", "-O2"])
        .arg(object)
        .arg(runtime)
        .arg("-o")
        .arg(executable);
    Ok((command, tool))
}

fn format_source(path: &Path, source: &str, check: bool, style: AliasStyle) -> Result<u8, String> {
    let formatted = match syntax::format(source, style) {
        Ok(formatted) => formatted,
        Err(error) => {
            report(path, None, &error, false);
            return Ok(1);
        }
    };
    if check {
        if formatted != source {
            eprintln!("{}: needs formatting", path.display());
            return Ok(1);
        }
    } else {
        io::stdout()
            .lock()
            .write_all(formatted.as_bytes())
            .map_err(|error| format!("could not write formatted source: {error}"))?;
    }
    Ok(0)
}

fn run_tests(
    program: &hir::Program,
    project: &source::Project,
    options: &Options,
) -> Result<u8, String> {
    let selected: Vec<_> = program
        .tests
        .iter()
        .filter(|case| {
            options
                .filter
                .as_ref()
                .is_none_or(|filter| case.name.contains(filter))
        })
        .collect();
    let baseline = options
        .against
        .as_ref()
        .map(|path| behavior::Report::read(path, &options.filter))
        .transpose()?;
    if selected.is_empty() && baseline.is_none() {
        return Err("no test matches --filter".into());
    }
    if baseline.is_some() {
        let mut names = std::collections::BTreeSet::new();
        for case in &selected {
            if !names.insert(&case.name) {
                return Err(format!(
                    "ambiguous test name '{}'; use unique names for comparison",
                    case.name
                ));
            }
        }
    }
    let target = Target::host()?;
    let mut failed = 0;
    let mut results = Vec::new();
    for case in selected {
        // Every case runs in a fresh directory and process.
        let temporary = tempfile::tempdir().map_err(|error| error.to_string())?;
        let executable = link(
            program,
            case.entry,
            target,
            temporary.path(),
            &options.libraries,
            options.optimization,
        )?;
        let output = Command::new(&executable)
            .current_dir(temporary.path())
            .output()
            .map_err(|error| write_error(&executable, error))?;
        let passed = output.status.success();
        if !passed {
            failed += 1;
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        if !options.json {
            println!("{} {}", if passed { "PASS" } else { "FAIL" }, case.name);
            if !passed {
                eprint!("{stdout}{stderr}");
            }
        }
        results.push(behavior::Observation {
            name: case.name.clone(),
            file: project.path(case.span.file).to_string_lossy().into_owned(),
            scenario_fingerprint: project.scenario_fingerprint(case),
            observed: behavior::Observed {
                ok: passed,
                exit_code: output.status.code(),
                utf8_output: std::str::from_utf8(&output.stdout).is_ok()
                    && std::str::from_utf8(&output.stderr).is_ok(),
                stdout: stdout.into_owned(),
                stderr: stderr.into_owned(),
            },
        });
    }
    let mut report = behavior::Report::new(options.filter.clone(), failed == 0, results);
    let comparison = baseline
        .as_ref()
        .map(|baseline| report.compare(baseline))
        .transpose()?;
    if let Some(comparison) = &comparison {
        report.ok &= comparison.ok;
    }
    if options.json {
        let mut value = serde_json::to_value(&report).map_err(|error| error.to_string())?;
        if let Some(comparison) = &comparison {
            value["comparison"] =
                serde_json::to_value(comparison).map_err(|error| error.to_string())?;
        }
        println!("{value}");
    } else {
        println!("{} passed, {failed} failed", report.tests.len() - failed);
        if let Some(comparison) = &comparison {
            for case in &comparison.cases {
                println!("BEHAVIOR {} {}", case.status, case.name);
            }
        }
    }
    Ok(u8::from(!report.ok))
}

fn execute(options: Options) -> Result<u8, String> {
    if matches!(options.action, Action::Format) {
        let source = fs::read_to_string(&options.source)
            .map_err(|error| write_error(&options.source, error))?;
        return format_source(
            &options.source,
            &source,
            options.format_check,
            options.alias_style,
        );
    }
    let mut project = source::Project::load(&options.source, &options.additional_sources)?;
    let mode = match options.action {
        Action::Abi => semantics::CheckMode::Interface,
        Action::Test => semantics::CheckMode::Tests,
        _ => semantics::CheckMode::Executable,
    };
    let program = match project.check(mode) {
        Ok(program) => program,
        Err(error) => {
            report(
                project.path(error.span.file),
                error.related.as_ref().map(|span| project.path(span.file)),
                &error,
                options.json || matches!(options.action, Action::Abi),
            );
            return Ok(1);
        }
    };

    match options.action {
        Action::Abi => {
            let target = options.target.map_or_else(Target::host, Ok)?;
            println!("{}", abi::report(&program, target));
            Ok(0)
        }
        Action::Test => run_tests(&program, &project, &options),
        Action::Format => unreachable!("formatting is handled before type checking"),
        Action::Check => {
            if options.json {
                println!(
                    "{}",
                    serde_json::json!({
                        "ok": true, "file": options.source.to_string_lossy(), "diagnostics": [],
                    })
                );
            }
            Ok(0)
        }
        Action::Build => {
            let target = options.target.map_or_else(Target::host, Ok)?;
            let output = options
                .output
                .unwrap_or_else(|| options.source.with_extension(target.executable()));
            if project.contains_output(&output) {
                return Err("the output path resolves to the source file".into());
            }
            let parent = output
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            let temporary =
                tempfile::tempdir_in(parent).map_err(|error| write_error(parent, error))?;
            let executable = link(
                &program,
                program.entry.expect("the checker requires main"),
                target,
                temporary.path(),
                &options.libraries,
                options.optimization,
            )?;
            fs::rename(executable, &output).map_err(|error| write_error(&output, error))?;
            println!("{}", output.display());
            Ok(0)
        }
        Action::Run => {
            let target = Target::host()?;
            let temporary = tempfile::tempdir().map_err(|error| error.to_string())?;
            let executable = link(
                &program,
                program.entry.expect("the checker requires main"),
                target,
                temporary.path(),
                &options.libraries,
                options.optimization,
            )?;
            let status = Command::new(&executable)
                .status()
                .map_err(|error| write_error(&executable, error))?;
            Ok(status
                .code()
                .and_then(|code| u8::try_from(code).ok())
                .unwrap_or(1))
        }
    }
}

fn is_source_path(path: &OsStr) -> bool {
    Path::new(path)
        .extension()
        .and_then(OsStr::to_str)
        .is_some_and(|ext| ext.eq_ignore_ascii_case("niron") || ext.eq_ignore_ascii_case("nrn"))
}

fn cli(mut arguments: impl Iterator<Item = OsString>) -> Result<u8, String> {
    let command = arguments.next();
    if let Some(path) = command.as_deref().filter(|path| is_source_path(path)) {
        if arguments.next().is_some() {
            return Err("expected exactly one source file".into());
        }
        let args = vec![OsString::from("--"), path.to_owned()];
        return execute(options(Action::Run, args)?);
    }
    let command = command.as_deref().and_then(OsStr::to_str);
    let action = match command {
        Some("abi") => Action::Abi,
        Some("check") => Action::Check,
        Some("build") => Action::Build,
        Some("run" | "launch") => Action::Run,
        Some("format") => Action::Format,
        Some("test") => Action::Test,
        Some("help" | "--help" | "-h") | None => {
            let topic = arguments.next();
            if arguments.next().is_some() {
                return Err("expected at most one help topic".into());
            }
            match topic.as_deref().and_then(OsStr::to_str) {
                Some("function" | "fn") => {
                    println!("function (short form: fn) declares a function.")
                }
                Some("print" | "prnt") => println!(
                    "print (alias: prnt) prints an Integer, Boolean, Text or FileStatus followed by a newline."
                ),
                Some("variable" | "var") => {
                    println!("variable (short form: var) declares a mutable local binding.")
                }
                Some("public" | "pub") => {
                    println!("public (short form: pub) exposes a function through a module alias.")
                }
                Some("Integer" | "Int") => {
                    println!("Integer (short form: Int) is a signed 64-bit integer.")
                }
                Some("Boolean" | "Bool") => {
                    println!("Boolean (short form: Bool) has two values: true and false.")
                }
                Some("Text" | "length" | "len" | "text_bytes") => {
                    println!("Text holds UTF-8 and supports concatenation with '+'.");
                    println!(
                        "length (len) counts Unicode code points in Text or elements in a collection."
                    );
                    println!("text_bytes counts UTF-8 bytes.");
                }
                Some("Float64" | "to_float64" | "to_integer" | "to_int") => {
                    println!("Float64 is an IEEE 754 binary64 number.");
                    println!("to_float64(Integer) rounds to nearest, ties to even.");
                    println!(
                        "to_integer (to_int) truncates Float64 toward zero; invalid values fail with R009."
                    );
                }
                Some(
                    "IntList" | "int_list" | "list_push" | "list_pop" | "list_get" | "list_set",
                ) => {
                    println!("int_list() creates an IntList owner. List indices start at 0.");
                    println!(
                        "list_push(list, value), list_pop(list), list_get(list, index), list_set(list, index, value)."
                    );
                }
                Some("test" | "assert") => {
                    println!(
                        "test name declares a no-argument test body. Run it with 'niron test'."
                    );
                    println!(
                        "assert(condition) fails the current process if the condition is false."
                    );
                    println!("Use 'niron test file.nrn --json' to save a baseline report.");
                    println!("Use '--against report.json' to compare explicit test observations.");
                }
                Some("FileStatus" | "file_read" | "file_write") => {
                    println!("file_read(path, bytes) appends file bytes to a Buffer.");
                    println!("file_write(path, bytes) writes bytes in insertion order.");
                    println!(
                        "Both return FileStatus: ok, not_found, permission_denied, invalid_path or io_error."
                    );
                }
                Some(
                    "Buffer" | "buffer" | "buffer_push" | "buffer_pop" | "buffer_empty" | "move"
                    | "borrow",
                ) => {
                    println!("var name = buffer() creates an owned byte buffer.");
                    println!(
                        "Use 'move name' to transfer ownership. A normal Buffer parameter consumes its argument."
                    );
                    println!(
                        "Use 'returns Buffer' to return ownership. Reassign a moved var before using it again."
                    );
                    println!("buffer_push(name, byte), buffer_pop(name), buffer_empty(name).");
                    println!(
                        "A parameter 'name borrow Buffer' or 'name borrow IntList' exclusively borrows for one call."
                    );
                    println!(
                        "Pass the collection name or 'borrow name'; it cannot be moved, stored or returned."
                    );
                }
                Some("for" | "break" | "continue") => {
                    println!("for index from start to end: Integer bounds, end excluded.");
                    println!("Bounds evaluate once. The index is immutable and local to the loop.");
                    println!("break exits and continue advances the innermost loop.");
                }
                None if topic.is_none() => print!("Niron {}\n{USAGE}", env!("CARGO_PKG_VERSION")),
                _ => return Err("unknown help topic".into()),
            }
            return Ok(0);
        }
        Some("--version" | "-V") if arguments.next().is_none() => {
            println!("Niron {}", env!("CARGO_PKG_VERSION"));
            return Ok(0);
        }
        _ => return Err("unknown command. Run 'niron help'.".into()),
    };
    execute(options(action, arguments.collect())?)
}

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1).peekable();
    let pause = arguments
        .peek()
        .is_some_and(|arg| arg == "launch" || is_source_path(arg));
    let code = match cli(arguments) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("niron: {error}");
            2
        }
    };
    if pause && io::stdin().is_terminal() && io::stdout().is_terminal() {
        eprintln!("\nNiron exited with code {code}. Press Enter to close.");
        let _ = io::stdin().read_line(&mut String::new());
    }
    ExitCode::from(code)
}
