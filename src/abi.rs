//! Describe the checked foreign interface without linking or executing external code.

use serde_json::{Value, json};

use crate::codegen::Target;
use crate::hir::{FunctionBody, Program};
use crate::syntax::Type;

fn c_type(ty: Type) -> &'static str {
    match ty {
        Type::Integer => "int64_t",
        Type::Float64 => "double",
        Type::Void => "void",
        _ => unreachable!("semantic checking restricts the current C ABI to scalar types"),
    }
}

pub fn report(program: &Program, target: Target) -> Value {
    let (target_name, calling_convention) = match target {
        Target::Windows => ("windows-x64", "win64"),
        Target::Linux => ("linux-x64", "system-v-amd64"),
    };
    let mut imports = program
        .functions
        .iter()
        .filter_map(|function| {
            let FunctionBody::External(symbol) = &function.body else {
                return None;
            };
            let parameters = function
                .parameters
                .iter()
                .map(|&ty| json!({"niron": ty.name(), "c": c_type(ty)}))
                .collect::<Vec<_>>();
            Some((
                symbol,
                json!({
                    "symbol": symbol,
                    "parameters": parameters,
                    "result": {"niron": function.result.name(), "c": c_type(function.result)},
                }),
            ))
        })
        .collect::<Vec<_>>();
    imports.sort_unstable_by_key(|(symbol, _)| *symbol);
    let imports = imports
        .into_iter()
        .map(|(_, item)| item)
        .collect::<Vec<_>>();
    json!({
        "ok": true,
        "schema_version": 1,
        "target": target_name,
        "calling_convention": calling_convention,
        "imports": imports,
        "records": program.records,
    })
}
