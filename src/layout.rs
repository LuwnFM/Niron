//! Backend-independent storage and record layouts for the supported x64 targets.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::diagnostic::{Diagnostic, Span};
use crate::source::Imports;
use crate::syntax::{Record, Type, TypeRef};

pub enum Storage {
    Integer64,
    Float64,
    Byte,
    Pointer,
}

impl Storage {
    pub fn of(ty: Type) -> Option<Self> {
        match ty {
            Type::Integer => Some(Self::Integer64),
            Type::Float64 => Some(Self::Float64),
            Type::Boolean | Type::FileStatus => Some(Self::Byte),
            Type::Text | Type::Buffer | Type::IntList | Type::Record(_) => Some(Self::Pointer),
            Type::Void => None,
        }
    }

    pub fn size_and_alignment(&self) -> (u64, u64) {
        match self {
            Self::Byte => (1, 1),
            Self::Integer64 | Self::Float64 | Self::Pointer => (8, 8),
        }
    }
}

#[derive(Serialize)]
pub struct RecordLayout {
    id: usize,
    module: usize,
    pub name: String,
    pub size: u64,
    pub alignment: u64,
    pub fields: Vec<FieldLayout>,
    #[serde(skip)]
    pub leaves: Vec<(Type, u64)>,
}

impl RecordLayout {
    pub fn unique(&self) -> bool {
        self.leaves.iter().any(|(ty, _)| ty.unique())
    }
}

#[derive(Serialize)]
pub struct FieldLayout {
    pub name: String,
    ty: String,
    #[serde(skip)]
    pub kind: Type,
    #[serde(skip_serializing_if = "Option::is_none")]
    record_id: Option<usize>,
    pub offset: u64,
    size: u64,
    alignment: u64,
}

fn align_up(offset: u64, alignment: u64) -> Option<u64> {
    offset
        .checked_add(alignment - 1)
        .map(|value| value & !(alignment - 1))
}

// Bound both the stack allocation and the expansion of scalar copy operations.
const MAX_RECORD_SIZE: u64 = 65_536;
const MAX_RECORD_LEAVES: usize = 8_192;

fn record_layout(
    id: usize,
    module: usize,
    record: &Record,
    kinds: &[Type],
    layouts: &[Option<RecordLayout>],
) -> Result<RecordLayout, Diagnostic> {
    let overflow = || {
        Diagnostic::new(
            "E121",
            record.span,
            "record layout exceeds the current size or field expansion limit",
        )
    };
    let mut fields = Vec::new();
    let mut leaves = Vec::new();
    let mut offset = 0;
    let mut alignment = 1;
    for (field, &kind) in record.fields.iter().zip(kinds) {
        let (size, field_alignment, ty) = match kind {
            Type::Record(id) => {
                let nested = layouts[id].as_ref().expect("dependencies are ready");
                (nested.size, nested.alignment, nested.name.clone())
            }
            _ => {
                let (size, alignment) = Storage::of(kind)
                    .expect("record fields are checked scalar types")
                    .size_and_alignment();
                (size, alignment, kind.name().to_owned())
            }
        };
        offset = align_up(offset, field_alignment).ok_or_else(overflow)?;
        let end = offset.checked_add(size).ok_or_else(overflow)?;
        if end > MAX_RECORD_SIZE {
            return Err(overflow());
        }
        if let Type::Record(id) = kind {
            let nested = layouts[id].as_ref().expect("dependencies are ready");
            if leaves.len() + nested.leaves.len() > MAX_RECORD_LEAVES {
                return Err(overflow());
            }
            leaves.extend(
                nested
                    .leaves
                    .iter()
                    .map(|&(ty, relative)| (ty, offset + relative)),
            );
        } else {
            if leaves.len() == MAX_RECORD_LEAVES {
                return Err(overflow());
            }
            leaves.push((kind, offset));
        }
        fields.push(FieldLayout {
            name: field.name.clone(),
            ty,
            kind,
            record_id: match kind {
                Type::Record(id) => Some(id),
                _ => None,
            },
            offset,
            size,
            alignment: field_alignment,
        });
        offset = end;
        alignment = alignment.max(field_alignment);
    }
    let size = align_up(offset, alignment).ok_or_else(overflow)?;
    if size > MAX_RECORD_SIZE {
        return Err(overflow());
    }
    Ok(RecordLayout {
        id,
        module,
        name: record.name.clone(),
        size,
        alignment,
        fields,
        leaves,
    })
}

pub struct RecordNames<'a> {
    pub ordered: Vec<&'a Record>,
    names: Vec<BTreeMap<&'a str, usize>>,
    imports: &'a [Imports],
    explicit_count: usize,
}

