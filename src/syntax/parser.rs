use crate::diagnostic::{Diagnostic, Span};

use super::alias::Alias;
use super::lexer::{Kind, Line, Token, at, lex};
use super::{
    Expr, Expression, Field, Function, Import, Operator, Parameter, Record, Statement, Type,
    TypeRef, Unit,
};

pub(super) fn reserved(word: &str) -> bool {
    matches!(
        word,
        "function"
            | "fn"
            | "let"
            | "variable"
            | "var"
            | "if"
            | "else"
            | "while"
            | "for"
            | "break"
            | "continue"
            | "struct"
            | "return"
            | "returns"
            | "true"
            | "false"
            | "Integer"
            | "Boolean"
            | "Text"
    )
}

struct Tokens<'a> {
    line: &'a Line,
    next: usize,
}

impl<'a> Tokens<'a> {
    fn new(line: &'a Line) -> Self {
        Self { line, next: 0 }
    }
    fn peek(&self) -> Option<&Kind> {
        self.line.tokens.get(self.next).map(|token| &token.kind)
    }
    fn span(&self) -> Span {
        self.line
            .tokens
            .get(self.next)
            .map_or(self.line.end, |token| token.span)
    }
    fn take(&mut self) -> Option<Token> {
        let token = self.line.tokens.get(self.next)?.clone();
        self.next += 1;
        Some(token)
    }

    fn accept(&mut self, kind: &Kind) -> bool {
        if self.peek() == Some(kind) {
            self.next += 1;
            return true;
        }
        false
    }

    fn word(&mut self, word: &str) -> bool {
        if matches!(self.peek(), Some(Kind::Word(current)) if current == word) {
            self.line.tokens[self.next].alias.set(Alias::keyword(word));
            self.next += 1;
            return true;
        }
        false
    }

    fn expected(&self, message: impl Into<String>) -> Diagnostic {
        Diagnostic::new("E003", self.span(), message)
    }

    fn required(&mut self, kind: Kind, message: &str) -> Result<(), Diagnostic> {
        if self.accept(&kind) {
            Ok(())
        } else {
            Err(self.expected(message))
        }
    }

    fn identifier(&mut self) -> Result<(String, Span), Diagnostic> {
        if let Some(Kind::Word(name)) = self.peek()
            && !reserved(name)
        {
            let identifier = (name.clone(), self.span());
            self.next += 1;
            return Ok(identifier);
        }
        Err(self.expected("expected an identifier"))
    }

    fn ty(&mut self) -> Result<Type, Diagnostic> {
        if let Some(Kind::Word(name)) = self.peek()
            && let Some(ty) = Type::from_name(name)
        {
            self.line.tokens[self.next]
                .alias
                .set(Alias::type_name(name));
            self.next += 1;
            return Ok(ty);
        }
        Err(self.expected(
            "expected Integer (Int), Boolean (Bool), Text, Buffer, IntList, Float64 or FileStatus",
        ))
    }

    fn type_ref(&mut self) -> Result<TypeRef, Diagnostic> {
        let qualified = self
            .line
            .tokens
            .get(self.next + 1)
            .is_some_and(|token| token.kind == Kind::Dot);
        if !qualified
            && matches!(self.peek(), Some(Kind::Word(name)) if Type::from_name(name).is_some())
        {
            return Ok(TypeRef::Builtin(self.ty()?));
        }
        let (name, span) = self.identifier()?;
        if let Some(member) = self.member()? {
            Ok(TypeRef::Qualified(name, member, self.cover(span)))
        } else {
            Ok(TypeRef::Named(name, span))
        }
    }

    fn finish(&self) -> Result<(), Diagnostic> {
        if self.peek().is_none() {
            Ok(())
        } else {
            Err(self.expected("expected the end of the line"))
        }
    }

    fn arguments(&mut self) -> Result<Vec<Expression>, Diagnostic> {
        let mut arguments = Vec::new();
        if !self.accept(&Kind::Close) {
            loop {
                arguments.push(self.expression(1)?);
                if self.accept(&Kind::Close) {
                    break;
                }
                self.required(Kind::Comma, "expected ',' or ')' after the argument")?;
            }
        }
        Ok(arguments)
    }

