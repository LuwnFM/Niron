use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

fn compiler() -> Command {
    Command::new(env!("CARGO_BIN_EXE_niron"))
}

fn check(source: &str) -> (Output, Value) {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("sample.niron");
    std::fs::write(&file, source).unwrap();
    let output = compiler()
        .arg("check")
        .arg("--json")
        .arg(file)
        .output()
        .unwrap();
    let json = serde_json::from_slice(&output.stdout).unwrap();
    (output, json)
}

#[test]
fn checks_crlf_comments_aliases_and_forward_calls() {
    let source = concat!(
        "\u{feff}function main\r\n",
        "  \t# Comments and blanks do not change the block.\r\n",
        "\r\n",
        "    var n = add(1, -2)\r\n",
        "    variable flag = n < 0\r\n",
        "    if flag\r\n",
        "        prnt(n) # alias of print\r\n",
        "    else\r\n",
        "        print(false)\r\n",
        "fn add(a Integer, b Integer) returns Integer\r\n",
        "    return a + b\r\n",
    );
    let (output, json) = check(source);
    assert!(output.status.success(), "{json}");
    assert_eq!(json["diagnostics"], serde_json::json!([]));
}

#[test]
fn reports_position_related_definition_and_source_spelling() {
    let (output, json) = check("fn main\n    let n = 1\n    n = 2\n");
    assert_eq!(output.status.code(), Some(1));
    let error = &json["diagnostics"][0];
    assert_eq!(error["code"], "E105");
    assert_eq!(
        error["span"],
        serde_json::json!({"line":3,"column":5,"end_column":6})
    );
    assert_eq!(error["related"]["line"], 2);

    let (_, json) = check("fn main\n    prnt()\n");
    let message = json["diagnostics"][0]["message"].as_str().unwrap();
    assert!(message.contains("'prnt'") && message.contains("'print'"));
}

#[test]
fn rejects_invalid_indentation_scope_types_and_missing_returns() {
    let cases = [
        ("fn main\n  print(1)\n", "E001"),
        (
            "fn main\n    if true\n        let secret = 3\n    print(secret)\n",
            "E102",
        ),
        ("fn main\n    if 3\n        print(3)\n", "E103"),
        ("fn main\n    var value = 1\n    value = false\n", "E103"),
        ("fn main\n    let var value = 1\n", "E003"),
        ("fn main\n    print(9223372036854775808)\n", "E005"),
        (
            "function get(x Boolean) returns Integer\n    if x\n        return 3\nfn main\n    print(get(true))\n",
            "E109",
        ),
        ("function hello\n    print(1)\n", "E101"),
        ("extern function main\n", "E101"),
        (
            "extern function external(flag Boolean) returns Integer\nfn main\n    print(1)\n",
            "E110",
        ),
        (
            "extern function niron_add returns Integer\nfn main\n    print(1)\n",
            "E110",
        ),
    ];
    for (source, code) in cases {
        let (output, json) = check(source);
        assert_eq!(output.status.code(), Some(1), "{source}");
        assert_eq!(json["diagnostics"][0]["code"], code, "{source}");
    }
}

fn run(path: &Path) -> Output {
    compiler().arg("run").arg(path).output().unwrap()
}

#[test]
fn formats_source_without_changing_spelling_or_behavior() {
    let directory = tempfile::tempdir().unwrap();
    let source_path = directory.path().join("source.nrn");
    let formatted_path = directory.path().join("formatted.nrn");
    let source = concat!(
        "\u{feff}function  add ( left Integer , right Integer ) returns Integer  \r\n",
        "    return ( left+right )\r\n",
        "\r\n",
        "fn   main\r\n",
        " \t# Unicode 🌍\r\n",
        "    variable n=add ( 1,- 2 )\r\n",
        "    if(n<0)\r\n",
        "        prnt( \"# один \\\"!\" )# comment\r\n",
        "        print(n- - 3)",
    );
    let expected = concat!(
        "\u{feff}function add(left Integer, right Integer) returns Integer\r\n",
        "    return (left + right)\r\n",
        "\r\n",
        "fn main\r\n",
        " \t# Unicode 🌍\r\n",
        "    variable n = add(1, -2)\r\n",
        "    if (n < 0)\r\n",
        "        prnt(\"# один \\\"!\")  # comment\r\n",
        "        print(n - -3)",
    );
    std::fs::write(&source_path, source).unwrap();

    let output = compiler().arg("format").arg(&source_path).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, expected.as_bytes());
    std::fs::write(&formatted_path, &output.stdout).unwrap();
    assert_eq!(std::fs::read(&source_path).unwrap(), source.as_bytes());

    for (path, status) in [(&source_path, 1), (&formatted_path, 0)] {
        let checked = compiler()
            .args(["format", "--check"])
            .arg(path)
            .output()
            .unwrap();
        assert_eq!(checked.status.code(), Some(status), "{checked:?}");
        assert!(checked.stdout.is_empty());

        let executed = run(path);
        assert!(executed.status.success(), "{executed:?}");
        assert_eq!(executed.stdout, "# один \"!\n2\n".as_bytes());
    }
}

#[test]
fn formatter_reports_the_original_syntax_error() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("invalid.niron");
    let source = "fn main\n  prnt(1)\n";
    std::fs::write(&file, source).unwrap();
    let output = compiler().arg("format").arg(&file).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains(":2:1: error [E001]"));
    assert_eq!(std::fs::read(&file).unwrap(), source.as_bytes());
}

#[test]
fn runs_both_samples_as_native_executables() {
    let cases = [
        ("hello.niron", "Hello from Niron!\n42\n"),
        ("control.nrn", "0\nодин\n2\n"),
    ];
    for (filename, expected) in cases {
        let output = run(&Path::new("examples").join(filename));
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, expected.as_bytes());
    }
}

#[test]
fn runs_branch_returns_nested_calls_and_win64_stack_arguments() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("computed.niron");
    std::fs::write(
        &file,
        r#"
function add(a Integer, b Integer, c Integer, d Integer, e Integer) returns Integer
    return a + b * c + d - e

function pick(flag Boolean) returns Text
    if flag
        return "Привет, мир 🌍"
    else
        return "wrong"

function value(n Integer) returns Integer
    while n > 0
        return 7
    return -9223372036854775808

function trace(n Integer) returns Integer
    print(n)
    return n

function main
    let text = pick(add(trace(1), trace(2), 3, 4, 5) == 6)
    print(text)
    print(text == "Привет, мир 🌍")
    print(text != "wrong")
    print(value(1))
    print(value(0))
    print("A\0B")
"#,
    )
    .unwrap();
    let output = run(&file);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        output.stdout,
        "1\n2\nПривет, мир 🌍\ntrue\ntrue\n7\n-9223372036854775808\nA\0B\n".as_bytes()
    );
}

#[test]
fn arithmetic_failures_have_stable_exit_codes() {
    for (expression, code) in [
        ("9223372036854775807 + 1", "R001"),
        ("-9223372036854775808 / -1", "R001"),
        ("-(-9223372036854775808)", "R001"),
        ("10 / 0", "R002"),
        ("10 % 0", "R002"),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("fault.niron");
        std::fs::write(&file, format!("fn main\n    print({expression})\n")).unwrap();
        let output = run(&file);
        assert_eq!(output.status.code(), Some(1), "{expression}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(code),
            "{expression}"
        );
        assert!(output.stdout.is_empty(), "{expression}");
    }
}