impl<'a> RecordNames<'a> {
    pub fn new(
        records: &[&'a Record],
        imports: &'a [Imports],
        explicit_count: usize,
    ) -> Result<Self, Diagnostic> {
        let mut ordered = records.to_vec();
        ordered.sort_by(|left, right| {
            left.name
                .cmp(&right.name)
                .then(left.span.file.cmp(&right.span.file))
        });
        let mut catalog = Self {
            ordered,
            names: vec![BTreeMap::new(); imports.len()],
            imports,
            explicit_count,
        };
        for (id, record) in catalog.ordered.iter().enumerate() {
            if Type::from_name(&record.name).is_some() {
                return Err(Diagnostic::new(
                    "E100",
                    record.span,
                    "record name conflicts with a built-in type",
                ));
            }
            let scope = catalog.scope(record.span.file);
            if let Some(previous) = catalog.names[scope].insert(record.name.as_str(), id) {
                return Err(Diagnostic::new(
                    "E100",
                    record.span,
                    format!("record '{}' is already declared", record.name),
                )
                .related(catalog.ordered[previous].span));
            }
        }
        Ok(catalog)
    }

    pub fn scope(&self, file: usize) -> usize {
        if file < self.explicit_count { 0 } else { file }
    }

    pub fn local(&self, file: usize, name: &str) -> Option<usize> {
        self.names[self.scope(file)].get(name).copied()
    }

    pub fn member(
        &self,
        file: usize,
        alias: &str,
        name: &str,
        span: Span,
    ) -> Result<Option<usize>, Diagnostic> {
        let Some(&(target, _)) = self.imports[file].get(alias) else {
            return Ok(None);
        };
        let Some(id) = self
            .local(target, name)
            .filter(|&id| self.ordered[id].span.file == target)
        else {
            return Ok(None);
        };
        if !self.ordered[id].public {
            return Err(Diagnostic::new(
                "E115",
                span,
                format!("record '{alias}.{name}' is private"),
            )
            .related(self.ordered[id].span));
        }
        Ok(Some(id))
    }

    pub fn resolve(&self, file: usize, reference: &TypeRef) -> Result<Type, Diagnostic> {
        match reference {
            TypeRef::Builtin(ty) => Ok(*ty),
            TypeRef::Named(name, span) => self
                .local(file, name)
                .map(Type::Record)
                .ok_or_else(|| Diagnostic::new("E103", *span, format!("unknown type '{name}'"))),
            TypeRef::Qualified(alias, name, span) => self
                .member(file, alias, name, *span)?
                .map(Type::Record)
                .ok_or_else(|| {
                    Diagnostic::new("E103", *span, format!("unknown type '{alias}.{name}'"))
                }),
        }
    }

    pub fn check_public_type(&self, ty: Type, span: Span) -> Result<(), Diagnostic> {
        if let Type::Record(id) = ty
            && !self.ordered[id].public
        {
            return Err(Diagnostic::new(
                "E115",
                span,
                "public declarations cannot expose a private record type",
            )
            .related(self.ordered[id].span));
        }
        Ok(())
    }
}

pub fn check(catalog: &RecordNames<'_>) -> Result<Vec<RecordLayout>, Diagnostic> {
    let ordered = &catalog.ordered;
    let mut kinds = Vec::new();
    let mut remaining = Vec::new();
    let mut dependents = vec![Vec::new(); ordered.len()];
    for (id, record) in ordered.iter().enumerate() {
        let mut fields = BTreeMap::new();
        let mut types = Vec::new();
        let mut count = 0;
        for field in &record.fields {
            if let Some(previous) = fields.insert(field.name.as_str(), field.span) {
                return Err(Diagnostic::new(
                    "E100",
                    field.span,
                    format!("field '{}' is already declared", field.name),
                )
                .related(previous));
            }
            let kind = match &field.ty {
                TypeRef::Builtin(ty)
                    if matches!(
                        ty,
                        Type::Integer
                            | Type::Boolean
                            | Type::Float64
                            | Type::Text
                            | Type::Buffer
                            | Type::IntList
                    ) =>
                {
                    *ty
                }
                TypeRef::Named(..) | TypeRef::Qualified(..) => {
                    let kind = catalog.resolve(record.span.file, &field.ty)?;
                    let Type::Record(target) = kind else {
                        unreachable!("named types are records")
                    };
                    if record.public {
                        catalog.check_public_type(kind, field.span)?;
                    }
                    dependents[target].push(id);
                    count += 1;
                    kind
                }
                _ => {
                    return Err(Diagnostic::new(
                        "E121",
                        field.span,
                        "unsupported record field type",
                    ));
                }
            };
            types.push(kind);
        }
        kinds.push(types);
        remaining.push(count);
    }

    // Topological layout: no recursion on untrusted source declarations.
    let mut ready: Vec<_> = remaining
        .iter()
        .enumerate()
        .filter_map(|(id, &count)| (count == 0).then_some(id))
        .collect();
    let mut layouts: Vec<Option<RecordLayout>> = (0..ordered.len()).map(|_| None).collect();
    while let Some(id) = ready.pop() {
        layouts[id] = Some(record_layout(
            id,
            catalog.scope(ordered[id].span.file),
            ordered[id],
            &kinds[id],
            &layouts,
        )?);
        for &dependent in &dependents[id] {
            remaining[dependent] -= 1;
            if remaining[dependent] == 0 {
                ready.push(dependent);
            }
        }
    }
    if let Some(id) = layouts.iter().position(Option::is_none) {
        return Err(Diagnostic::new(
            "E121",
            ordered[id].span,
            "record contains or depends on a recursive inline layout",
        ));
    }
    Ok(layouts
        .into_iter()
        .map(|layout| layout.expect("all layouts resolved"))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::align_up;

    #[test]
    fn alignment_checks_padding_and_overflow() {
        assert_eq!(align_up(0, 8), Some(0));
        assert_eq!(align_up(1, 8), Some(8));
        assert_eq!(align_up(8, 8), Some(8));
        assert_eq!(align_up(u64::MAX, 8), None);
        assert_eq!(align_up(u64::MAX - 7, 8), Some(u64::MAX - 7));
    }
}
