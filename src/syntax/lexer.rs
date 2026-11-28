use std::cell::Cell;

use crate::diagnostic::{Diagnostic, Span};

use super::Operator;
use super::alias::Alias;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Word(String),
    Number(u64),
    Float(u64),
    Text(String),
    Op(Operator),
    Assign,
    Open,
    Close,
    Comma,
    Dot,
}

#[derive(Clone)]
pub(super) struct Token {
    pub(super) kind: Kind,
    pub(super) span: Span,
    pub(super) alias: Cell<Option<Alias>>,
}

pub(super) struct Line {
    pub(super) indent: usize,
    pub(super) tokens: Vec<Token>,
    pub(super) end: Span,
}

pub(super) fn at(file: usize, line: usize, start: usize, end: usize) -> Span {
    Span {
        file,
        line,
        column: start + 1,
        end_column: end + 1,
    }
}

fn lex_line(file: usize, number: usize, source: &str) -> Result<Option<Line>, Diagnostic> {
    let content = source.trim_start_matches([' ', '\t']);
    if content.is_empty() || content.starts_with('#') {
        return Ok(None);
    }
    let chars: Vec<char> = source.chars().collect();
    let indent = chars.iter().take_while(|c| **c == ' ').count();
    let mut tokens = Vec::new();
    let mut cursor = indent;
    while let Some(&ch) = chars.get(cursor) {
        let start = cursor;
        cursor += 1;
        let kind = match ch {
            ' ' => continue,
            '#' => break,
            '\t' => {
                return Err(Diagnostic::new(
                    "E001",
                    at(file, number, start, cursor),
                    "tabs are not allowed",
                )
                .help("Use spaces and indent each block by four spaces."));
            }
            'a'..='z' | 'A'..='Z' | '_' => {
                while chars
                    .get(cursor)
                    .is_some_and(|ch| ch.is_ascii_alphanumeric() || *ch == '_')
                {
                    cursor += 1;
                }
                Kind::Word(chars[start..cursor].iter().collect())
            }
            '0'..='9' => {
                while chars.get(cursor).is_some_and(char::is_ascii_digit) {
                    cursor += 1;
                }
                if chars.get(cursor) == Some(&'.')
                    && chars.get(cursor + 1).is_some_and(char::is_ascii_digit)
                {
                    cursor += 1;
                    while chars.get(cursor).is_some_and(char::is_ascii_digit) {
                        cursor += 1;
                    }
                    let spelling: String = chars[start..cursor].iter().collect();
                    let value = spelling
                        .parse::<f64>()
                        .ok()
                        .filter(|value| value.is_finite())
                        .ok_or_else(|| {
                            Diagnostic::new(
                                "E005",
                                at(file, number, start, cursor),
                                "Float64 literal is out of range",
                            )
                        })?;
                    tokens.push(Token {
                        kind: Kind::Float(value.to_bits()),
                        span: at(file, number, start, cursor),
                        alias: Cell::new(None),
                    });
                    continue;
                }
                let digits: String = chars[start..cursor].iter().collect();
                Kind::Number(digits.parse().map_err(|_| {
                    Diagnostic::new(
                        "E005",
                        at(file, number, start, cursor),
                        "integer literal is out of range",
                    )
                })?)
            }
            '"' => {
                let mut value = String::new();
                loop {
                    match chars.get(cursor) {
                        Some('"') => {
                            cursor += 1;
                            break;
                        }
                        Some('\\') => {
                            let escaped = match chars.get(cursor + 1) {
                                Some('n') => '\n',
                                Some('r') => '\r',
                                Some('t') => '\t',
                                Some('0') => '\0',
                                Some('"') => '"',
                                Some('\\') => '\\',
                                _ => {
                                    return Err(Diagnostic::new(
                                        "E004",
                                        at(file, number, cursor, (cursor + 2).min(chars.len())),
                                        "invalid text escape",
                                    ));
                                }
                            };
                            value.push(escaped);
                            cursor += 2;
                        }
                        Some(ch) => {
                            value.push(*ch);
                            cursor += 1;
                        }
                        None => {
                            return Err(Diagnostic::new(
                                "E004",
                                at(file, number, start, cursor),
                                "unterminated text literal",
                            ));
                        }
                    }
                }
                Kind::Text(value)
            }
            '(' => Kind::Open,
            ')' => Kind::Close,
            ',' => Kind::Comma,
            '.' => Kind::Dot,
            '+' => Kind::Op(Operator::Add),
            '-' => Kind::Op(Operator::Sub),
            '*' => Kind::Op(Operator::Mul),
            '/' => Kind::Op(Operator::Div),
            '%' => Kind::Op(Operator::Rem),
            '=' | '!' | '<' | '>' if chars.get(cursor) == Some(&'=') => {
                cursor += 1;
                Kind::Op(match ch {
                    '=' => Operator::Eq,
                    '!' => Operator::Ne,
                    '<' => Operator::Le,
                    _ => Operator::Ge,
                })
            }
            '=' => Kind::Assign,
            '<' => Kind::Op(Operator::Lt),
            '>' => Kind::Op(Operator::Gt),
            _ => {
                return Err(Diagnostic::new(
                    "E002",
                    at(file, number, start, cursor),
                    format!("unexpected character {ch:?}"),
                ));
            }
        };
        tokens.push(Token {
            kind,
            span: at(file, number, start, cursor),
            alias: Cell::new(None),
        });
    }
    let end = tokens
        .last()
        .map_or(at(file, number, indent, indent), |token| {
            let column = token.span.end_column;
            Span {
                file,
                line: number,
                column,
                end_column: column,
            }
        });
    Ok((!tokens.is_empty()).then_some(Line {
        indent,
        tokens,
        end,
    }))
}

pub(super) fn lex(file: usize, source: &str) -> Result<Vec<Line>, Diagnostic> {
    let mut lines = Vec::new();
    for (index, line) in source.lines().enumerate() {
        if let Some(line) = lex_line(file, index + 1, line)? {
            lines.push(line);
        }
    }
    Ok(lines)
}