#[test]
fn checks_external_functions_without_running_a_linker() {
    let (output, json) = check(include_str!("../examples/interop/native.nrn"));
    assert!(output.status.success(), "{json}");
    assert_eq!(json["diagnostics"], serde_json::json!([]));

    let (output, json) = check(
        "extern function foreign(value Integer) returns Integer\nfn main\n    print(foreign(false))\n",
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(json["diagnostics"][0]["code"], "E103");
}

#[test]
fn launches_source_paths_and_preserves_errors_without_interactive_input() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("hello мир.NIRON");
    std::fs::write(&source, "fn main\n    print(42)\n").unwrap();
    let output = compiler().arg(&source).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"42\n");

    let output = compiler()
        .args(["launch", "--"])
        .arg(&source)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"42\n");

    let invalid = directory.path().join("bad.nrn");
    std::fs::write(&invalid, "fn main\n  print(1)\n").unwrap();
    let output = compiler().arg(&invalid).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("E001"));

    let output = compiler().arg(&source).arg(&invalid).output().unwrap();
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn typed_locals_and_parameters_survive_nested_scopes() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("typed.niron");
    std::fs::write(
        &source,
        concat!(
            "fn choose(flag Boolean, text Text, number Integer) returns Text\n",
            "    var result = text\n",
            "    if flag\n",
            "        let number = false\n",
            "        print(number)\n",
            "        result = \"changed\"\n",
            "    print(number)\n",
            "    return result\n",
            "fn main\n",
            "    print(choose(true, \"original\", 42))\n",
        ),
    )
    .unwrap();
    let output = run(&source);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout)
            .unwrap()
            .replace("\r\n", "\n"),
        "false\n42\nchanged\n"
    );
}

#[test]
fn help_and_version_share_cargo_version() {
    let version = compiler().arg("--version").output().unwrap();
    let help = compiler().arg("help").output().unwrap();
    assert!(version.status.success() && help.status.success());
    let expected = format!("Niron {}", env!("CARGO_PKG_VERSION"));
    assert!(
        String::from_utf8(version.stdout)
            .unwrap()
            .contains(&expected)
    );
    assert!(
        String::from_utf8(help.stdout)
            .unwrap()
            .starts_with(&expected)
    );
}

#[test]
fn explicit_sources_share_functions_without_changing_source_syntax() {
    let directory = tempfile::tempdir().unwrap();
    let main = directory.path().join("main.niron");
    let helper = directory.path().join("helper file.nrn");
    std::fs::write(&main, "fn main\n    print(add(20, 22))\n").unwrap();
    std::fs::write(
        &helper,
        "function add(a Integer, b Integer) returns Integer\n    return a + b\n",
    )
    .unwrap();

    let output = compiler()
        .arg("run")
        .arg(&main)
        .arg("--source")
        .arg(&helper)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
        "42\n"
    );

    let output = compiler()
        .arg("check")
        .arg(&main)
        .arg("--json")
        .arg("--source")
        .arg(&helper)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn diagnostics_identify_both_files_and_keep_original_coordinates() {
    let directory = tempfile::tempdir().unwrap();
    let main = directory.path().join("main.niron");
    let helper = directory.path().join("helper.nrn");
    std::fs::write(&main, "fn main\n    print(1)\n").unwrap();
    std::fs::write(&helper, "fn main\n    print(2)\n").unwrap();
    let output = compiler()
        .arg("check")
        .arg(&main)
        .arg("--source")
        .arg(&helper)
        .arg("--json")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["file"].as_str(), helper.to_str());
    assert_eq!(json["diagnostics"][0]["code"], "E100");
    assert_eq!(
        json["diagnostics"][0]["related_file"].as_str(),
        main.to_str()
    );
    assert_eq!(
        json["diagnostics"][0]["span"],
        serde_json::json!({"line":1,"column":4,"end_column":8})
    );
    assert_eq!(json["diagnostics"][0]["related"]["line"], 1);

    std::fs::write(&helper, "fn helper\n  print(2)\n").unwrap();
    let output = compiler()
        .arg("check")
        .arg(&main)
        .arg("--source")
        .arg(&helper)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(&format!("{}:2:1: error [E001]", helper.display())));
}

#[test]
fn repeated_sources_and_output_overwriting_sources_are_rejected() {
    let directory = tempfile::tempdir().unwrap();
    let main = directory.path().join("main.niron");
    let helper = directory.path().join("helper.nrn");
    std::fs::write(&main, "fn main\n    helper()\n").unwrap();
    let original = "fn helper\n    print(42)\n";
    std::fs::write(&helper, original).unwrap();

    let output = compiler()
        .arg("check")
        .arg(&main)
        .arg("--source")
        .arg(&main)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));

    let output = compiler()
        .arg("build")
        .arg(&main)
        .arg("--source")
        .arg(&helper)
        .arg("-o")
        .arg(&helper)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(std::fs::read_to_string(&helper).unwrap(), original);
}

#[test]
fn native_two_stack_tape_and_buffer_scope_cleanup() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (name, expected) in [
        ("turing.niron", "1\n0\n0\n0\n"),
        ("buffers.nrn", "1025\n42\n"),
    ] {
        let path = root.join("examples").join(name);
        let output = run(&path);
        assert!(output.status.success(), "{name}: {output:?}");
        assert_eq!(output.stdout, expected.as_bytes(), "{name}");
        let output = compiler()
            .args(["format", "--check"])
            .arg(path)
            .output()
            .unwrap();
        assert!(output.status.success(), "{name}: {output:?}");
    }
}

#[test]
fn buffers_reject_aliases_and_invalid_operations() {
    for (source, code) in [
        ("fn main\n    let b = buffer()\n", "E111"),
        ("fn main\n    var b = buffer(1)\n", "E104"),
        ("fn main\n    var b = buffer()\n    var c = b\n", "E111"),
        ("fn main\n    var b = buffer()\n    print(b)\n", "E111"),
        ("fn main\n    buffer_pop(1)\n", "E111"),
        (
            "fn main\n    var b = buffer()\n    buffer_push(b, true)\n",
            "E103",
        ),
    ] {
        let (output, json) = check(source);
        assert_eq!(output.status.code(), Some(1), "{source}");
        assert_eq!(json["diagnostics"][0]["code"], code, "{source}");
    }
}

#[test]
fn buffer_runtime_errors_have_stable_exit_codes() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("buffer_error.niron");
    for (operation, code) in [
        ("buffer_pop(b)", "R005"),
        ("buffer_push(b, -1)", "R006"),
        ("buffer_push(b, 256)", "R006"),
    ] {
        std::fs::write(
            &path,
            format!("fn main\n    var b = buffer()\n    {operation}\n"),
        )
        .unwrap();
        let output = run(&path);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stderr).contains(code));
    }
}

#[test]
fn imports_resolve_transitive_shared_files_and_separate_namespaces() {
    let root = tempfile::tempdir().unwrap();
    let entry = root.path().join("main.niron");
    let folder = root.path().join("мои модули");
    std::fs::create_dir(&folder).unwrap();
    let helpers = folder.join("helpers.nrn");
    std::fs::write(
        &helpers,
        "import \"../base.nrn\" as base\npublic fn answer returns Integer\n    return base.answer() + 2\n",
    ).unwrap();
    std::fs::write(
        root.path().join("base.nrn"),
        "public fn answer returns Integer\n    return private_value()\nfn private_value returns Integer\n    return 20\n",
    ).unwrap();
    std::fs::write(
        &entry,
        concat!(
            "import \"мои модули/helpers.nrn\" as helpers\n",
            "import \"./base.nrn\" as base\n",
            "fn main\n",
            "    print(helpers.answer() + base.answer())\n",
        ),
    )
    .unwrap();
    let run = compiler().arg("run").arg(&entry).output().unwrap();
    assert!(run.status.success(), "{run:?}");
    assert_eq!(run.stdout, b"42\n");

    let build = compiler()
        .arg("build")
        .arg(&entry)
        .arg("-o")
        .arg(&helpers)
        .output()
        .unwrap();
    assert_eq!(build.status.code(), Some(2), "{build:?}");
    assert!(
        std::fs::read_to_string(helpers)
            .unwrap()
            .starts_with("import ")
    );
}

