//! Context-aware spellings: only the parser may mark a token as an alias.

#[derive(Clone, Copy, Default)]
pub enum AliasStyle {
    #[default]
    Preserve,
    Full,
    Short,
}

#[derive(Clone, Copy)]
pub(super) enum Alias {
    Function,
    Variable,
    Public,
    Integer,
    Boolean,
    Print,
    Length,
    ToInteger,
}

impl Alias {
    pub(super) fn keyword(word: &str) -> Option<Self> {
        match word {
            "function" | "fn" => Some(Self::Function),
            "variable" | "var" => Some(Self::Variable),
            "public" | "pub" => Some(Self::Public),
            _ => None,
        }
    }

    pub(super) fn type_name(word: &str) -> Option<Self> {
        match word {
            "Integer" | "Int" => Some(Self::Integer),
            "Boolean" | "Bool" => Some(Self::Boolean),
            _ => None,
        }
    }

    pub(super) fn builtin(word: &str) -> Option<Self> {
        match word {
            "print" | "prnt" => Some(Self::Print),
            "length" | "len" => Some(Self::Length),
            "to_integer" | "to_int" => Some(Self::ToInteger),
            _ => None,
        }
    }

    pub(super) fn spelling(self, style: AliasStyle) -> Option<&'static str> {
        let (full, short) = match self {
            Self::Function => ("function", "fn"),
            Self::Variable => ("variable", "var"),
            Self::Public => ("public", "pub"),
            Self::Integer => ("Integer", "Int"),
            Self::Boolean => ("Boolean", "Bool"),
            Self::Print => ("print", "prnt"),
            Self::Length => ("length", "len"),
            Self::ToInteger => ("to_integer", "to_int"),
        };
        match style {
            AliasStyle::Preserve => None,
            AliasStyle::Full => Some(full),
            AliasStyle::Short => Some(short),
        }
    }
}
