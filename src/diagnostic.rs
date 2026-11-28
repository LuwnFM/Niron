use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Span {
    #[serde(skip)]
    pub file: usize,
    pub line: usize,
    pub column: usize,
    pub end_column: usize,
}

#[derive(Debug, Serialize)]
pub struct Diagnostic {
    pub code: &'static str,
    pub message: String,
    pub span: Span,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub help: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub related: Option<Box<Span>>,
}

impl Diagnostic {
    pub fn new(code: &'static str, span: Span, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            span,
            help: None,
            related: None,
        }
    }

    pub fn help(mut self, message: impl Into<String>) -> Self {
        self.help = Some(message.into());
        self
    }

    pub fn related(mut self, span: Span) -> Self {
        self.related = Some(Box::new(span));
        self
    }
}