#[test]
fn module_diagnostics_keep_primary_and_related_locations() {
    let root = tempfile::tempdir().unwrap();
    let entry = root.path().join("main.niron");
    let module = root.path().join("helper.nrn");
    std::fs::write(
        &module,
        "fn hidden returns Integer\n    return 41\npublic fn exposed(x Integer) returns Integer\n    return x\n",
    ).unwrap();
    let check = |source: &str| {
        std::fs::write(&entry, source).unwrap();
        let output = compiler()
            .args(["check", "--json"])
            .arg(&entry)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let value: Value = serde_json::from_slice(&output.stdout).unwrap();
        (value["file"].clone(), value["diagnostics"][0].clone())
    };
    let prefix = "import \"helper.nrn\" as helper\nfn main\n    ";
    let (_, private) = check(&format!("{prefix}print(helper.hidden())\n"));
    assert_eq!(private["code"], "E115");
    assert_eq!(private["span"]["line"], 3);
    assert_eq!(private["related"]["line"], 1);
    assert!(
        private["related_file"]
            .as_str()
            .unwrap()
            .ends_with("helper.nrn")
    );
    let (_, arity) = check(&format!("{prefix}helper.exposed()\n"));
    assert_eq!(arity["code"], "E104");
    assert_eq!(arity["related"]["line"], 3);
    assert_eq!(check(&format!("{prefix}exposed(42)\n")).1["code"], "E102");

    let (_, duplicate) =
        check("import \"helper.nrn\" as a\nimport \"helper.nrn\" as a\nfn main\n    print(42)\n");
    assert_eq!(duplicate["code"], "E113");
    assert_eq!(duplicate["related"]["line"], 1);
    assert_eq!(
        check("import \"missing.nrn\" as a\nfn main\n    print(42)\n").1["code"],
        "E112"
    );

    std::fs::write(&module, "import \"./main.niron\" as entry\n").unwrap();
    let (cycle_file, cycle) = check(&format!("{prefix}print(42)\n"));
    assert_eq!(cycle["code"], "E114");
    assert!(cycle_file.as_str().unwrap().ends_with("helper.nrn"));
    assert!(
        cycle["related_file"]
            .as_str()
            .unwrap()
            .ends_with("main.niron")
    );
    assert_eq!(cycle["related"]["line"], 1);
}

#[test]
fn formatting_normalizes_imports_without_loading_files() {
    let root = tempfile::tempdir().unwrap();
    let entry = root.path().join("main.niron");
    std::fs::write(
        &entry,
        "import   \"missing.nrn\" as  helpers # keep\nfn main\n    helpers . show( )\n",
    )
    .unwrap();
    let result = compiler().arg("format").arg(&entry).output().unwrap();
    assert!(result.status.success(), "{result:?}");
    assert_eq!(
        result.stdout,
        b"import \"missing.nrn\" as helpers  # keep\nfn main\n    helpers.show()\n"
    );
}

#[test]
fn short_type_names_preserve_spelling_and_use_canonical_diagnostics() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("short.niron");
    let text = concat!(
        "extern fn foreign(value Int) returns Int\n",
        "fn choose(Int Bool, Bool Integer) returns Boolean\n",
        "    return Int == (Bool == 42)\n",
        "fn main\n",
        "    var Int = 42\n",
        "    prnt(choose(true, Int))\n",
    );
    std::fs::write(&source, text).unwrap();
    let formatted = compiler().arg("format").arg(&source).output().unwrap();
    assert!(formatted.status.success(), "{formatted:?}");
    assert_eq!(formatted.stdout, text.as_bytes());
    let (valid, _) = check(text);
    assert!(valid.status.success());

    let (_, error) = check("fn bad returns Int\n    return false\nfn main\n    print(0)\n");
    assert_eq!(
        error["diagnostics"][0]["message"],
        "expected Integer, found Boolean"
    );
    for (short, long) in [("Int", "Integer"), ("Bool", "Boolean"), ("pub", "public")] {
        let help = compiler().args(["help", short]).output().unwrap();
        let full_help = compiler().args(["help", long]).output().unwrap();
        assert!(help.status.success(), "{help:?}");
        assert_eq!(help.stdout, full_help.stdout);
    }
}

#[test]
fn boolean_layout_works_across_native_calls_and_runtime_boundaries() {
    let directory = tempfile::tempdir().unwrap();
    let entry = directory.path().join("main.niron");
    let module = directory.path().join("flags.nrn");
    std::fs::write(
        &module,
        concat!(
            "pub fn result(a Bool, b Int, c Boolean, d Int, e Bool, f Integer, g Bool) returns Bool\n",
            "    if a == c\n",
            "        return g == (b + d + f == 42)\n",
            "    return e\n",
        ),
    )
    .unwrap();
    std::fs::write(
        &entry,
        concat!(
            "import \"flags.nrn\" as flags\n",
            "fn main\n",
            "    var tape = buffer()\n",
            "    var flag = buffer_empty(tape)\n",
            "    buffer_push(tape, 1)\n",
            "    while flag\n",
            "        print(flags.result(\"ёж\" == \"ёж\", 2, flag, 10, false, 30, true))\n",
            "        flag = buffer_empty(tape)\n",
            "    print(flag != (\"same\" != \"same\"))\n",
        ),
    )
    .unwrap();
    let run = compiler().arg("run").arg(&entry).output().unwrap();
    assert!(run.status.success(), "{run:?}");
    assert_eq!(run.stdout, b"true\nfalse\n");
}

#[test]
fn buffer_ownership_crosses_calls_and_scopes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let example = root.join("examples/ownership.nrn");
    let output = run(&example);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"42\n21\n42\n");
    let format = compiler()
        .args(["format", "--check"])
        .arg(&example)
        .output()
        .unwrap();
    assert!(format.status.success(), "{format:?}");

    let directory = tempfile::tempdir().unwrap();
    let entry = directory.path().join("main.niron");
    std::fs::write(
        directory.path().join("resources.nrn"),
        concat!(
            "pub fn make returns Buffer\n",
            "    return buffer()\n",
            "pub fn consume(bytes Buffer)\n",
            "    buffer_push(bytes, 42)\n",
            "    print(buffer_pop(bytes))\n",
        ),
    )
    .unwrap();
    std::fs::write(
        &entry,
        concat!(
            "import \"resources.nrn\" as resources\n",
            "fn main\n",
            "    var bytes = resources.make()\n",
            "    resources.consume(move bytes)\n",
            "    bytes = resources.make()\n",
            "    resources.consume(move bytes)\n",
        ),
    )
    .unwrap();
    let output = run(&entry);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"42\n42\n");
}

#[test]
fn rejects_buffer_moves_on_unavailable_paths() {
    let prefix = concat!(
        "fn consume(bytes Buffer) returns Int\n",
        "    return 7\n",
        "fn pair(left Buffer, right Buffer)\n",
        "    print(0)\n",
        "fn main\n",
        "    var bytes = buffer()\n",
    );
    for (body, first_move, error_line) in [
        (
            "    consume(move bytes)\n    print(buffer_empty(bytes))\n",
            7,
            8,
        ),
        (
            "    if true\n        consume(move bytes)\n    print(buffer_empty(bytes))\n",
            8,
            9,
        ),
        ("    buffer_push(bytes, consume(move bytes))\n", 7, 7),
        ("    pair(move bytes, move bytes)\n", 7, 7),
        (
            "    while consume(move bytes) == 7\n        bytes = buffer()\n    print(buffer_empty(bytes))\n",
            7,
            9,
        ),
    ] {
        let (output, json) = check(&format!("{prefix}{body}"));
        let error = &json["diagnostics"][0];
        assert_eq!(output.status.code(), Some(1), "{body} {json}");
        assert_eq!(error["code"], "E116", "{json}");
        assert_eq!(error["span"]["line"], error_line, "{json}");
        assert_eq!(error["related"]["line"], first_move, "{json}");
    }
    let (output, json) = check(&format!(
        "{prefix}    while true\n        consume(move bytes)\n"
    ));
    assert_eq!(output.status.code(), Some(1), "{json}");
    assert_eq!(json["diagnostics"][0]["code"], "E116");
    assert_eq!(json["diagnostics"][0]["span"]["line"], 8);
}

