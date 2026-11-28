use crate::diagnostic::Diagnostic;

use super::lexer::{Kind, Line, lex};
use super::parser::{parse_lines, reserved};
use super::{AliasStyle, Operator};

pub fn format(source: &str, style: AliasStyle) -> Result<String, Diagnostic> {
    let without_bom = source.strip_prefix('\u{feff}').unwrap_or(source);
    let lines = lex(0, without_bom)?;
    parse_lines(&lines)?;
    let mut code_lines = lines.iter().peekable();
    let mut formatted = String::with_capacity(source.len());
    if source.len() != without_bom.len() {
        formatted.push('\u{feff}');
    }

    for (index, raw) in without_bom.split_inclusive('\n').enumerate() {
        let (content, ending) = if let Some(content) = raw.strip_suffix("\r\n") {
            (content, "\r\n")
        } else if let Some(content) = raw.strip_suffix('\n') {
            (content, "\n")
        } else {
            (raw, "")
        };
        if let Some(line) = code_lines.next_if(|line| line.end.line == index + 1) {
            format_line(content, line, &mut formatted, style);
        } else {
            formatted.push_str(content);
        }
        formatted.push_str(ending);
    }
    Ok(formatted)
}

fn format_line(raw: &str, line: &Line, output: &mut String, style: AliasStyle) {
    // Token columns count Unicode characters. Convert them to byte offsets
    // so that the formatter can copy literals and identifiers as written.
    let offsets: Vec<_> = raw
        .char_indices()
        .map(|(offset, _)| offset)
        .chain([raw.len()])
        .collect();
    output.push_str(&raw[..line.indent]);

    let mut previous = None;
    let mut after_prefix = false;
    for token in &line.tokens {
        if let Some(previous) = previous
            && !after_prefix
            && needs_space(previous, &token.kind)
        {
            output.push(' ');
        }
        let original = &raw[offsets[token.span.column - 1]..offsets[token.span.end_column - 1]];
        output.push_str(
            token
                .alias
                .get()
                .and_then(|alias| alias.spelling(style))
                .unwrap_or(original),
        );
        after_prefix = token.kind == Kind::Op(Operator::Sub)
            && match previous {
                Some(Kind::Open | Kind::Comma | Kind::Assign | Kind::Op(_)) => true,
                Some(Kind::Word(word)) => matches!(word.as_str(), "if" | "while" | "return"),
                _ => false,
            };
        previous = Some(&token.kind);
    }

    let comment = raw[offsets[line.end.column - 1]..].trim_start_matches(' ');
    if comment.starts_with('#') {
        output.push_str("  ");
        output.push_str(comment);
    }
}

fn needs_space(previous: &Kind, current: &Kind) -> bool {
    match (previous, current) {
        (Kind::Open | Kind::Dot, _) | (_, Kind::Close | Kind::Comma | Kind::Dot) => false,
        (Kind::Word(word), Kind::Open) => reserved(word),
        _ => true,
    }
}