    fn member(&mut self) -> Result<Option<String>, Diagnostic> {
        if self.accept(&Kind::Dot) {
            Ok(Some(self.identifier()?.0))
        } else {
            Ok(None)
        }
    }

    fn field_path(&mut self, first: String) -> Result<Vec<String>, Diagnostic> {
        let mut fields = vec![first];
        while let Some(field) = self.member()? {
            fields.push(field);
        }
        Ok(fields)
    }

    fn call(&mut self, name: String, member: Option<String>) -> Result<Expr, Diagnostic> {
        if member.is_none() {
            // The unqualified name is immediately before the consumed opening parenthesis.
            self.line.tokens[self.next - 2]
                .alias
                .set(Alias::builtin(&name));
        }
        let arguments = self.arguments()?;
        Ok(match member {
            Some(member) => Expr::QualifiedCall(name, member, arguments),
            None => Expr::Call(name, arguments),
        })
    }

    fn expression(&mut self, minimum: u8) -> Result<Expression, Diagnostic> {
        let start = self.span();
        let token = self
            .take()
            .ok_or_else(|| self.expected("expected an expression"))?;
        let kind = match token.kind {
            Kind::Number(value) => {
                Expr::Integer(i64::try_from(value).map_err(|_| {
                    Diagnostic::new("E005", start, "integer literal is out of range")
                })?)
            }
            Kind::Float(bits) => Expr::Float(f64::from_bits(bits)),
            Kind::Text(value) => Expr::Text(value),
            Kind::Word(word) if word == "true" || word == "false" => Expr::Boolean(word == "true"),
            Kind::Word(word) if word == "move" && matches!(self.peek(), Some(Kind::Word(_))) => {
                Expr::Move(self.identifier()?.0)
            }
            Kind::Word(word) if word == "borrow" && matches!(self.peek(), Some(Kind::Word(_))) => {
                let (name, _) = self.identifier()?;
                let fields = self
                    .member()?
                    .map(|first| self.field_path(first))
                    .transpose()?
                    .unwrap_or_default();
                Expr::Borrow(name, fields)
            }
            Kind::Word(name) if !reserved(&name) => {
                let member = self.member()?;
                if self.accept(&Kind::Open) {
                    self.call(name, member)?
                } else if let Some(member) = member {
                    let fields = self.field_path(member)?;
                    Expr::QualifiedValue(name, fields)
                } else {
                    Expr::Name(name)
                }
            }
            Kind::Open => {
                let inner = self.expression(1)?;
                self.required(Kind::Close, "expected ')' after the expression")?;
                inner.kind
            }
            Kind::Op(Operator::Sub) => {
                if matches!(self.peek(), Some(Kind::Number(n)) if *n == 1_u64 << 63) {
                    self.take();
                    Expr::Integer(i64::MIN)
                } else {
                    Expr::Negate(Box::new(self.expression(Operator::Neg.precedence())?))
                }
            }
            _ => return Err(Diagnostic::new("E003", start, "expected an expression")),
        };
        let mut expression = Expression {
            span: self.cover(start),
            kind,
        };
        while let Some(Kind::Op(operator)) = self.peek() {
            let operator = *operator;
            if operator.precedence() < minimum {
                break;
            }
            self.take();
            let right = self.expression(operator.precedence() + 1)?;
            expression = Expression {
                span: self.cover(start),
                kind: Expr::Binary(operator, Box::new(expression), Box::new(right)),
            };
        }
        Ok(expression)
    }

    fn cover(&self, start: Span) -> Span {
        Span {
            end_column: self.line.tokens[self.next - 1].span.end_column,
            ..start
        }
    }
}

struct Parser<'a> {
    lines: &'a [Line],
    next: usize,
}

