//! Comparison of explicit local test observations. Not a sandbox or proof of equivalence.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

const SCHEMA: u32 = 1;

#[derive(Clone, Deserialize, Serialize)]
pub struct Observed {
    pub ok: bool,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub utf8_output: bool,
}

#[derive(Deserialize, Serialize)]
pub struct Observation {
    pub name: String,
    pub file: String,
    pub scenario_fingerprint: String,
    #[serde(flatten)]
    pub observed: Observed,
}

#[derive(Deserialize, Serialize)]
pub struct Report {
    pub schema: u32,
    pub compiler_version: String,
    pub platform: String,
    pub filter: Option<String>,
    pub ok: bool,
    pub tests: Vec<Observation>,
}

#[derive(Serialize)]
pub struct CaseComparison {
    pub name: String,
    pub status: &'static str,
    pub differences: Vec<&'static str>,
    pub baseline: Option<Observed>,
}

#[derive(Serialize)]
pub struct Comparison {
    pub ok: bool,
    pub baseline_compiler_version: String,
    pub cases: Vec<CaseComparison>,
}

fn platform() -> String {
    format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS)
}

impl Report {
    pub fn new(filter: Option<String>, ok: bool, tests: Vec<Observation>) -> Self {
        Self {
            schema: SCHEMA,
            compiler_version: env!("CARGO_PKG_VERSION").into(),
            platform: platform(),
            filter,
            ok,
            tests,
        }
    }

    pub fn read(path: &Path, filter: &Option<String>) -> Result<Self, String> {
        let bytes =
            fs::read(path).map_err(|error| format!("could not read baseline report: {error}"))?;
        let report: Self = serde_json::from_slice(&bytes)
            .map_err(|error| format!("invalid baseline test report: {error}"))?;
        if report.schema != SCHEMA {
            return Err("unsupported baseline report schema".into());
        }
        if report.platform != platform() {
            return Err("baseline report platform differs from the current host".into());
        }
        if &report.filter != filter {
            return Err("baseline and current test filters differ".into());
        }
        if report.tests.is_empty() {
            return Err("baseline report contains no tests".into());
        }
        for case in &report.tests {
            if case.name.is_empty()
                || case.scenario_fingerprint.len() != 16
                || !case
                    .scenario_fingerprint
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit())
                || case.observed.ok != (case.observed.exit_code == Some(0))
            {
                return Err("invalid baseline test observation".into());
            }
        }
        report.index()?;
        Ok(report)
    }

    fn index(&self) -> Result<BTreeMap<&str, &Observation>, String> {
        let mut result = BTreeMap::new();
        for case in &self.tests {
            if result.insert(case.name.as_str(), case).is_some() {
                return Err(format!(
                    "ambiguous test name '{}'; use unique names for comparison",
                    case.name
                ));
            }
        }
        Ok(result)
    }

    pub fn compare(&self, baseline: &Self) -> Result<Comparison, String> {
        let before = baseline.index()?;
        let after = self.index()?;
        let names: BTreeSet<_> = before.keys().chain(after.keys()).copied().collect();
        let mut cases = Vec::new();
        for name in names {
            let mut differences = Vec::new();
            let status = match (before.get(name), after.get(name)) {
                (None, Some(_)) => "added",
                (Some(_), None) => "missing",
                (Some(old), Some(new)) => {
                    let old_value = &old.observed;
                    let new_value = &new.observed;
                    if old_value.ok != new_value.ok {
                        differences.push("ok");
                    }
                    if old_value.exit_code != new_value.exit_code {
                        differences.push("exit_code");
                    }
                    if old_value.stdout != new_value.stdout {
                        differences.push("stdout");
                    }
                    if old_value.stderr != new_value.stderr {
                        differences.push("stderr");
                    }
                    if old.scenario_fingerprint != new.scenario_fingerprint {
                        "scenario_changed"
                    } else if !old_value.utf8_output || !new_value.utf8_output {
                        "not_comparable"
                    } else if differences.is_empty() {
                        "unchanged"
                    } else {
                        "changed"
                    }
                }
                (None, None) => unreachable!("names come from the union of both reports"),
            };
            cases.push(CaseComparison {
                name: name.into(),
                status,
                differences,
                baseline: if matches!(status, "unchanged" | "added") {
                    None
                } else {
                    before.get(name).map(|case| case.observed.clone())
                },
            });
        }
        let ok = self.ok
            && cases
                .iter()
                .all(|case| matches!(case.status, "unchanged" | "added"));
        Ok(Comparison {
            ok,
            baseline_compiler_version: baseline.compiler_version.clone(),
            cases,
        })
    }
}
