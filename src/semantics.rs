use std::collections::HashMap;

use crate::diagnostic::{Diagnostic, Span};
use crate::hir::{
    Block, Expr, Expression, FileOperation, FileStatus, Function, FunctionBody, FunctionId,
    LengthKind, ListOperation, LocalId, Program, Statement, TestCase,
};
use crate::layout::{RecordLayout, RecordNames};
use crate::source::Imports;
use crate::syntax::{self, Operator, Type};

#[derive(Clone, Copy)]
struct Local {
    id: LocalId,
    ty: Type,
    mutable: bool,
    declaration: Span,
}

struct Checker<'a> {
    symbols: &'a Symbols<'a>,
    file: usize,
    result: Type,
    scopes: Vec<HashMap<&'a str, Local>>,
    locals: Vec<Type>,
    // None means available. A span records a move on at least one reaching path.
    moved: Vec<Option<Span>>,
    borrowed_parameters: Vec<LocalId>,
    active_borrows: Vec<(LocalId, Span)>,
    loop_entries: Vec<Vec<Option<Span>>>,
}

fn builtin(name: &str) -> bool {
    matches!(
        name,
        "print"
            | "prnt"
            | "buffer"
            | "buffer_push"
            | "buffer_pop"
            | "buffer_empty"
            | "file_read"
            | "file_write"
            | "int_list"
            | "list_push"
            | "list_pop"
            | "list_get"
            | "list_set"
            | "length"
            | "len"
            | "text_bytes"
            | "assert"
            | "to_float64"
            | "to_integer"
            | "to_int"
    )
}

struct Symbols<'a> {
    definitions: &'a [&'a syntax::Function],
    declarations: Vec<HashMap<&'a str, FunctionId>>,
    imports: &'a [Imports],
    explicit_count: usize,
    records: &'a [RecordLayout],
    record_names: &'a RecordNames<'a>,
    signatures: Vec<Signature>,
}

struct Signature {
    parameters: Vec<Type>,
    result: Type,
}