#[test]
fn buffer_flow_excludes_returned_branches_and_keeps_old_identifiers() {
    let (output, json) = check(concat!(
        "fn move(Buffer Int) returns Int\n",
        "    return Buffer\n",
        "fn main\n",
        "    var bytes = buffer()\n",
        "    if move(1) == 1\n",
        "        var other = move bytes\n",
        "        return\n",
        "    print(buffer_empty(bytes))\n",
    ));
    assert!(output.status.success(), "{json}");

    for (source, code) in [
        (
            "extern fn take(bytes Buffer)\nfn main\n    print(0)\n",
            "E110",
        ),
        (
            "fn make returns Buffer\n    return buffer()\nfn main\n    make()\n",
            "E111",
        ),
        ("fn main\n    let n = 1\n    var b = move n\n", "E111"),
        (
            "fn main\n    var b = buffer()\n    print(buffer() == move b)\n",
            "E111",
        ),
    ] {
        let (output, json) = check(source);
        assert_eq!(output.status.code(), Some(1), "{json}");
        assert_eq!(json["diagnostics"][0]["code"], code, "{json}");
    }
}

#[test]
fn files_copy_bytes_in_order_and_report_unicode_path_errors() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let source = root.join("files.nrn");
    let input = root.join("вход с пробелами.bin");
    let output_path = root.join("выход с пробелами.bin");
    let bytes: Vec<u8> = (0..=255).cycle().take(4129).collect();
    std::fs::write(&input, &bytes).unwrap();
    std::fs::write(root.join("empty.bin"), []).unwrap();
    std::fs::write(&output_path, vec![99; 8192]).unwrap();
    std::fs::create_dir(root.join("dir")).unwrap();
    std::fs::write(
        &source,
        concat!(
            "fn load(path Text, bytes Buffer) returns FileStatus\n",
            "    let status = file_read(path, bytes)\n",
            "    if status != FileStatus.ok\n",
            "        return status\n",
            "    print(buffer_pop(bytes))\n",
            "    return status\n",
            "fn main\n",
            "    var bytes = buffer()\n",
            "    buffer_push(bytes, 42)\n",
            "    print(file_read(\"missing.bin\", bytes))\n",
            "    print(file_read(\"dir\", bytes) != FileStatus.ok)\n",
            "    print(file_read(\"empty.bin\", bytes))\n",
            "    print(file_read(\"\\0bad\", bytes))\n",
            "    print(file_read(\"\", bytes))\n",
            "    print(file_read(\"вход с пробелами.bin\", bytes))\n",
            "    print(file_write(\"missing/out.bin\", bytes))\n",
            "    print(file_write(\"выход с пробелами.bin\", bytes))\n",
            "    print(buffer_pop(bytes))\n",
            "    print(load(\"missing.bin\", move bytes))\n",
            "    print(FileStatus.permission_denied)\n",
            "    print(FileStatus.io_error)\n",
        ),
    )
    .unwrap();
    let result = compiler()
        .arg("run")
        .arg(&source)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    assert_eq!(
        result.stdout,
        b"not_found\ntrue\nok\ninvalid_path\ninvalid_path\nok\nnot_found\nok\n32\nnot_found\npermission_denied\nio_error\n"
    );
    let mut expected = vec![42];
    expected.extend_from_slice(&bytes);
    assert_eq!(std::fs::read(output_path).unwrap(), expected);
    assert_eq!(std::fs::read(input).unwrap(), bytes);
}

#[cfg(target_os = "linux")]
#[test]
fn write_failure_restores_buffer_and_reports_close_errors() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("full.nrn");
    std::fs::write(
        &source,
        concat!(
            "fn main\n",
            "    var bytes = buffer()\n",
            "    buffer_push(bytes, 42)\n",
            "    print(file_write(\"/dev/full\", bytes))\n",
            "    print(buffer_pop(bytes))\n",
        ),
    )
    .unwrap();
    let result = run(&source);
    assert!(result.status.success(), "{result:?}");
    assert_eq!(result.stdout, b"io_error\n42\n");
}

#[test]
fn file_status_is_typed_and_checks_buffer_ownership() {
    for (body, code) in [
        ("    file_read(\"in.bin\", bytes)\n", "E117"),
        ("    print(file_write(0, bytes))\n", "E103"),
        ("    print(file_read(\"in.bin\", buffer()))\n", "E111"),
        ("    print(file_read(\"in.bin\", bytes) == 0)\n", "E103"),
        ("    print(FileStatus.unknown)\n", "E102"),
        (
            "    drop(move bytes)\n    print(file_write(\"out.bin\", bytes))\n",
            "E116",
        ),
        (
            "    print(file_read(path_from(move bytes), bytes))\n",
            "E116",
        ),
    ] {
        let (output, json) = check(&format!(
            "fn drop(bytes Buffer)\n    return\nfn path_from(bytes Buffer) returns Text\n    return \"in.bin\"\nfn main\n    var bytes = buffer()\n{body}"
        ));
        assert_eq!(output.status.code(), Some(1), "{body}: {json}");
        assert_eq!(json["diagnostics"][0]["code"], code, "{body}: {json}");
    }
}

#[test]
fn dynamic_text_lists_and_floats_build_and_run() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let core = root.join("examples/core.nrn");
    let output = run(&core);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        output.stdout,
        "Привет, мир🌿!!!\n15\n27\n42\n0.75\n".as_bytes()
    );
    for example in [core, root.join("examples/core-tests.nrn")] {
        let checked = compiler()
            .args(["format", "--check"])
            .arg(example)
            .output()
            .unwrap();
        assert!(checked.status.success(), "{checked:?}");
    }
}

#[test]
fn shared_dynamic_text_survives_aliases_returns_and_temporary_uses() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("source.nrn");
    std::fs::write(
        &file,
        concat!(
            "fn copy(text Text) returns Text\n",
            "    return text\n",
            "fn unused returns Text\n",
            "    return \"foo\" + \"bar\"\n",
            "fn main\n",
            "    var text = \"те\" + \"кст\"\n",
            "    let alias = text\n",
            "    text = text\n",
            "    text = copy(text) + \"!\"\n",
            "    unused()\n",
            "    print(copy(alias) == \"текст\")\n",
            "    print(text != alias)\n",
            "    print(len(text))\n",
            "    var bytes = buffer()\n",
            "    buffer_push(bytes, 0)\n",
            "    print(len(bytes))\n",
            "    print(file_read(\"missing\" + \".bin\", bytes))\n",
            "    print((0.0 / 0.0) != (0.0 / 0.0))\n",
            "    print((-0.0) == 0.0)\n",
        ),
    )
    .unwrap();
    let output = compiler()
        .arg("run")
        .arg(&file)
        .current_dir(root.path())
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"true\ntrue\n6\n1\nnot_found\ntrue\ntrue\n");
}

