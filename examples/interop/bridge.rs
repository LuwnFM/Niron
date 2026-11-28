use std::path::PathBuf;
use std::process::Command;

#[unsafe(no_mangle)]
pub extern "C" fn sample_add(left: i64, right: i64) -> i64 {
    left.wrapping_add(right)
}

#[unsafe(no_mangle)]
pub extern "C" fn sample_python(value: i64) -> i64 {
    let mut command = interpreter("NIRON_PYTHON", "python");
    command.args(["-I", "-c", include_str!("bridge.py")]);
    invoke(command, value)
}

#[unsafe(no_mangle)]
pub extern "C" fn sample_java(value: i64) -> i64 {
    let mut command = interpreter("NIRON_JAVA", "java");
    let source = std::env::current_exe().map(|path| path.with_file_name("Bridge.java"));
    match source {
        Ok(source) => command.arg(source),
        Err(error) => return failure(&error.to_string()),
    };
    invoke(command, value)
}

fn interpreter(variable: &str, default: &str) -> Command {
    let executable = std::env::var_os(variable).map_or_else(|| PathBuf::from(default), PathBuf::from);
    Command::new(executable)
}

fn invoke(mut command: Command, value: i64) -> i64 {
    let output = match command.arg(value.to_string()).output() {
        Ok(output) => output,
        Err(error) => return failure(&error.to_string()),
    };
    if !output.status.success() {
        return failure(&format!(
            "{}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    match String::from_utf8_lossy(&output.stdout).trim().parse() {
        Ok(value) => value,
        Err(error) => failure(&format!("the adapter must print one integer: {error}")),
    }
}

fn failure(reason: &str) -> i64 {
    eprintln!("Niron interop example: {reason}");
    i64::MIN
}

#[unsafe(no_mangle)]
pub extern "C" fn sample_mix(a: i64, b: f64, c: i64, d: f64, e: f64) -> f64 {
    a as f64 + b * c as f64 + d - e
}
