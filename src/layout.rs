//! Backend-independent storage and record layouts for the supported x64 targets.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::diagnostic::Diagnostic;
use crate::syntax::{Record, Type};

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
}

#[derive(Serialize)]
pub struct FieldLayout {
    pub name: String,
    ty: &'static str,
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

fn record_layout(record: &Record) -> Result<RecordLayout, Diagnostic> {
    let overflow = || {
        Diagnostic::new(
            "E121",
            record.span,
            "record layout exceeds addressable size",
        )
    };
    let mut fields = Vec::new();
    let mut names = BTreeMap::new();
    let mut offset = 0;
    let mut alignment = 1;
    for field in &record.fields {
        if let Some(previous) = names.insert(field.name.as_str(), field.span) {
            return Err(Diagnostic::new(
                "E100",
                field.span,
                format!("field '{}' is already declared", field.name),
            )
            .related(previous));
        }
        if !matches!(field.ty, Type::Integer | Type::Boolean | Type::Float64) {
            return Err(Diagnostic::new(
                "E121",
                field.span,
                "record layout preview supports Integer, Boolean and Float64 fields only",
            ));
        }
        let (size, field_alignment) = Storage::of(field.ty)
            .expect("record fields are checked scalar types")
            .size_and_alignment();
        offset = align_up(offset, field_alignment).ok_or_else(overflow)?;
        fields.push(FieldLayout {
            name: field.name.clone(),
            ty: field.ty.name(),
            kind: field.ty,
            offset,
            size,
            alignment: field_alignment,
        });
        offset = offset.checked_add(size).ok_or_else(overflow)?;
        alignment = alignment.max(field_alignment);
    }
    let size = align_up(offset, alignment).ok_or_else(overflow)?;
    if size > i32::MAX as u64 {
        return Err(overflow());
    }
    Ok(RecordLayout {
        name: record.name.clone(),
        size,
        alignment,
        fields,
    })
}

pub fn check(records: &[&Record]) -> Result<Vec<RecordLayout>, Diagnostic> {
    // The preview has one project-wide record namespace. Module-scoped types
    // will be introduced with record values and their type resolution.
    let mut names = BTreeMap::new();
    let mut layouts = Vec::new();
    for record in records {
        if Type::from_name(&record.name).is_some() {
            return Err(Diagnostic::new(
                "E100",
                record.span,
                "record name conflicts with a built-in type",
            ));
        }
        if let Some(previous) = names.insert(record.name.as_str(), record.span) {
            return Err(Diagnostic::new(
                "E100",
                record.span,
                format!("record '{}' is already declared", record.name),
            )
            .related(previous));
        }
        layouts.push(record_layout(record)?);
    }
    layouts.sort_unstable_by(|left, right| left.name.cmp(&right.name));
    Ok(layouts)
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