#[test]
fn lists_and_floats_are_checked() {
    for (body, code) in [
        (
            "    var items = int_list()\n    var alias = items\n",
            "E111",
        ),
        (
            "    var items = int_list()\n    var other = move items\n    print(len(items))\n",
            "E116",
        ),
        (
            "    var items = int_list()\n    list_set(items, 0, 0.5)\n",
            "E103",
        ),
        ("    print(1 + 0.5)\n", "E103"),
        ("    print(1.0 % 0.5)\n", "E103"),
        ("    assert(1)\n", "E103"),
    ] {
        let (result, json) = check(&format!("fn main\n{body}"));
        assert_eq!(result.status.code(), Some(1), "{json}");
        assert_eq!(json["diagnostics"][0]["code"], code, "{json}");
    }
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("index.nrn");
    for operation in [
        "list_get(items, -1)",
        "list_set(items, 1, 42)",
        "list_pop(items)",
    ] {
        std::fs::write(
            &file,
            format!("fn main\n    var items = int_list()\n    {operation}\n"),
        )
        .unwrap();
        let output = run(&file);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stderr).contains("R008"));
    }
}

#[test]
fn test_runner_reports_failures_continues_and_isolates_working_directories() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("suite.nrn");
    std::fs::write(
        &file,
        concat!(
            "test creates_file\n",
            "    var bytes = buffer()\n",
            "    assert(file_write(\"fixture.bin\", bytes) == FileStatus.ok)\n",
            "test fails\n",
            "    assert(false)\n",
            "test starts_clean\n",
            "    var bytes = buffer()\n",
            "    assert(file_read(\"fixture.bin\", bytes) == FileStatus.not_found)\n",
            "    print(42)\n",
        ),
    )
    .unwrap();
    let output = compiler()
        .args(["test", "--json"])
        .arg(&file)
        .current_dir(root.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["ok"], false);
    let tests = json["tests"].as_array().unwrap();
    assert_eq!(
        tests
            .iter()
            .map(|test| test["ok"].as_bool().unwrap())
            .collect::<Vec<_>>(),
        vec![true, false, true]
    );
    assert_eq!(tests[1]["name"], "fails");
    assert!(tests[1]["stderr"].as_str().unwrap().contains("R007"));
    assert_eq!(tests[2]["stdout"], "42\n");
    assert!(!root.path().join("fixture.bin").exists());

    let filtered = compiler()
        .args(["test", "--filter", "clean"])
        .arg(&file)
        .output()
        .unwrap();
    assert!(filtered.status.success(), "{filtered:?}");
    assert_eq!(filtered.stdout, b"PASS starts_clean\n1 passed, 0 failed\n");

    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/core-tests.nrn");
    let example = compiler().arg("test").arg(example).output().unwrap();
    assert!(example.status.success(), "{example:?}");
    assert!(String::from_utf8_lossy(&example.stdout).ends_with("8 passed, 0 failed\n"));
}

#[test]
fn rejects_invalid_numeric_conversions() {
    for (expression, code) in [
        ("to_float64(1.0)", "E103"),
        ("to_integer(1)", "E103"),
        ("to_int(true)", "E103"),
        ("to_float64()", "E104"),
        ("to_int(1.0, 2.0)", "E104"),
    ] {
        let (output, json) = check(&format!("fn main\n    print({expression})\n"));
        assert_eq!(output.status.code(), Some(1), "{json}");
        assert_eq!(json["diagnostics"][0]["code"], code);
    }

    let (output, json) = check("fn to_int\n    print(0)\nfn main\n    print(1)\n");
    assert_eq!(output.status.code(), Some(1), "{json}");
    assert_eq!(json["diagnostics"][0]["code"], "E100");

    for expression in [
        "9223372036854775808.0",
        "-9223372036854777856.0",
        "0.0 / 0.0",
        "1.0 / 0.0",
        "-1.0 / 0.0",
    ] {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("conversion.nrn");
        std::fs::write(&file, format!("fn main\n    print(to_int({expression}))\n")).unwrap();
        let output = run(&file);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stderr).contains("R009"));
    }
}

#[test]
fn rejects_borrow_escape_and_overlapping_arguments() {
    for (source, code) in [
        (
            "fn bad(n borrow Int)\n    print(n)\nfn main\n    print(0)\n",
            "E119",
        ),
        (
            "extern fn bad(bytes borrow Buffer)\nfn main\n    print(0)\n",
            "E110",
        ),
        (
            "fn bad(bytes borrow Buffer) returns Buffer\n    return move bytes\nfn main\n    print(0)\n",
            "E119",
        ),
        (
            "fn main\n    var bytes = buffer()\n    var other = borrow bytes\n",
            "E119",
        ),
        (
            "fn bad(a borrow Buffer, b borrow Buffer)\n    print(len(a))\nfn main\n    var bytes = buffer()\n    bad(borrow bytes, borrow bytes)\n",
            "E119",
        ),
        (
            "fn bad(a borrow Buffer, b Buffer)\n    print(len(a))\nfn main\n    var bytes = buffer()\n    bad(borrow bytes, move bytes)\n",
            "E119",
        ),
        (
            "fn bad(a borrow Buffer, n Int)\n    print(n)\nfn main\n    var bytes = buffer()\n    bad(borrow bytes, len(bytes))\n",
            "E119",
        ),
        (
            "fn bad(a borrow Buffer)\n    print(len(a))\nfn main\n    var bytes = buffer()\n    var other = move bytes\n    bad(borrow bytes)\n",
            "E116",
        ),
        (
            "fn bad(a borrow Buffer)\n    print(len(a))\nfn main\n    var items = int_list()\n    bad(borrow items)\n",
            "E103",
        ),
        (
            "fn bad(a borrow Buffer)\n    print(len(a))\nfn main\n    var bytes = buffer()\n    bad(move bytes)\n",
            "E119",
        ),
    ] {
        let (output, json) = check(source);
        assert_eq!(output.status.code(), Some(1), "{source}: {json}");
        assert_eq!(json["diagnostics"][0]["code"], code, "{source}: {json}");
    }
}

#[test]
fn native_borrow_example_and_formatter() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/borrow.nrn");
    let output = run(&source);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"42\n");
    let output = compiler()
        .args(["format", "--check"])
        .arg(&source)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn float_c_abi_mixes_register_and_stack_arguments() {
    let directory = tempfile::tempdir().unwrap();
    let fixture = directory.path().join("fixture.c");
    let object = directory.path().join("fixture.o");
    std::fs::write(
        &fixture,
        "#include <stdint.h>\ndouble sample_mix(int64_t a, double b, int64_t c, double d, double e) { return (double)a + b * (double)c + d - e; }\n",
    )
    .unwrap();
    let mut cc = if cfg!(windows) {
        let mut zig = Command::new(std::env::var_os("NIRON_ZIG").unwrap_or_else(|| "zig".into()));
        zig.args(["cc", "-target", "x86_64-windows-gnu"]);
        zig
    } else {
        Command::new(std::env::var_os("CC").unwrap_or_else(|| "cc".into()))
    };
    let output = cc
        .args(["-std=c11", "-c"])
        .arg(fixture)
        .arg("-o")
        .arg(&object)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/interop/float.nrn");
    let executable = directory.path().join(if cfg!(windows) {
        "fixture.exe"
    } else {
        "fixture"
    });
    let output = compiler()
        .arg("build")
        .arg(&source)
        .arg("--library")
        .arg(&object)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let output = Command::new(executable).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"8.25\n");
    let output = compiler()
        .arg("run")
        .arg(&source)
        .arg("--library")
        .arg(&object)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"8.25\n");
}