impl Symbols<'_> {
    fn type_name(&self, ty: Type) -> String {
        match ty {
            Type::Record(id) => {
                let name = &self.records[id].name;
                let file = self.record_names.ordered[id].span.file;
                let module = self.record_names.scope(file);
                if module == 0 {
                    name.clone()
                } else {
                    format!("{name} (module #{module})")
                }
            }
            _ => ty.name().to_owned(),
        }
    }

    fn scope(&self, file: usize) -> usize {
        if file < self.explicit_count { 0 } else { file }
    }

    fn resolve(&self, file: usize, name: &str) -> Option<FunctionId> {
        self.declarations[self.scope(file)].get(name).copied()
    }

    fn resolve_member(
        &self,
        file: usize,
        alias: &str,
        name: &str,
        span: Span,
    ) -> Result<FunctionId, Diagnostic> {
        let &(target, import_span) = self.imports[file].get(alias).ok_or_else(|| {
            Diagnostic::new("E102", span, format!("unknown module alias '{alias}'"))
        })?;
        let id = self
            .resolve(target, name)
            .filter(|&id| self.definitions[id].span.file == target)
            .ok_or_else(|| unknown(span, &format!("{alias}.{name}")).related(import_span))?;
        let definition = self.definitions[id];
        if !definition.public {
            return Err(Diagnostic::new(
                "E115",
                span,
                format!("function '{alias}.{name}' is private"),
            )
            .related(definition.span));
        }
        Ok(id)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CheckMode {
    Executable,
    Tests,
    Interface,
}

pub fn check(
    functions: &[&syntax::Function],
    records: &[&syntax::Record],
    imports: &[Imports],
    explicit_count: usize,
    mode: CheckMode,
) -> Result<Program, Diagnostic> {
    let record_names = RecordNames::new(records, imports, explicit_count)?;
    let layouts = crate::layout::check(&record_names)?;
    for record in records {
        if builtin(&record.name)
            || functions.iter().any(|function| {
                function.name == record.name
                    && record_names.scope(function.span.file)
                        == record_names.scope(record.span.file)
            })
        {
            return Err(Diagnostic::new(
                "E100",
                record.span,
                "record name conflicts with a function or built-in",
            ));
        }
    }
    let signatures = functions
        .iter()
        .map(|function| {
            let parameters = function
                .parameters
                .iter()
                .map(|parameter| {
                    let ty = record_names.resolve(function.span.file, &parameter.ty)?;
                    if function.public {
                        record_names.check_public_type(ty, parameter.span)?;
                    }
                    Ok(ty)
                })
                .collect::<Result<Vec<_>, Diagnostic>>()?;
            let result = record_names.resolve(function.span.file, &function.result)?;
            if function.public {
                record_names.check_public_type(result, function.span)?;
            }
            Ok(Signature { parameters, result })
        })
        .collect::<Result<Vec<_>, Diagnostic>>()?;
    let mut symbols = Symbols {
        definitions: functions,
        declarations: vec![HashMap::new(); imports.len()],
        imports,
        explicit_count,
        records: &layouts,
        record_names: &record_names,
        signatures,
    };
    let mut external_symbols = HashMap::new();
    for (id, function) in functions.iter().enumerate() {
        if builtin(&function.name) {
            return Err(Diagnostic::new(
                "E100",
                function.span,
                format!(
                    "'{}' is reserved for the built-in function '{}'",
                    function.name,
                    if function.name == "prnt" {
                        "print"
                    } else {
                        &function.name
                    }
                ),
            ));
        }
        let scope = symbols.scope(function.span.file);
        if let Some(previous) = symbols.declarations[scope].insert(function.name.as_str(), id) {
            return Err(Diagnostic::new(
                "E100",
                function.span,
                format!("function '{}' is already declared", function.name),
            )
            .related(functions[previous].span));
        }
        if function.body.is_none() && function.name.starts_with("niron_") {
            return Err(Diagnostic::new(
                "E110",
                function.span,
                "external symbols beginning with 'niron_' are reserved for the compiler and runtime",
            ));
        }
        if function.body.is_none()
            && let Some(previous) = external_symbols.insert(function.name.as_str(), function.span)
        {
            return Err(Diagnostic::new(
                "E100",
                function.span,
                format!("external symbol '{}' is already declared", function.name),
            )
            .related(previous));
        }
    }
    let entry = symbols.resolve(0, "main").filter(|&id| !functions[id].test);
    let fallback = functions.first().map_or(
        Span {
            file: 0,
            line: 1,
            column: 1,
            end_column: 1,
        },
        |function| function.span,
    );
    if mode == CheckMode::Executable && entry.is_none() {
        return Err(
            Diagnostic::new("E101", fallback, "missing entry point 'main'")
                .help("Declare a zero-parameter 'function main' without a return type."),
        );
    }
    if let Some(id) = entry {
        let main = functions[id];
        if main.body.is_none()
            || !main.parameters.is_empty()
            || symbols.signatures[id].result != Type::Void
        {
            return Err(Diagnostic::new(
                "E101",
                main.span,
                "'main' must have a body, take no parameters and return no value",
            ));
        }
    }

    let mut tests = Vec::new();
    for (id, function) in functions
        .iter()
        .enumerate()
        .filter(|(_, function)| function.test)
    {
        if !function.parameters.is_empty() || symbols.signatures[id].result != Type::Void {
            return Err(Diagnostic::new(
                "E118",
                function.span,
                "a test takes no parameters and returns no value",
            ));
        }
        tests.push(TestCase {
            entry: id,
            name: function.name.clone(),
            span: function.span,
            end_line: function.end_line,
        });
    }
    if mode == CheckMode::Tests && tests.is_empty() {
        return Err(Diagnostic::new("E118", fallback, "no tests declared"));
    }

    let checked = functions
        .iter()
        .enumerate()
        .map(|(id, function)| {
            Checker {
                symbols: &symbols,
                file: function.span.file,
                result: symbols.signatures[id].result,
                scopes: vec![HashMap::new()],
                locals: Vec::new(),
                moved: Vec::new(),
                borrowed_parameters: Vec::new(),
                active_borrows: Vec::new(),
                loop_entries: Vec::new(),
            }
            .function(function, &symbols.signatures[id])
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Program {
        records: layouts,
        functions: checked,
        entry,
        tests,
    })
}

impl<'a> Checker<'a> {
    fn unique(&self, ty: Type) -> bool {
        match ty {
            Type::Record(id) => self.symbols.records[id].unique(),
            _ => ty.unique(),
        }
    }

    fn function(
        mut self,
        function: &'a syntax::Function,
        signature: &Signature,
    ) -> Result<Function, Diagnostic> {
        let mut parameters = Vec::new();
        for (parameter, &ty) in function.parameters.iter().zip(&signature.parameters) {
            let id = self.declare(&parameter.name, parameter.span, ty, false)?;
            if parameter.borrowed {
                if function.body.is_none() {
                    return Err(Diagnostic::new(
                        "E110",
                        parameter.span,
                        "external functions cannot borrow Niron resources",
                    ));
                }
                if !self.unique(ty) {
                    return Err(Diagnostic::new(
                        "E119",
                        parameter.span,
                        "only unique collections and records containing them can be borrowed",
                    ));
                }
                self.borrowed_parameters.push(id);
            }
            parameters.push(ty);
        }
        let Some(statements) = &function.body else {
            if function.name.starts_with("niron_") {
                return Err(Diagnostic::new(
                    "E110",
                    function.span,
                    "external symbol names cannot use the reserved 'niron_' prefix",
                ));
            }
            if parameters
                .iter()
                .any(|ty| !matches!(ty, Type::Integer | Type::Float64))
                || !matches!(self.result, Type::Integer | Type::Float64 | Type::Void)
            {
                return Err(Diagnostic::new(
                    "E110",
                    function.span,
                    "external functions support Integer and Float64 parameters and results, or no result",
                ));
            }
            return Ok(Function {
                parameters,
                borrowed_parameters: Vec::new(),
                result: self.result,
                locals: Vec::new(),
                body: FunctionBody::External(function.name.clone()),
            });
        };
        let body = self.block(statements)?;
        if self.result != Type::Void && !body.returns {
            return Err(Diagnostic::new(
                "E109",
                function.span,
                format!(
                    "'{}' must return {} on every path",
                    function.name,
                    self.symbols.type_name(self.result)
                ),
            )
            .help("Add a return after the conditional or return from both branches."));
        }
        Ok(Function {
            parameters,
            borrowed_parameters: self.borrowed_parameters,
            result: self.result,
            locals: self.locals,
            body: FunctionBody::Defined(body),
        })
    }

    fn declare(
        &mut self,
        name: &'a str,
        span: Span,
        ty: Type,
        mutable: bool,
    ) -> Result<LocalId, Diagnostic> {
        let scope = self.scopes.last_mut().expect("a function has a scope");
        if let Some(previous) = scope.get(name) {
            return Err(Diagnostic::new(
                "E100",
                span,
                format!("'{name}' is already declared in this block"),
            )
            .related(previous.declaration));
        }
        let id = self.locals.len();
        self.locals.push(ty);
        self.moved.push(None);
        scope.insert(
            name,
            Local {
                id,
                ty,
                mutable,
                declaration: span,
            },
        );
        Ok(id)
    }

    fn local(&self, name: &str) -> Option<Local> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name).copied())
    }

    fn nested(&mut self, statements: &'a [syntax::Statement]) -> Result<Block, Diagnostic> {
        self.scopes.push(HashMap::new());
        let block = self.block(statements);
        self.scopes.pop();
        block
    }

    fn block(&mut self, source: &'a [syntax::Statement]) -> Result<Block, Diagnostic> {
        let mut statements = Vec::new();
        let mut returns = false;
        for statement in source {
            let (statement, exits) = self.statement(statement)?;
            if !returns {
                statements.push(statement);
                returns = exits;
            }
        }
        Ok(Block {
            statements,
            returns,
        })
    }

    fn preserve_loop_owners(&self, incoming: &[Option<Span>]) -> Result<(), Diagnostic> {
        for (before, after) in incoming.iter().zip(&self.moved) {
            if let (None, Some(span)) = (before, after) {
                return Err(Diagnostic::new(
                    "E116",
                    *span,
                    "a collection available before the loop must be restored before leaving or repeating it",
                ));
            }
        }
        Ok(())
    }

    fn record_field(&self, id: usize, name: &str, span: Span) -> Result<usize, Diagnostic> {
        let record = &self.symbols.records[id];
        record
            .fields
            .iter()
            .position(|field| field.name == name)
            .ok_or_else(|| {
                Diagnostic::new(
                    "E102",
                    span,
                    format!("record '{}' has no field '{name}'", record.name),
                )
            })
    }

    fn record_path(
        &self,
        mut ty: Type,
        fields: &[String],
        span: Span,
    ) -> Result<(Type, u64), Diagnostic> {
        let mut offset = 0;
        for name in fields {
            let Type::Record(id) = ty else {
                return Err(Diagnostic::new("E103", span, "expected a record"));
            };
            let field = &self.symbols.records[id].fields[self.record_field(id, name, span)?];
            offset += field.offset;
            ty = field.kind;
        }
        Ok((ty, offset))
    }

    fn statement(
        &mut self,
        source: &'a syntax::Statement,
    ) -> Result<(Statement, bool), Diagnostic> {
        use syntax::Statement as Parsed;
        let statement = match source {
            Parsed::Bind {
                name,
                span,
                mutable,
                value,
            } => {
                let checked = self.value(value)?;
                if self.unique(checked.ty) && !mutable {
                    return Err(buffer_error(
                        *span,
                        "use 'var' to declare a collection owner",
                    ));
                }
                let local = self.declare(name, *span, checked.ty, *mutable)?;
                if checked.ty.needs_drop() {
                    Statement::Own(local, checked)
                } else {
                    Statement::Store(local, checked)
                }
            }
            Parsed::Assign { name, span, value } => {
                let local = self.local(name).ok_or_else(|| unknown(*span, name))?;
                if !local.mutable {
                    return Err(
                        Diagnostic::new("E105", *span, format!("'{name}' is immutable"))
                            .related(local.declaration),
                    );
                }
                let value = self.expect(value, local.ty)?;
                if local.ty.needs_drop() {
                    self.moved[local.id] = None;
                    Statement::Replace(local.id, value)
                } else {
                    Statement::Store(local.id, value)
                }
            }
            Parsed::AssignField {
                name,
                fields,
                span,
                value,
            } => {
                let local = self.local(name).ok_or_else(|| unknown(*span, name))?;
                if !local.mutable {
                    return Err(
                        Diagnostic::new("E105", *span, format!("'{name}' is immutable"))
                            .related(local.declaration),
                    );
                }
                self.require_live(local, name, *span)?;
                let (ty, offset) = self.record_path(local.ty, fields, *span)?;
                let checked = self.expect(value, ty)?;
                self.require_live(local, name, *span)?;
                Statement::StoreField(local.id, offset, checked)
            }
            Parsed::Call(call) => {
                let checked = self.expression(call)?;
                if self.unique(checked.ty) {
                    return Err(buffer_error(
                        call.span,
                        "a returned collection needs an owner",
                    ));
                }
                if checked.ty == Type::FileStatus {
                    return Err(Diagnostic::new(
                        "E117",
                        call.span,
                        "handle the returned FileStatus",
                    )
                    .help("Bind the result, compare it with FileStatus.ok, or return it."));
                }
                Statement::Call(checked)
            }
            Parsed::If { condition, yes, no } => {
                let condition = self.expect(condition, Type::Boolean)?;
                let incoming = self.moved.clone();
                let yes = self.nested(yes)?;
                let yes_state = self.moved[..incoming.len()].to_vec();
                self.moved[..incoming.len()].copy_from_slice(&incoming);
                let no = no.as_ref().map(|block| self.nested(block)).transpose()?;
                let no_returns = no.as_ref().is_some_and(|block| block.returns);
                // Only fallthrough branches can affect availability after the join.
                for (state, yes_state) in self.moved.iter_mut().zip(yes_state) {
                    if !yes.returns {
                        *state = if no_returns {
                            yes_state
                        } else {
                            state.or(yes_state)
                        };
                    }
                }
                let returns = yes.returns && no_returns;
                return Ok((Statement::If { condition, yes, no }, returns));
            }
            Parsed::While { condition, body } => {
                let incoming = self.moved.clone();
                let condition = self.expect(condition, Type::Boolean)?;
                let exit = self.moved[..incoming.len()].to_vec();
                self.loop_entries.push(incoming.clone());
                let body = self.nested(body)?;
                self.loop_entries.pop();
                if !body.returns {
                    self.preserve_loop_owners(&incoming)?;
                }
                self.moved[..exit.len()].copy_from_slice(&exit);
                Statement::While { condition, body }
            }
            Parsed::For {
                name,
                span,
                start,
                end,
                body,
            } => {
                let start = self.expect(start, Type::Integer)?;
                let end = self.expect(end, Type::Integer)?;
                let incoming = self.moved.clone();
                self.scopes.push(HashMap::new());
                let local = self.declare(name, *span, Type::Integer, false)?;
                self.loop_entries.push(incoming.clone());
                let body = self.block(body)?;
                self.loop_entries.pop();
                self.scopes.pop();
                if !body.returns {
                    self.preserve_loop_owners(&incoming)?;
                }
                self.moved[..incoming.len()].copy_from_slice(&incoming);
                Statement::For {
                    local,
                    start,
                    end,
                    body,
                }
            }
            Parsed::Break(span) | Parsed::Continue(span) => {
                let incoming = self.loop_entries.last().ok_or_else(|| {
                    Diagnostic::new("E120", *span, "loop control is only allowed inside a loop")
                })?;
                self.preserve_loop_owners(incoming)?;
                let statement = if matches!(source, Parsed::Break(_)) {
                    Statement::Break
                } else {
                    Statement::Continue
                };
                return Ok((statement, true));
            }
            Parsed::Return(span, value) => {
                let value = match (self.result, value) {
                    (Type::Void, None) => None,
                    (Type::Void, Some(value)) => {
                        return Err(Diagnostic::new(
                            "E106",
                            value.span,
                            "this function returns no value",
                        ));
                    }
                    (ty, Some(value)) => Some(self.expect(value, ty)?),
                    (ty, None) => {
                        return Err(Diagnostic::new(
                            "E106",
                            *span,
                            format!(
                                "expected a return value of type {}",
                                self.symbols.type_name(ty)
                            ),
                        ));
                    }
                };
                return Ok((Statement::Return(value), true));
            }
        };
        Ok((statement, false))
    }

    fn expect(&mut self, source: &syntax::Expression, ty: Type) -> Result<Expression, Diagnostic> {
        let value = self.value(source)?;
        if value.ty != ty {
            return Err(Diagnostic::new(
                "E103",
                source.span,
                format!(
                    "expected {}, found {}",
                    self.symbols.type_name(ty),
                    self.symbols.type_name(value.ty)
                ),
            ));
        }
        Ok(value)
    }

    fn value(&mut self, source: &syntax::Expression) -> Result<Expression, Diagnostic> {
        let expression = self.expression(source)?;
        if expression.ty == Type::Void {
            return Err(Diagnostic::new(
                "E103",
                source.span,
                "expected a value, found a call that returns no value",
            ));
        }
        Ok(expression)
    }

    fn expression(&mut self, source: &syntax::Expression) -> Result<Expression, Diagnostic> {
        use syntax::Expr as Parsed;
        let (ty, kind) = match &source.kind {
            Parsed::Integer(value) => (Type::Integer, Expr::Integer(*value)),
            Parsed::Float(value) => (Type::Float64, Expr::Float(*value)),
            Parsed::Boolean(value) => (Type::Boolean, Expr::Boolean(*value)),
            Parsed::Text(value) => (Type::Text, Expr::Text(value.clone())),
            Parsed::Name(name) => {
                let local = self.local(name).ok_or_else(|| unknown(source.span, name))?;
                if self.unique(local.ty) {
                    self.require_live(local, name, source.span)?;
                    return Err(buffer_error(
                        source.span,
                        "a unique owner cannot be copied; write 'move name' to transfer it",
                    ));
                }
                (local.ty, Expr::Local(local.id))
            }
            Parsed::Move(name) => {
                let local = self.local(name).ok_or_else(|| unknown(source.span, name))?;
                if !self.unique(local.ty) {
                    return Err(buffer_error(
                        source.span,
                        "'move' requires a unique collection or record owner",
                    ));
                }
                self.require_live(local, name, source.span)?;
                if self.borrowed_parameters.contains(&local.id) {
                    return Err(Diagnostic::new(
                        "E119",
                        source.span,
                        "a borrowed parameter cannot be moved or returned as an owner",
                    )
                    .related(local.declaration));
                }
                self.moved[local.id] = Some(source.span);
                (local.ty, Expr::Move(local.id))
            }
            Parsed::Borrow(_) => {
                return Err(Diagnostic::new(
                    "E119",
                    source.span,
                    "'borrow name' is only allowed as a borrowed function argument",
                ));
            }
            Parsed::Call(name, values) => return self.call(name, values, source.span),
            Parsed::QualifiedValue(namespace, fields) => {
                if let Some(local) = self.local(namespace)
                    && matches!(local.ty, Type::Record(_))
                {
                    self.require_live(local, namespace, source.span)?;
                    let (ty, offset) = self.record_path(local.ty, fields, source.span)?;
                    if self.unique(ty) {
                        return Err(buffer_error(
                            source.span,
                            "unique fields cannot be copied or moved separately; move the whole record",
                        ));
                    }
                    return Ok(Expression {
                        ty,
                        kind: Expr::RecordField(local.id, offset),
                    });
                }
                if fields.len() != 1 {
                    return Err(unknown(
                        source.span,
                        &format!("{namespace}.{}", fields.join(".")),
                    ));
                }
                let name = &fields[0];
                let status = match (namespace.as_str(), name.as_str()) {
                    ("FileStatus", "ok") => FileStatus::Ok,
                    ("FileStatus", "not_found") => FileStatus::NotFound,
                    ("FileStatus", "permission_denied") => FileStatus::PermissionDenied,
                    ("FileStatus", "invalid_path") => FileStatus::InvalidPath,
                    ("FileStatus", "io_error") => FileStatus::IoError,
                    _ => return Err(unknown(source.span, &format!("{namespace}.{name}"))),
                };
                (Type::FileStatus, Expr::FileStatus(status))
            }
            Parsed::QualifiedCall(alias, name, values) => {
                if let Some(id) =
                    self.symbols
                        .record_names
                        .member(self.file, alias, name, source.span)?
                {
                    return self.construct_record(id, values, source.span);
                }
                let id = self
                    .symbols
                    .resolve_member(self.file, alias, name, source.span)?;
                return self.call_function(id, &format!("{alias}.{name}"), values, source.span);
            }
            Parsed::Negate(value) => {
                let operand = self.value(value)?;
                if !matches!(operand.ty, Type::Integer | Type::Float64) {
                    return Err(Diagnostic::new(
                        "E103",
                        value.span,
                        "negation requires Integer or Float64",
                    ));
                }
                (operand.ty, Expr::Negate(Box::new(operand)))
            }
            Parsed::Binary(operator, left, right) => {
                let lhs = self.value(left)?;
                let comparison = matches!(
                    operator,
                    Operator::Eq
                        | Operator::Ne
                        | Operator::Lt
                        | Operator::Le
                        | Operator::Gt
                        | Operator::Ge
                );
                let valid = match (lhs.ty, operator) {
                    (Type::Integer, _) => true,
                    (Type::Float64, Operator::Rem) => false,
                    (Type::Float64, _) => true,
                    (Type::Text, Operator::Add | Operator::Eq | Operator::Ne) => true,
                    (Type::Boolean | Type::FileStatus, Operator::Eq | Operator::Ne) => true,
                    _ => false,
                };
                if !valid {
                    if self.unique(lhs.ty) {
                        return Err(buffer_error(
                            left.span,
                            "unique collections do not support operators",
                        ));
                    }
                    return Err(Diagnostic::new(
                        "E103",
                        left.span,
                        format!("this operator does not accept {}", lhs.ty.name()),
                    ));
                }
                let rhs = self.expect(right, lhs.ty)?;
                let ty = if comparison { Type::Boolean } else { lhs.ty };
                (ty, Expr::Binary(*operator, Box::new(lhs), Box::new(rhs)))
            }
        };
        Ok(Expression { ty, kind })
    }

    fn buffer_owner(&self, name: &str, span: Span) -> Result<Local, Diagnostic> {
        let local = self.local(name).ok_or_else(|| unknown(span, name))?;
        if local.ty != Type::Buffer {
            return Err(buffer_error(span, "expected a local Buffer owner"));
        }
        self.require_live(local, name, span)?;
        Ok(local)
    }

    fn require_live(&self, local: Local, name: &str, span: Span) -> Result<(), Diagnostic> {
        if let Some((_, borrowed)) = self.active_borrows.iter().find(|(id, _)| *id == local.id) {
            return Err(Diagnostic::new(
                "E119",
                span,
                format!("'{name}' is already exclusively borrowed by an earlier argument"),
            )
            .related(*borrowed));
        }
        if let Some(moved) = self.moved[local.id] {
            return Err(Diagnostic::new(
                "E116",
                span,
                format!(
                    "{} '{name}' is unavailable on at least one path",
                    local.ty.name()
                ),
            )
            .related(moved));
        }
        Ok(())
    }

    fn buffer_call(
        &mut self,
        name: &str,
        values: &[syntax::Expression],
        span: Span,
    ) -> Result<Expression, Diagnostic> {
        let arity = if name == "buffer_push" { 2 } else { 1 };
        if values.len() != arity {
            return Err(Diagnostic::new(
                "E104",
                span,
                format!("'{name}' expects {arity} arguments, found {}", values.len()),
            ));
        }
        let source = &values[0];
        let syntax::Expr::Name(owner) = &source.kind else {
            return Err(buffer_error(source.span, "expected a local buffer name"));
        };
        let local = self.buffer_owner(owner, source.span)?;
        let (ty, kind) = match name {
            "buffer_push" => {
                let byte = self.expect(&values[1], Type::Integer)?;
                self.require_live(local, owner, source.span)?;
                (Type::Void, Expr::BufferPush(local.id, Box::new(byte)))
            }
            "buffer_pop" => (Type::Integer, Expr::BufferPop(local.id)),
            "buffer_empty" => (Type::Boolean, Expr::BufferEmpty(local.id)),
            _ => unreachable!("only buffer operations reach this method"),
        };
        Ok(Expression { ty, kind })
    }

    fn file_call(
        &mut self,
        name: &str,
        operation: FileOperation,
        values: &[syntax::Expression],
        span: Span,
    ) -> Result<Expression, Diagnostic> {
        let [path, buffer] = values else {
            return Err(Diagnostic::new(
                "E104",
                span,
                format!("'{name}' expects 2 arguments, found {}", values.len()),
            ));
        };
        let path = self.expect(path, Type::Text)?;
        let syntax::Expr::Name(owner) = &buffer.kind else {
            return Err(buffer_error(buffer.span, "expected a local Buffer owner"));
        };
        let local = self.buffer_owner(owner, buffer.span)?;
        Ok(Expression {
            ty: Type::FileStatus,
            kind: Expr::File(operation, Box::new(path), local.id),
        })
    }

    fn list_call(
        &mut self,
        name: &str,
        values: &[syntax::Expression],
        span: Span,
    ) -> Result<Expression, Diagnostic> {
        let (operation, arity, ty) = match name {
            "list_push" => (ListOperation::Push, 2, Type::Void),
            "list_pop" => (ListOperation::Pop, 1, Type::Integer),
            "list_get" => (ListOperation::Get, 2, Type::Integer),
            "list_set" => (ListOperation::Set, 3, Type::Void),
            _ => unreachable!("only list operations reach this method"),
        };
        Self::arity(name, values, arity, span)?;
        let syntax::Expr::Name(owner) = &values[0].kind else {
            return Err(buffer_error(
                values[0].span,
                "expected a local IntList owner",
            ));
        };
        let local = self
            .local(owner)
            .ok_or_else(|| unknown(values[0].span, owner))?;
        if local.ty != Type::IntList {
            return Err(buffer_error(
                values[0].span,
                "expected a local IntList owner",
            ));
        }
        self.require_live(local, owner, values[0].span)?;
        let arguments = values[1..]
            .iter()
            .map(|value| self.expect(value, Type::Integer))
            .collect::<Result<_, _>>()?;
        self.require_live(local, owner, values[0].span)?;
        Ok(Expression {
            ty,
            kind: Expr::List(operation, local.id, arguments),
        })
    }

    fn arity(
        name: &str,
        values: &[syntax::Expression],
        expected: usize,
        span: Span,
    ) -> Result<(), Diagnostic> {
        if values.len() != expected {
            return Err(Diagnostic::new(
                "E104",
                span,
                format!(
                    "'{name}' expects {expected} arguments, found {}",
                    values.len()
                ),
            ));
        }
        Ok(())
    }

    fn length(&mut self, name: &str, value: &syntax::Expression) -> Result<Expression, Diagnostic> {
        let (kind, argument) = if name == "text_bytes" {
            (LengthKind::TextBytes, self.expect(value, Type::Text)?)
        } else if let syntax::Expr::Name(owner) = &value.kind
            && let Some(local) = self.local(owner)
            && local.ty.unique()
        {
            self.require_live(local, owner, value.span)?;
            let kind = if local.ty == Type::Buffer {
                LengthKind::Buffer
            } else {
                LengthKind::IntList
            };
            (
                kind,
                Expression {
                    ty: local.ty,
                    kind: Expr::Borrow(local.id),
                },
            )
        } else {
            (LengthKind::Text, self.expect(value, Type::Text)?)
        };
        Ok(Expression {
            ty: Type::Integer,
            kind: Expr::Length(kind, Box::new(argument)),
        })
    }

    fn call(
        &mut self,
        name: &str,
        values: &[syntax::Expression],
        span: Span,
    ) -> Result<Expression, Diagnostic> {
        if let Some(local) = self.local(name) {
            return Err(Diagnostic::new(
                "E104",
                span,
                format!("local binding '{name}' is not callable"),
            )
            .related(local.declaration));
        }
        if name == "buffer" || name == "int_list" {
            Self::arity(name, values, 0, span)?;
            let (ty, kind) = if name == "buffer" {
                (Type::Buffer, Expr::NewBuffer)
            } else {
                (Type::IntList, Expr::NewList)
            };
            return Ok(Expression { ty, kind });
        }
        if matches!(name, "list_push" | "list_pop" | "list_get" | "list_set") {
            return self.list_call(name, values, span);
        }
        if matches!(name, "length" | "len" | "text_bytes") {
            Self::arity(name, values, 1, span)?;
            return self.length(name, &values[0]);
        }
        if matches!(name, "to_float64" | "to_integer" | "to_int") {
            Self::arity(name, values, 1, span)?;
            let (input, output) = if name == "to_float64" {
                (Type::Integer, Type::Float64)
            } else {
                (Type::Float64, Type::Integer)
            };
            let argument = self.expect(&values[0], input)?;
            return Ok(Expression {
                ty: output,
                kind: Expr::Convert(Box::new(argument)),
            });
        }
        if name == "assert" {
            Self::arity(name, values, 1, span)?;
            let value = self.expect(&values[0], Type::Boolean)?;
            return Ok(Expression {
                ty: Type::Void,
                kind: Expr::Assert(Box::new(value)),
            });
        }
        if matches!(name, "buffer_push" | "buffer_pop" | "buffer_empty") {
            return self.buffer_call(name, values, span);
        }
        if name == "file_read" {
            return self.file_call(name, FileOperation::Read, values, span);
        }
        if name == "file_write" {
            return self.file_call(name, FileOperation::Write, values, span);
        }
        if builtin(name) {
            if values.len() != 1 {
                return Err(Diagnostic::new(
                    "E104",
                    span,
                    format!(
                        "'{name}' calls 'print', which expects 1 argument, found {}",
                        values.len()
                    ),
                ));
            }
            let value = self.value(&values[0])?;
            if self.unique(value.ty) {
                return Err(buffer_error(
                    values[0].span,
                    "a collection owner cannot be printed",
                ));
            }
            if matches!(value.ty, Type::Record(_)) {
                return Err(Diagnostic::new(
                    "E103",
                    values[0].span,
                    "print record fields individually",
                ));
            }
            return Ok(Expression {
                ty: Type::Void,
                kind: Expr::Print(Box::new(value)),
            });
        }
        if let Some(id) = self.symbols.record_names.local(self.file, name) {
            return self.construct_record(id, values, span);
        }
        let id = self
            .symbols
            .resolve(self.file, name)
            .ok_or_else(|| unknown(span, name))?;
        self.call_function(id, name, values, span)
    }

    fn construct_record(
        &mut self,
        id: usize,
        values: &[syntax::Expression],
        span: Span,
    ) -> Result<Expression, Diagnostic> {
        let record = &self.symbols.records[id];
        Self::arity(&record.name, values, record.fields.len(), span)?;
        let fields = values
            .iter()
            .zip(&record.fields)
            .map(|(value, field)| self.expect(value, field.kind))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Expression {
            ty: Type::Record(id),
            kind: Expr::RecordNew(id, fields),
        })
    }

    fn call_function(
        &mut self,
        id: FunctionId,
        name: &str,
        values: &[syntax::Expression],
        span: Span,
    ) -> Result<Expression, Diagnostic> {
        let definition = self.symbols.definitions[id];
        let signature = &self.symbols.signatures[id];
        if definition.test {
            return Err(
                Diagnostic::new("E118", span, "tests are run with 'niron test'")
                    .related(definition.span),
            );
        }
        if values.len() != definition.parameters.len() {
            return Err(Diagnostic::new(
                "E104",
                span,
                format!(
                    "'{name}' expects {} arguments, found {}",
                    definition.parameters.len(),
                    values.len()
                ),
            )
            .related(definition.span));
        }
        let scope = self.active_borrows.len();
        let mut arguments = Vec::with_capacity(values.len());
        for ((value, parameter), &ty) in values
            .iter()
            .zip(&definition.parameters)
            .zip(&signature.parameters)
        {
            if parameter.borrowed {
                let (owner, fields) = match &value.kind {
                    syntax::Expr::Borrow(owner) | syntax::Expr::Name(owner) => (owner, None),
                    syntax::Expr::QualifiedValue(owner, fields) => (owner, Some(fields)),
                    _ => {
                        return Err(Diagnostic::new(
                            "E119",
                            value.span,
                            "a borrowed parameter requires an existing collection owner",
                        )
                        .related(parameter.span)
                        .help("Pass an owner or a collection field; do not move it."));
                    }
                };
                let local = self
                    .local(owner)
                    .ok_or_else(|| unknown(value.span, owner))?;
                let (actual, kind) = if let Some(fields) = fields {
                    let (actual, offset) = self.record_path(local.ty, fields, value.span)?;
                    (actual, Expr::BorrowField(local.id, offset))
                } else {
                    (local.ty, Expr::Borrow(local.id))
                };
                if actual != ty {
                    return Err(Diagnostic::new(
                        "E103",
                        value.span,
                        format!(
                            "expected {}, found {}",
                            self.symbols.type_name(ty),
                            self.symbols.type_name(actual)
                        ),
                    )
                    .related(parameter.span));
                }
                self.require_live(local, owner, value.span)?;
                self.active_borrows.push((local.id, value.span));
                arguments.push(Expression { ty: actual, kind });
            } else {
                arguments.push(self.expect(value, ty)?);
            }
        }
        self.active_borrows.truncate(scope);
        Ok(Expression {
            ty: signature.result,
            kind: Expr::Call(id, arguments),
        })
    }
}

fn unknown(span: Span, name: &str) -> Diagnostic {
    Diagnostic::new("E102", span, format!("unknown name '{name}'"))
}

fn buffer_error(span: Span, message: &str) -> Diagnostic {
    Diagnostic::new("E111", span, message)
        .help("Access the collection through its operations or move the owner explicitly.")
}