impl Parser<'_> {
    fn take_line(&mut self) -> &Line {
        let line = &self.lines[self.next];
        self.next += 1;
        line
    }

    fn block(&mut self, indent: usize, header: Span) -> Result<Vec<Statement>, Diagnostic> {
        let Some(first) = self.lines.get(self.next) else {
            return Err(Diagnostic::new(
                "E001",
                header,
                "expected an indented block",
            ));
        };
        check_indent(first, indent)?;
        let mut statements = Vec::new();
        while let Some(line) = self.lines.get(self.next) {
            if line.indent < indent {
                break;
            }
            check_indent(line, indent)?;
            statements.push(self.statement(indent)?);
        }
        Ok(statements)
    }

    fn statement(&mut self, indent: usize) -> Result<Statement, Diagnostic> {
        let mut tokens = Tokens::new(self.take_line());
        let header = tokens.span();
        if tokens.word("if") {
            let condition = tokens.expression(1)?;
            tokens.finish()?;
            let yes = self.block(indent + 4, header)?;
            let no = if let Some(line) = self.lines.get(self.next)
                && line.indent == indent
                && Tokens::new(line).word("else")
            {
                let mut tokens = Tokens::new(self.take_line());
                let header = tokens.span();
                tokens.word("else");
                tokens.finish()?;
                Some(self.block(indent + 4, header)?)
            } else {
                None
            };
            return Ok(Statement::If { condition, yes, no });
        }
        if tokens.word("while") {
            let condition = tokens.expression(1)?;
            tokens.finish()?;
            let body = self.block(indent + 4, header)?;
            return Ok(Statement::While { condition, body });
        }
        if tokens.word("for") {
            let (name, span) = tokens.identifier()?;
            if !tokens.word("from") {
                return Err(tokens.expected("expected 'from' before the range start"));
            }
            let start = tokens.expression(1)?;
            if !tokens.word("to") {
                return Err(tokens.expected("expected 'to' before the exclusive range end"));
            }
            let end = tokens.expression(1)?;
            tokens.finish()?;
            let body = self.block(indent + 4, header)?;
            return Ok(Statement::For {
                name,
                span,
                start,
                end,
                body,
            });
        }
        let statement = if tokens.word("break") {
            Statement::Break(header)
        } else if tokens.word("continue") {
            Statement::Continue(header)
        } else if tokens.word("return") {
            let value = tokens
                .peek()
                .is_some()
                .then(|| tokens.expression(1))
                .transpose()?;
            Statement::Return(header, value)
        } else {
            let immutable = tokens.word("let");
            let mutable = !immutable && (tokens.word("variable") || tokens.word("var"));
            if immutable || mutable {
                let (name, span) = tokens.identifier()?;
                tokens.required(Kind::Assign, "expected '=' and an initial value")?;
                Statement::Bind {
                    name,
                    span,
                    mutable,
                    value: tokens.expression(1)?,
                }
            } else {
                let (name, span) = tokens.identifier()?;
                if tokens.accept(&Kind::Assign) {
                    Statement::Assign {
                        name,
                        span,
                        value: tokens.expression(1)?,
                    }
                } else {
                    let member = tokens.member()?;
                    if let Some(first) = &member
                        && tokens.peek() != Some(&Kind::Open)
                    {
                        let fields = tokens.field_path(first.clone())?;
                        tokens.required(Kind::Assign, "expected '=' after the field path")?;
                        Statement::AssignField {
                            name,
                            fields,
                            span,
                            value: tokens.expression(1)?,
                        }
                    } else {
                        tokens.required(
                            Kind::Open,
                            "expected '(' for a function call or '=' for assignment",
                        )?;
                        let kind = tokens.call(name, member)?;
                        Statement::Call(Expression {
                            span: tokens.cover(span),
                            kind,
                        })
                    }
                }
            }
        };
        tokens.finish()?;
        Ok(statement)
    }

    fn import(&mut self) -> Result<Import, Diagnostic> {
        let line = self.take_line();
        check_indent(line, 0)?;
        let mut tokens = Tokens::new(line);
        tokens.word("import");
        let path_span = tokens.span();
        let Some(Token {
            kind: Kind::Text(path),
            ..
        }) = tokens.take()
        else {
            return Err(Diagnostic::new(
                "E003",
                path_span,
                "expected a quoted import path",
            ));
        };
        if !tokens.word("as") {
            return Err(tokens.expected("expected 'as' and a module alias"));
        }
        let (alias, alias_span) = tokens.identifier()?;
        tokens.finish()?;
        Ok(Import {
            path,
            path_span,
            alias,
            alias_span,
        })
    }

    fn record(&mut self) -> Result<Record, Diagnostic> {
        let line = self.take_line();
        check_indent(line, 0)?;
        let mut tokens = Tokens::new(line);
        let public = tokens.word("public") || tokens.word("pub");
        tokens.word("struct");
        let (name, span) = tokens.identifier()?;
        tokens.finish()?;
        let Some(first) = self.lines.get(self.next) else {
            return Err(Diagnostic::new("E001", span, "expected record fields"));
        };
        check_indent(first, 4)?;
        let mut fields = Vec::new();
        while let Some(line) = self.lines.get(self.next) {
            if line.indent == 0 {
                break;
            }
            check_indent(line, 4)?;
            let mut tokens = Tokens::new(self.take_line());
            let (name, span) = tokens.identifier()?;
            let ty = tokens.type_ref()?;
            tokens.finish()?;
            fields.push(Field { name, span, ty });
        }
        Ok(Record {
            public,
            name,
            span,
            fields,
        })
    }

    fn function(&mut self) -> Result<Function, Diagnostic> {
        let line = self.take_line();
        check_indent(line, 0)?;
        let mut tokens = Tokens::new(line);
        let test = tokens.word("test");
        let public = !test && (tokens.word("public") || tokens.word("pub"));
        let external = !test && tokens.word("extern");
        if !test && !tokens.word("function") && !tokens.word("fn") {
            return Err(tokens.expected("expected a function declaration"));
        }
        let (name, span) = tokens.identifier()?;
        let mut parameters = Vec::new();
        if tokens.accept(&Kind::Open) {
            if tokens.peek() == Some(&Kind::Close) {
                return Err(tokens.expected("omit parentheses on a zero-parameter declaration"));
            }
            loop {
                let (name, span) = tokens.identifier()?;
                let borrowed = tokens.word("borrow");
                let ty = tokens.type_ref()?;
                parameters.push(Parameter {
                    name,
                    span,
                    ty,
                    borrowed,
                });
                if tokens.accept(&Kind::Close) {
                    break;
                }
                tokens.required(Kind::Comma, "expected ',' or ')' after the parameter")?;
            }
        }
        let result = if tokens.word("returns") {
            tokens.type_ref()?
        } else {
            TypeRef::Builtin(Type::Void)
        };
        tokens.finish()?;
        let body = if external {
            None
        } else {
            Some(self.block(4, span)?)
        };
        Ok(Function {
            public,
            test,
            name,
            span,
            end_line: self.lines[self.next - 1].end.line,
            parameters,
            result,
            body,
        })
    }
}

fn check_indent(line: &Line, expected: usize) -> Result<(), Diagnostic> {
    if line.indent == expected {
        return Ok(());
    }
    Err(Diagnostic::new(
        "E001",
        at(line.end.file, line.end.line, 0, line.indent.max(1)),
        format!(
            "expected {expected} spaces of indentation, found {}",
            line.indent
        ),
    ))
}

pub(super) fn parse_lines(lines: &[Line]) -> Result<Unit, Diagnostic> {
    let mut parser = Parser { lines, next: 0 };
    let mut imports = Vec::new();
    let mut functions = Vec::new();
    let mut records = Vec::new();
    while let Some(line) = parser.lines.get(parser.next) {
        let mut header = Tokens::new(line);
        if header.word("import") {
            imports.push(parser.import()?);
        } else {
            let _ = header.word("public") || header.word("pub");
            if header.word("struct") {
                records.push(parser.record()?);
            } else {
                functions.push(parser.function()?);
            }
        }
    }
    Ok(Unit {
        imports,
        functions,
        records,
    })
}

pub fn parse(file: usize, source: &str) -> Result<Unit, Diagnostic> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    parse_lines(&lex(file, source)?)
}