#[test]
fn compares_named_test_observations_and_distinguishes_changed_scenarios() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("suite.nrn");
    let baseline = directory.path().join("baseline.json");
    std::fs::write(
        &source,
        concat!(
            "fn calculate returns Int\n    return 7\n\n",
            "test stable\n    print(calculate())\n\n",
            "test removed\n    assert(true)\n\n",
            "test expectation\n    assert(true)\n",
        ),
    )
    .unwrap();
    let output = compiler()
        .args(["test", "--json"])
        .arg(&source)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    std::fs::write(&baseline, &output.stdout).unwrap();
    let output = compiler()
        .args(["test", "--json", "--against"])
        .arg(&baseline)
        .arg(&source)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["comparison"]["ok"], true);
    std::fs::write(
        &source,
        concat!(
            "fn calculate returns Int\n    return 8\n\n",
            "test stable\n    print(calculate())\n\n",
            "test added\n    assert(true)\n\n",
            "test expectation\n    assert(1 == 1)\n",
        ),
    )
    .unwrap();
    let output = compiler()
        .args(["test", "--json", "--against"])
        .arg(&baseline)
        .arg(&source)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["ok"], false);
    let cases = json["comparison"]["cases"].as_array().unwrap();
    assert_eq!(
        cases
            .iter()
            .map(|case| case["status"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["added", "scenario_changed", "missing", "changed"]
    );
    assert_eq!(cases[3]["differences"], serde_json::json!(["stdout"]));
    assert_eq!(cases[3]["baseline"]["stdout"], "7\n");
    let output = compiler()
        .args(["test", "--filter", "stable", "--against"])
        .arg(&baseline)
        .arg(&source)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("filters differ"));

    std::fs::write(&baseline, b"{}").unwrap();
    let output = compiler()
        .args(["test", "--json", "--against"])
        .arg(&baseline)
        .arg(&source)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("invalid baseline test report"));
}

#[test]
fn full_and_short_spellings_share_native_behavior_and_help() {
    let directory = tempfile::tempdir().unwrap();
    let module = directory.path().join("helper.nrn");
    let source = directory.path().join("main.nrn");
    for (helper, main) in [
        (
            "public function scale(value Integer) returns Integer\n    return value * 2\n",
            concat!(
                "import \"helper.nrn\" as helper\n",
                "function main\n",
                "    variable value = helper.scale(to_integer(21.75))\n",
                "    let flag = value == 42\n",
                "    if flag\n",
                "        print(value)\n",
                "    print(length(\"abc\"))\n",
                "    print(flag)\n",
            ),
        ),
        (
            "pub fn scale(value Int) returns Int\n    return value * 2\n",
            concat!(
                "import \"helper.nrn\" as helper\n",
                "fn main\n",
                "    var value = helper.scale(to_int(21.75))\n",
                "    let flag = value == 42\n",
                "    if flag\n",
                "        prnt(value)\n",
                "    prnt(len(\"abc\"))\n",
                "    prnt(flag)\n",
            ),
        ),
    ] {
        std::fs::write(&module, helper).unwrap();
        std::fs::write(&source, main).unwrap();
        let output = run(&source);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(output.stdout, b"42\n3\ntrue\n");
    }

    for (full, short) in [
        ("function", "fn"),
        ("variable", "var"),
        ("public", "pub"),
        ("Integer", "Int"),
        ("Boolean", "Bool"),
        ("print", "prnt"),
        ("length", "len"),
        ("to_integer", "to_int"),
    ] {
        let full = compiler().args(["help", full]).output().unwrap();
        let short = compiler().args(["help", short]).output().unwrap();
        assert!(full.status.success() && short.status.success());
        assert_eq!(full.stdout, short.stdout);
    }
}

#[test]
fn rejects_invalid_range_and_loop_resource_transfers() {
    for (source, code) in [
        ("fn main\n    break\n", "E120"),
        ("fn main\n    continue\n", "E120"),
        (
            "fn main\n    for i from 0.0 to 1\n        print(i)\n",
            "E103",
        ),
        ("fn main\n    for i from 0 to 1\n        i = 2\n", "E105"),
        (
            "fn main\n    for i from 0 to 1\n        print(i)\n    print(i)\n",
            "E102",
        ),
        (
            "fn main\n    var bytes = buffer()\n    for i from 0 to 1\n        var moved = move bytes\n        break\n",
            "E116",
        ),
        (
            "fn main\n    var bytes = buffer()\n    while true\n        var moved = move bytes\n        continue\n",
            "E116",
        ),
        (
            "fn bad(a borrow Buffer, b borrow Buffer)\n    print(len(a))\nfn main\n    var bytes = buffer()\n    bad(bytes, bytes)\n",
            "E119",
        ),
        (
            "fn bad(a borrow Buffer, b Buffer)\n    print(len(a))\nfn main\n    var bytes = buffer()\n    bad(bytes, move bytes)\n",
            "E119",
        ),
        (
            "fn bad(a borrow Buffer, n Int)\n    print(n)\nfn main\n    var bytes = buffer()\n    bad(bytes, len(bytes))\n",
            "E119",
        ),
    ] {
        let (output, json) = check(source);
        assert_eq!(output.status.code(), Some(1), "{source}: {json}");
        assert_eq!(json["diagnostics"][0]["code"], code, "{source}: {json}");
    }
}

#[test]
fn format_styles_normalize_only_grammar_roles_and_preserve_behavior() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("style.nrn");
    let full = concat!(
        "public function compute(Int Integer, Bool Boolean) returns Integer\n",
        "    variable count = Int\n",
        "    if Bool\n",
        "        count = count + length(\"Int\")\n",
        "    return count\n",
        "function main\n",
        "    variable Int = compute(39, true)\n",
        "    print(to_integer(to_float64(Int)))  # keep fn and Int\n",
    );
    let short = concat!(
        "pub fn compute(Int Int, Bool Bool) returns Int\n",
        "    var count = Int\n",
        "    if Bool\n",
        "        count = count + len(\"Int\")\n",
        "    return count\n",
        "fn main\n",
        "    var Int = compute(39, true)\n",
        "    prnt(to_int(to_float64(Int)))  # keep fn and Int\n",
    );
    for (input, style, expected) in [(full, "short", short), (short, "full", full)] {
        std::fs::write(&source, input).unwrap();
        let output = compiler()
            .args(["format", "--style", style])
            .arg(&source)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert_eq!(output.stdout, expected.as_bytes());
        std::fs::write(&source, &output.stdout).unwrap();
        let output = compiler()
            .args(["format", "--check", "--style", style])
            .arg(&source)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let output = run(&source);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(output.stdout, b"42\n");
    }

    std::fs::write(
        &source,
        "import \"missing.nrn\" as len\nfn main\n    len.print()\n",
    )
    .unwrap();
    let output = compiler()
        .args(["format", "--style", "full"])
        .arg(&source)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        output.stdout,
        b"import \"missing.nrn\" as len\nfunction main\n    len.print()\n"
    );
}

#[test]
fn cranelift_optimization_modes_preserve_observable_behavior() {
    let directory = tempfile::tempdir().unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/loops.nrn");
    for mode in ["none", "speed", "size"] {
        let executable = directory.path().join(if cfg!(windows) {
            format!("{mode}.exe")
        } else {
            mode.to_owned()
        });
        let output = compiler()
            .args(["build", "--opt", mode])
            .arg(&source)
            .arg("-o")
            .arg(&executable)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let output = Command::new(executable).output().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert_eq!(output.stdout, b"8\n4\n");
    }
}

#[test]
fn abi_report_checks_interface_only_sources_and_normalizes_types() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("interface.nrn");
    std::fs::write(
        &source,
        concat!(
            "extern fn zeta(value Float64) returns Integer\n",
            "extern function alpha(value Int)\n",
        ),
    )
    .unwrap();
    for (target, convention) in [("windows-x64", "win64"), ("linux-x64", "system-v-amd64")] {
        let output = compiler()
            .args(["abi", "--target", target])
            .arg(&source)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(
            report,
            serde_json::json!({
                "ok": true,
                "schema_version": 1,
                "target": target,
                "calling_convention": convention,
                "records": [],
                "imports": [
                    {"symbol": "alpha", "parameters": [{"niron": "Integer", "c": "int64_t"}],
                     "result": {"niron": "no value", "c": "void"}},
                    {"symbol": "zeta", "parameters": [{"niron": "Float64", "c": "double"}],
                     "result": {"niron": "Integer", "c": "int64_t"}}
                ],
            })
        );
    }

    for declaration in [
        "extern fn invalid(value Text)\n",
        "extern fn niron_entry\n",
        "extern fn niron_print_integer(value Int)\n",
    ] {
        std::fs::write(&source, declaration).unwrap();
        let output = compiler().arg("abi").arg(&source).output().unwrap();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["diagnostics"][0]["code"], "E110");
    }
}

