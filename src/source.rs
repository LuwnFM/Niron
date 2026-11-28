//! Source-file identity and import graph resolution.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::diagnostic::{Diagnostic, Span};
use crate::{hir, semantics, syntax};

pub type Imports = HashMap<String, (usize, Span)>;

struct SourceFile {
    path: PathBuf,
    canonical: PathBuf,
    text: String,
}

pub struct Project {
    files: Vec<SourceFile>,
    canonical_paths: HashMap<PathBuf, usize>,
    explicit_count: usize,
}

impl Project {
    pub fn load(entry: &Path, additional: &[PathBuf]) -> Result<Self, String> {
        let mut project = Self {
            files: Vec::new(),
            canonical_paths: HashMap::new(),
            explicit_count: 1 + additional.len(),
        };
        for path in std::iter::once(entry).chain(additional.iter().map(PathBuf::as_path)) {
            let canonical =
                fs::canonicalize(path).map_err(|error| format!("{}: {error}", path.display()))?;
            if project.canonical_paths.contains_key(&canonical) {
                return Err(format!(
                    "source file supplied more than once: {}",
                    path.display()
                ));
            }
            project
                .add_file(path.to_path_buf(), canonical)
                .map_err(|error| format!("{}: {error}", path.display()))?;
        }
        Ok(project)
    }

    fn add_file(&mut self, path: PathBuf, canonical: PathBuf) -> std::io::Result<usize> {
        let text = fs::read_to_string(&canonical)?;
        let id = self.files.len();
        self.canonical_paths.insert(canonical.clone(), id);
        self.files.push(SourceFile {
            path,
            canonical,
            text,
        });
        Ok(id)
    }

    pub fn path(&self, file: usize) -> &Path {
        &self.files[file].path
    }

    pub fn scenario_fingerprint(&self, case: &hir::TestCase) -> String {
        // Stable FNV-1a over the test declaration/body with normalized line endings.
        // This is a change detector, not a cryptographic signature.
        let mut hash = 0xcbf29ce484222325_u64;
        for line in self.files[case.span.file]
            .text
            .lines()
            .skip(case.span.line - 1)
            .take(case.end_line - case.span.line + 1)
        {
            for byte in line.bytes().chain(std::iter::once(b'\n')) {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x100000001b3);
            }
        }
        format!("{hash:016x}")
    }

    fn parse(&self, id: usize) -> Result<syntax::Unit, Diagnostic> {
        syntax::parse(id, &self.files[id].text)
    }

    fn import_file(&mut self, from: usize, import: &syntax::Import) -> Result<usize, Diagnostic> {
        let relative = Path::new(&import.path);
        if import.path.starts_with('/')
            || import.path.contains(['\\', ':'])
            || import.path.chars().any(char::is_control)
            || !crate::is_source_path(relative.as_os_str())
        {
            return Err(Diagnostic::new(
                "E112",
                import.path_span,
                "expected a relative .niron or .nrn path with '/' separators",
            ));
        }
        let directory = self.files[from]
            .canonical
            .parent()
            .expect("source file has a parent");
        let path = directory.join(relative);
        let error = |error: std::io::Error| {
            Diagnostic::new(
                "E112",
                import.path_span,
                format!("could not load import '{}': {error}", import.path),
            )
        };
        let canonical = fs::canonicalize(&path).map_err(error)?;
        if let Some(&id) = self.canonical_paths.get(&canonical) {
            return Ok(id);
        }
        self.add_file(path, canonical).map_err(error)
    }

    pub fn check(&mut self, mode: semantics::CheckMode) -> Result<hir::Program, Diagnostic> {
        let mut imports = vec![Imports::new(); self.files.len()];
        let mut definitions = Vec::new();
        definitions.resize_with(self.files.len(), || None);
        for root in 0..self.explicit_count {
            if definitions[root].is_some() {
                continue;
            }
            let mut active = HashMap::from([(root, None)]);
            let unit = self.parse(root)?;
            definitions[root] = Some((unit.functions, unit.records));
            let mut stack = vec![(root, unit.imports.into_iter())];
            while let Some((file, remaining)) = stack.last_mut() {
                let Some(import) = remaining.next() else {
                    active.remove(file);
                    stack.pop();
                    continue;
                };
                let file = *file;
                if let Some((_, previous)) = imports[file].get(&import.alias) {
                    return Err(Diagnostic::new(
                        "E113",
                        import.alias_span,
                        format!(
                            "module alias '{}' is already declared in this file",
                            import.alias
                        ),
                    )
                    .related(*previous));
                }
                let target = self.import_file(file, &import)?;
                if let Some(previous) = active.get(&target) {
                    let related = previous.or_else(|| active[&file]);
                    let mut error = Diagnostic::new(
                        "E114",
                        import.path_span,
                        format!("cyclic import of '{}'", import.path),
                    );
                    if let Some(span) = related {
                        error = error.related(span);
                    }
                    return Err(error);
                }
                imports[file].insert(import.alias, (target, import.alias_span));
                imports.resize_with(self.files.len(), Imports::new);
                definitions.resize_with(self.files.len(), || None);
                if definitions[target].is_none() {
                    let unit = self.parse(target)?;
                    definitions[target] = Some((unit.functions, unit.records));
                    active.insert(target, Some(import.path_span));
                    stack.push((target, unit.imports.into_iter()));
                }
            }
        }
        let functions: Vec<_> = definitions
            .iter()
            .flatten()
            .flat_map(|(functions, _)| functions)
            .collect();
        let records: Vec<_> = definitions
            .iter()
            .flatten()
            .flat_map(|(_, records)| records)
            .collect();
        semantics::check(&functions, &records, &imports, self.explicit_count, mode)
    }

    pub fn contains_output(&self, output: &Path) -> bool {
        self.files.iter().any(|file| file.path == output)
            || fs::canonicalize(output)
                .is_ok_and(|canonical| self.canonical_paths.contains_key(&canonical))
    }
}
