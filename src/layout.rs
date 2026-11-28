//! Backend-independent storage and record layouts for the supported x64 targets.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::diagnostic::Diagnostic;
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

    fn size_and_alignment(&self) -> (u64, u64) {
        match self {
            Self::Byte => (1, 1),
            Self::Integer64 | Self::Float64 | Self::Pointer => (8, 8),
        }
    }
}

#[derive(Serialize)]
pub struct RecordLayout {
    pub name: String,
    pub size: u64,
    pub alignment: u64,
    pub fields: Vec<FieldLayout>,
    #[serde(skip)]
    pub leaves: Vec<(Type, u64)>,
}

#[derive(Serialize)]
pub struct FieldLayout {
    pub name: String,
    ty: String,
    #[serde(skip)]
    pub kind: Type,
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
        name: record.name.clone(),
        size,
        alignment,
        fields,
        leaves,
    })
}

pub fn check(records: &[&Record]) -> Result<Vec<RecordLayout>, Diagnostic> {
    let mut ordered = records.to_vec();
    ordered.sort_by(|left, right| left.name.cmp(&right.name));
    let mut names = BTreeMap::new();
    for (id, record) in ordered.iter().enumerate() {
        if Type::from_name(&record.name).is_some() {
            return Err(Diagnostic::new(
                "E100",
                record.span,
                "record name conflicts with a built-in type",
            ));
        }
        if let Some(previous) = names.insert(record.name.as_str(), id) {
            return Err(Diagnostic::new(
                "E100",
                record.span,
                format!("record '{}' is already declared", record.name),
            )
            .related(ordered[previous].span));
        }
    }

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
                        Type::Integer | Type::Boolean | Type::Float64 | Type::Text
                    ) =>
                {
                    *ty
                }
                TypeRef::Named(name, span) => {
                    let &target = names.get(name.as_str()).ok_or_else(|| {
                        Diagnostic::new("E103", *span, format!("unknown type '{name}'"))
                    })?;
                    dependents[target].push(id);
                    count += 1;
                    Type::Record(target)
                }
                _ => {
                    return Err(Diagnostic::new(
                        "E121",
                        field.span,
                        "record fields must be Integer, Boolean, Float64, Text or another record",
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
        layouts[id] = Some(record_layout(ordered[id], &kinds[id], &layouts)?);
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