#[test]
fn scalar_record_layout_preview_checks_padding_aliases_and_modules() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("layout.nrn");
    let module = directory.path().join("other.nrn");
    std::fs::write(&module, "struct Flag\n    active Bool\n").unwrap();
    std::fs::write(
        &source,
        concat!(
            "import \"other.nrn\" as other\n",
            "struct Sample\n",
            "    active Bool\n",
            "    count Int\n",
            "    ratio Float64\n",
            "    done Boolean\n",
        ),
    )
    .unwrap();
    for target in ["windows-x64", "linux-x64"] {
        let output = compiler()
            .args(["abi", "--target", target])
            .arg(&source)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["records"][0]["name"], "Flag");
        assert_eq!(report["records"][0]["size"], 1);
        assert_eq!(
            report["records"][1],
            serde_json::json!({
                "id": 1, "module": 0, "name": "Sample", "size": 32, "alignment": 8,
                "fields": [
                    {"name":"active", "ty":"Boolean", "offset":0, "size":1, "alignment":1},
                    {"name":"count", "ty":"Integer", "offset":8, "size":8, "alignment":8},
                    {"name":"ratio", "ty":"Float64", "offset":16, "size":8, "alignment":8},
                    {"name":"done", "ty":"Boolean", "offset":24, "size":1, "alignment":1}
                ]
            })
        );
    }
    let output = compiler()
        .args(["format", "--style", "full"])
        .arg(&source)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("    count Integer\n"));
}

#[test]
fn rejects_invalid_record_layouts_and_constructor_types() {
    for (source, code) in [
        (
            "struct Sample\n    name FileStatus\nfn main\n    print(0)\n",
            "E121",
        ),
        (
            "struct Sample\n    x Int\n    x Bool\nfn main\n    print(0)\n",
            "E100",
        ),
        ("struct Int\n    x Int\nfn main\n    print(0)\n", "E100"),
        (
            "struct Sample\n    x Int\nstruct Sample\n    y Int\nfn main\n    print(0)\n",
            "E100",
        ),
        (
            "struct Sample\n    x Int\nfn main\n    let x = Sample(false)\n",
            "E103",
        ),
    ] {
        let (output, json) = check(source);
        assert_eq!(output.status.code(), Some(1), "{source}: {json}");
        assert_eq!(json["diagnostics"][0]["code"], code, "{source}: {json}");
    }
}

#[test]
fn scalar_record_values_copy_and_return_across_calls() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("records.nrn");
    std::fs::write(
        &source,
        concat!(
            "struct Sample\n",
            "    active Bool\n",
            "    count Int\n",
            "    ratio Float64\n",
            "fn make(n Int) returns Sample\n",
            "    return Sample(true, n, 2.5)\n",
            "fn adjust(s Sample) returns Sample\n",
            "    return Sample(s.active, s.count + 1, s.ratio)\n",
            "fn main\n",
            "    var first = make(40)\n",
            "    let second = first\n",
            "    first = adjust(first)\n",
            "    for i from 0 to 3\n",
            "        first = adjust(first)\n",
            "    print(second.count)\n",
            "    print(first.count)\n",
            "    print(first.ratio)\n",
            "    print(first.active)\n",
        ),
    )
    .unwrap();
    let output = run(&source);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"40\n44\n2.5\ntrue\n");
}

#[test]
fn scalar_records_reject_type_errors_and_foreign_aggregate_arguments() {
    for (source, code) in [
        (
            "struct A\n    x Int\nfn main\n    let a = A(1)\n    print(a.nope)\n",
            "E102",
        ),
        ("struct A\n    x Int\nfn main\n    print(A(1))\n", "E103"),
        (
            "struct A\n    x Int\nextern fn external(a A)\nfn main\n    print(0)\n",
            "E110",
        ),
        ("struct A\n    x Int\nfn main\n    let a = A()\n", "E104"),
        (
            "struct A\n    x Int\nstruct B\n    x Int\nfn main\n    var a = A(1)\n    a = B(2)\n",
            "E103",
        ),
    ] {
        let (output, json) = check(source);
        assert_eq!(output.status.code(), Some(1), "{source}: {json}");
        assert_eq!(json["diagnostics"][0]["code"], code, "{source}: {json}");
    }
}

#[test]
fn record_field_mutation_preserves_value_copies() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("fields.nrn");
    std::fs::write(
        &source,
        concat!(
            "struct Sample\n",
            "    active Bool\n",
            "    count Int\n",
            "    ratio Float64\n",
            "fn update(s Sample) returns Sample\n",
            "    var copy = s\n",
            "    copy.count = copy.count + 1\n",
            "    copy.active = false\n",
            "    copy.ratio = copy.ratio + 0.5\n",
            "    return copy\n",
            "fn main\n",
            "    var a = Sample(true, 40, 2.5)\n",
            "    let before = a\n",
            "    let updated = update(a)\n",
            "    a.count = a.count + 2\n",
            "    print(before.count)\n",
            "    print(updated.count)\n",
            "    print(a.count)\n",
            "    print(updated.active)\n",
            "    print(updated.ratio)\n",
            "    print(a.active)\n",
        ),
    )
    .unwrap();
    let output = run(&source);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"40\n41\n42\nfalse\n3\ntrue\n");
}

#[test]
fn record_field_mutation_checks_binding_and_field_types() {
    for (source, code) in [
        (
            "struct A\n    x Int\nfn main\n    let a = A(1)\n    a.x = 2\n",
            "E105",
        ),
        (
            "struct A\n    x Int\nfn main\n    var a = A(1)\n    a.x = false\n",
            "E103",
        ),
        (
            "struct A\n    x Int\nfn main\n    var a = A(1)\n    a.y = 2\n",
            "E102",
        ),
        (
            "struct A\n    x Int\nfn update(a A)\n    a.x = 2\nfn main\n    update(A(1))\n",
            "E105",
        ),
        ("fn main\n    var a = 1\n    a.x = 2\n", "E103"),
    ] {
        let (output, json) = check(source);
        assert_eq!(output.status.code(), Some(1), "{source}: {json}");
        assert_eq!(json["diagnostics"][0]["code"], code, "{source}: {json}");
    }
}

#[test]
fn nested_record_layout_and_value_operations() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("nested.nrn");
    std::fs::write(
        &source,
        concat!(
            "struct Outer\n",
            "    active Bool\n",
            "    inner Inner\n",
            "    other Inner\n",
            "struct Inner\n",
            "    count Int\n",
            "    flag Bool\n",
            "fn increment(value Outer) returns Outer\n",
            "    var result = value\n",
            "    result.inner.count = result.inner.count + 1\n",
            "    return result\n",
            "fn main\n",
            "    var a = Outer(true, Inner(40, false), Inner(8, true))\n",
            "    let original = a\n",
            "    a = increment(a)\n",
            "    a.other = a.inner\n",
            "    a.inner.count = 42\n",
            "    let inner = a.inner\n",
            "    print(original.inner.count)\n",
            "    print(a.other.count)\n",
            "    print(inner.count)\n",
        ),
    )
    .unwrap();
    let output = run(&source);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"40\n41\n42\n");
    let output = compiler().arg("abi").arg(&source).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["records"][0]["size"], 16);
    assert_eq!(report["records"][1]["size"], 40);
    assert_eq!(report["records"][1]["fields"][1]["offset"], 8);
    assert_eq!(report["records"][1]["fields"][1]["ty"], "Inner");
}

