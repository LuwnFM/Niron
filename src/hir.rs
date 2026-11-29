//! Typed high-level IR. Local and function identifiers are resolved before code generation.

use crate::diagnostic::Span;
use crate::syntax::{Operator, Type};

pub type LocalId = usize;
pub type FunctionId = usize;

pub struct Program {
    pub functions: Vec<Function>,
    pub records: Vec<crate::layout::RecordLayout>,
    pub entry: Option<FunctionId>,
    pub tests: Vec<TestCase>,
}

pub struct TestCase {
    pub entry: FunctionId,
    pub name: String,
    pub span: Span,
    pub end_line: usize,
}

pub struct Function {
    pub parameters: Vec<Type>,
    pub borrowed_parameters: Vec<LocalId>,
    pub result: Type,
    pub locals: Vec<Type>,
    pub body: FunctionBody,
}

pub enum FunctionBody {
    Defined(Block),
    External(String),
}

pub struct Block {
    pub statements: Vec<Statement>,
    // True when control cannot fall through (return or loop transfer).
    pub returns: bool,
}

pub enum Statement {
    Store(LocalId, Expression),
    StoreField(LocalId, u64, Expression),
    Own(LocalId, Expression),
    Replace(LocalId, Expression),
    Call(Expression),
    If {
        condition: Expression,
        yes: Block,
        no: Option<Block>,
    },
    While {
        condition: Expression,
        body: Block,
    },
    For {
        local: LocalId,
        start: Expression,
        end: Expression,
        body: Block,
    },
    Break,
    Continue,
    Return(Option<Expression>),
}

pub struct Expression {
    pub ty: Type,
    pub kind: Expr,
}

#[derive(Clone, Copy)]
pub struct Place {
    pub local: LocalId,
    pub offset: Option<u64>,
    pub ty: Type,
}

pub enum Expr {
    Integer(i64),
    Float(f64),
    Boolean(bool),
    FileStatus(FileStatus),
    Text(String),
    Local(LocalId),
    RecordNew(usize, Vec<Expression>),
    RecordField(LocalId, u64),
    NewBuffer,
    Move(LocalId),
    NewList,
    List(ListOperation, Place, Vec<Expression>),
    Length(LengthKind, Box<Expression>),
    Borrow(Place),
    Assert(Box<Expression>),
    Call(FunctionId, Vec<Expression>),
    Print(Box<Expression>),
    BufferPush(Place, Box<Expression>),
    BufferPop(Place),
    BufferEmpty(Place),
    File(FileOperation, Box<Expression>, Place),
    Convert(Box<Expression>),
    Negate(Box<Expression>),
    Binary(Operator, Box<Expression>, Box<Expression>),
}

#[derive(Clone, Copy)]
#[repr(u8)]
// Numeric values match NironFileStatus in the runtime.
pub enum FileStatus {
    Ok = 0,
    NotFound = 1,
    PermissionDenied = 2,
    InvalidPath = 3,
    IoError = 4,
}

#[derive(Clone, Copy)]
pub enum FileOperation {
    Read,
    Write,
}

#[derive(Clone, Copy)]
pub enum ListOperation {
    Push,
    Pop,
    Get,
    Set,
}

#[derive(Clone, Copy)]
pub enum LengthKind {
    Text,
    TextBytes,
    Buffer,
    IntList,
}
