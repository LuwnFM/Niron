use crate::diagnostic::Span;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Integer,
    Boolean,
    Text,
    Buffer,
    IntList,
    Float64,
    FileStatus,
    Record(usize),
    Void,
}

impl Type {
    pub fn unique(self) -> bool {
        matches!(self, Self::Buffer | Self::IntList)
    }

    pub fn needs_drop(self) -> bool {
        self.unique() || matches!(self, Self::Text | Self::Record(_))
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "Integer" | "Int" => Some(Self::Integer),
            "Boolean" | "Bool" => Some(Self::Boolean),
            "Text" => Some(Self::Text),
            "Buffer" => Some(Self::Buffer),
            "IntList" => Some(Self::IntList),
            "Float64" => Some(Self::Float64),
            "FileStatus" => Some(Self::FileStatus),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Integer => "Integer",
            Self::Boolean => "Boolean",
            Self::Text => "Text",
            Self::Buffer => "Buffer",
            Self::IntList => "IntList",
            Self::Float64 => "Float64",
            Self::FileStatus => "FileStatus",
            Self::Record(_) => "record",
            Self::Void => "no value",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operator {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Neg,
}

impl Operator {
    pub(super) fn precedence(self) -> u8 {
        match self {
            Self::Eq | Self::Ne => 1,
            Self::Lt | Self::Le | Self::Gt | Self::Ge => 2,
            Self::Add | Self::Sub => 3,
            Self::Mul | Self::Div | Self::Rem => 4,
            Self::Neg => 5,
        }
    }
}

pub struct Unit {
    pub imports: Vec<Import>,
    pub functions: Vec<Function>,
    pub records: Vec<Record>,
}

pub struct Record {
    pub public: bool,
    pub name: String,
    pub span: Span,
    pub fields: Vec<Field>,
}

pub struct Field {
    pub name: String,
    pub span: Span,
    pub ty: TypeRef,
}

pub struct Import {
    pub path: String,
    pub path_span: Span,
    pub alias: String,
    pub alias_span: Span,
}

pub enum TypeRef {
    Builtin(Type),
    Named(String, Span),
    Qualified(String, String, Span),
}

pub struct Function {
    pub public: bool,
    pub test: bool,
    pub name: String,
    pub span: Span,
    pub end_line: usize,
    pub parameters: Vec<Parameter>,
    pub result: TypeRef,
    pub body: Option<Vec<Statement>>,
}

pub struct Parameter {
    pub name: String,
    pub span: Span,
    pub ty: TypeRef,
    pub borrowed: bool,
}

pub enum Statement {
    Bind {
        name: String,
        span: Span,
        mutable: bool,
        value: Expression,
    },
    Assign {
        name: String,
        span: Span,
        value: Expression,
    },
    AssignField {
        name: String,
        fields: Vec<String>,
        span: Span,
        value: Expression,
    },
    Call(Expression),
    If {
        condition: Expression,
        yes: Vec<Self>,
        no: Option<Vec<Self>>,
    },
    While {
        condition: Expression,
        body: Vec<Self>,
    },
    For {
        name: String,
        span: Span,
        start: Expression,
        end: Expression,
        body: Vec<Self>,
    },
    Break(Span),
    Continue(Span),
    Return(Span, Option<Expression>),
}

pub struct Expression {
    pub span: Span,
    pub kind: Expr,
}

pub enum Expr {
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Text(String),
    Name(String),
    Move(String),
    Borrow(String, Vec<String>),
    Call(String, Vec<Expression>),
    QualifiedCall(String, String, Vec<Expression>),
    QualifiedValue(String, Vec<String>),
    Negate(Box<Expression>),
    Binary(Operator, Box<Expression>, Box<Expression>),
}