#[test]
fn rejects_recursive_and_unknown_record_fields() {
    for (source, code) in [
        ("struct A\n    a A\nfn main\n    print(0)\n", "E121"),
        (
            "struct A\n    b B\nstruct B\n    a A\nfn main\n    print(0)\n",
            "E121",
        ),
        ("struct A\n    a Missing\nfn main\n    print(0)\n", "E103"),
        (
            "struct A\n    x Int\nfn main\n    let a = A(1)\n    print(a.x.y)\n",
            "E103",
        ),
    ] {
        let (output, json) = check(source);
        assert_eq!(output.status.code(), Some(1), "{source}: {json}");
        assert_eq!(json["diagnostics"][0]["code"], code, "{source}: {json}");
    }
}

#[test]
fn record_text_ownership_survives_nested_copy_replacement_and_calls() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/text-records.nrn");
    let output = run(&source);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"hello!\nreplacement!\nhello!?\nhello!?\n");
    let output = compiler().arg("abi").arg(&source).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["records"][0]["size"], 32);
    assert_eq!(report["records"][1]["fields"][0]["ty"], "Text");
    assert_eq!(report["records"][1]["fields"][0]["size"], 8);
}

#[test]
fn records_reject_copying_unique_fields_and_foreign_record_results() {
    for (source, code) in [
        (
            "struct A\n    items IntList\nfn main\n    var a = A(int_list())\n    let b = a.items\n",
            "E111",
        ),
        (
            "struct A\n    text Text\nextern fn external returns A\nfn main\n    print(0)\n",
            "E110",
        ),
        (
            "struct A\n    text Text\nfn main\n    let a = A(\"a\")\n    a.text = \"b\"\n",
            "E105",
        ),
    ] {
        let (output, json) = check(source);
        assert_eq!(output.status.code(), Some(1), "{source}: {json}");
        assert_eq!(json["diagnostics"][0]["code"], code, "{source}: {json}");
    }
}

#[test]
fn public_record_types_are_nominal_and_module_scoped() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("main.nrn");
    std::fs::write(
        directory.path().join("left.nrn"),
        concat!(
            "pub struct Value\n    count Int\n",
            "struct Private\n    hidden Int\n",
            "pub fn create returns Value\n    return Value(40)\n",
        ),
    )
    .unwrap();
    std::fs::write(
        directory.path().join("right.nrn"),
        "public struct Value\n    text Text\n",
    )
    .unwrap();
    let formatted = compiler()
        .args(["format", "--style", "full"])
        .arg(directory.path().join("left.nrn"))
        .output()
        .unwrap();
    assert!(formatted.status.success(), "{formatted:?}");
    assert!(String::from_utf8_lossy(&formatted.stdout).contains("public struct Value"));
    let imports = "import \"left.nrn\" as left\nimport \"right.nrn\" as right\n";
    std::fs::write(
        &source,
        format!(
            "{imports}struct Pair\n    a left.Value\n    b right.Value\n\
             fn count(value left.Value) returns Int\n    return value.count\n\
             fn main\n    let pair = Pair(left.create(), right.Value(\"hello\"))\n    print(count(pair.a))\n    print(pair.b.text)\n"
        ),
    )
    .unwrap();
    let output = run(&source);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"40\nhello\n");
    let output = compiler().arg("abi").arg(&source).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["records"][0]["fields"][0]["record_id"], 2);
    assert_eq!(report["records"][0]["fields"][1]["record_id"], 3);
    assert_ne!(
        report["records"][2]["module"],
        report["records"][3]["module"]
    );

    for (body, code) in [
        ("fn main\n    let a = Value(1)\n", "E102"),
        ("fn main\n    let a = left.Private(1)\n", "E115"),
        (
            "fn consume(a left.Private)\n    print(0)\nfn main\n    print(0)\n",
            "E115",
        ),
        (
            "fn main\n    var a = left.Value(1)\n    a = right.Value(\"x\")\n",
            "E103",
        ),
        (
            "struct Hidden\n    x Int\npub struct Exposed\n    value Hidden\nfn main\n    print(0)\n",
            "E115",
        ),
        (
            "struct Hidden\n    x Int\npub fn expose returns Hidden\n    return Hidden(1)\nfn main\n    print(0)\n",
            "E115",
        ),
    ] {
        std::fs::write(&source, format!("{imports}{body}")).unwrap();
        let output = compiler()
            .arg("check")
            .arg(&source)
            .arg("--json")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{body}: {output:?}");
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["diagnostics"][0]["code"], code, "{body}: {report}");
    }
}

#[test]
fn unique_record_moves_and_field_borrows() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/owned-records.nrn");
    let output = run(&source);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"1\n65\nlabel!\n0\n1\n");
}

#[test]
fn unique_record_ownership_rejects_aliases_and_partial_moves() {
    for (body, code) in [
        ("var a = Owner(buffer(), buffer())\n    var b = a", "E111"),
        (
            "var a = Owner(buffer(), buffer())\n    var b = move a\n    print(a.first)",
            "E116",
        ),
        ("let a = Owner(buffer(), buffer())", "E111"),
        (
            "var a = Owner(buffer(), buffer())\n    var b = a.first",
            "E111",
        ),
        (
            "var a = Owner(buffer(), buffer())\n    both(a.first, a.first)",
            "E119",
        ),
    ] {
        let source = format!(
            "struct Owner\n    first Buffer\n    second Buffer\nfn both(a borrow Buffer, b borrow Buffer)\n    print(0)\nfn main\n    {body}\n"
        );
        let (output, json) = check(&source);
        assert_eq!(output.status.code(), Some(1), "{source}: {json}");
        assert_eq!(json["diagnostics"][0]["code"], code, "{source}: {json}");
    }
}

#[test]
fn disjoint_record_fields_can_be_borrowed_together() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/field-borrows.nrn");
    let output = run(&source);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"11\n22\n33\n2\n");
}

#[test]
fn overlapping_field_borrows_and_whole_record_moves_are_rejected() {
    for body in [
        "pair(a.inner.first, a.inner.first)",
        "pair(borrow a.inner.first, borrow a.inner.first)",
        "overlap(a.inner, a.inner.first)",
        "overlap_reverse(a.inner.first, a.inner)",
        "whole(a.inner.first, move a)",
        "later(a.inner.first, len(a.inner.first))",
        "later(borrow a.inner.first, buffer_pop(a.inner.first))",
    ] {
        let source = format!(
            "struct Inner\n    first Buffer\n    second Buffer\nstruct Outer\n    inner Inner\n    other Buffer\nfn pair(a borrow Buffer, b borrow Buffer)\n    print(0)\nfn overlap(a borrow Inner, b borrow Buffer)\n    print(0)\nfn overlap_reverse(a borrow Buffer, b borrow Inner)\n    print(0)\nfn whole(a borrow Buffer, b Outer)\n    print(0)\nfn later(a borrow Buffer, n Int)\n    print(n)\nfn main\n    var a = Outer(Inner(buffer(), buffer()), buffer())\n    {body}\n"
        );
        let (output, json) = check(&source);
        assert_eq!(output.status.code(), Some(1), "{source}: {json}");
        assert_eq!(json["diagnostics"][0]["code"], "E119", "{source}: {json}");
    }
}

#[test]
fn explicit_field_borrows_cannot_escape() {
    let source = "struct Owner\n    bytes Buffer\nfn main\n    var a = Owner(buffer())\n    var b = borrow a.bytes\n";
    let (output, json) = check(source);
    assert_eq!(output.status.code(), Some(1), "{json}");
    assert_eq!(json["diagnostics"][0]["code"], "E119");
}
