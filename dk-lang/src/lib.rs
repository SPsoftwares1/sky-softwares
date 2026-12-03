use std::collections::HashSet;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Campaign {
    pub name: String,
    pub missions: Vec<Mission>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mission {
    pub name: String,
    pub engine: Engine,
    pub priority: u8,
    pub requires: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    Rust,
    Cpp,
    Zig,
}

impl fmt::Display for Engine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Rust => "rust",
            Self::Cpp => "cpp",
            Self::Zig => "zig",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DklError {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl fmt::Display for DklError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", self.line, self.column, self.message)
    }
}

impl std::error::Error for DklError {}

#[derive(Debug, Clone, PartialEq, Eq)]
enum TokenKind {
    Ident(String),
    String(String),
    Number(u64),
    LeftBrace,
    RightBrace,
    Eof,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Token {
    kind: TokenKind,
    line: usize,
    column: usize,
}

struct Lexer<'a> {
    source: &'a str,
    offset: usize,
    line: usize,
    column: usize,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str) -> Self {
        Self { source, offset: 0, line: 1, column: 1 }
    }

    fn peek(&self) -> Option<char> {
        self.source.get(self.offset..)?.chars().next()
    }

    fn peek_second(&self) -> Option<char> {
        let mut chars = self.source.get(self.offset..)?.chars();
        chars.next()?;
        chars.next()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.offset += ch.len_utf8();
        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(ch)
    }

    fn error<T>(&self, message: impl Into<String>) -> Result<T, DklError> {
        Err(DklError { line: self.line, column: self.column, message: message.into() })
    }

    fn next_token(&mut self) -> Result<Token, DklError> {
        loop {
            match self.peek() {
                Some(ch) if ch.is_whitespace() => { self.advance(); }
                Some('/') if self.peek_second() == Some('/') => {
                    while let Some(ch) = self.advance() {
                        if ch == '\n' { break; }
                    }
                }
                _ => break,
            }
        }

        let line = self.line;
        let column = self.column;
        let kind = match self.advance() {
            None => TokenKind::Eof,
            Some('{') => TokenKind::LeftBrace,
            Some('}') => TokenKind::RightBrace,
            Some('"') => {
                let mut value = String::new();
                loop {
                    match self.advance() {
                        Some('"') => break,
                        Some('\\') => match self.advance() {
                            Some('"') => value.push('"'),
                            Some('\\') => value.push('\\'),
                            Some('n') => value.push('\n'),
                            Some('r') => value.push('\r'),
                            Some('t') => value.push('\t'),
                            Some(other) => return self.error(format!("unsupported escape sequence '\\{other}'")),
                            None => return self.error("unterminated escape sequence"),
                        },
                        Some(ch) if ch.is_control() => return self.error("control character in string; use an escape sequence"),
                        Some(ch) => value.push(ch),
                        None => return self.error("unterminated string literal"),
                    }
                }
                TokenKind::String(value)
            }
            Some(ch) if ch.is_ascii_digit() => {
                let mut digits = String::from(ch);
                while self.peek().is_some_and(|next| next.is_ascii_digit()) {
                    digits.push(self.advance().expect("peek returned a character"));
                }
                let value = digits.parse::<u64>().map_err(|_| DklError {
                    line, column, message: "integer literal exceeds u64".into()
                })?;
                TokenKind::Number(value)
            }
            Some(ch) if ch.is_ascii_alphabetic() || ch == '_' => {
                let mut ident = String::from(ch);
                while self.peek().is_some_and(|next| next.is_ascii_alphanumeric() || next == '_' || next == '-') {
                    ident.push(self.advance().expect("peek returned a character"));
                }
                TokenKind::Ident(ident)
            }
            Some(ch) => return self.error(format!("unexpected character '{ch}'")),
        };
        Ok(Token { kind, line, column })
    }

    fn tokenize(mut self) -> Result<Vec<Token>, DklError> {
        let mut tokens = Vec::new();
        loop {
            let token = self.next_token()?;
            let done = token.kind == TokenKind::Eof;
            tokens.push(token);
            if done { return Ok(tokens); }
        }
    }
}

struct Parser {
    tokens: Vec<Token>,
    cursor: usize,
}

impl Parser {
    fn current(&self) -> &Token {
        &self.tokens[self.cursor]
    }

    fn advance(&mut self) -> Token {
        let token = self.tokens[self.cursor].clone();
        if token.kind != TokenKind::Eof { self.cursor += 1; }
        token
    }

    fn error<T>(&self, message: impl Into<String>) -> Result<T, DklError> {
        let token = self.current();
        Err(DklError { line: token.line, column: token.column, message: message.into() })
    }

    fn expect_ident(&mut self, expected: &str) -> Result<(), DklError> {
        match &self.current().kind {
            TokenKind::Ident(actual) if actual == expected => { self.advance(); Ok(()) }
            _ => self.error(format!("expected '{expected}'")),
        }
    }

    fn take_string(&mut self, context: &str) -> Result<String, DklError> {
        match self.advance() {
            Token { kind: TokenKind::String(value), .. } if !value.trim().is_empty() => Ok(value),
            Token { kind: TokenKind::String(_), .. } => self.error(format!("{context} must not be empty")),
            _ => self.error(format!("expected quoted string for {context}")),
        }
    }

    fn expect_left_brace(&mut self) -> Result<(), DklError> {
        if self.current().kind == TokenKind::LeftBrace {
            self.advance();
            Ok(())
        } else {
            self.error("expected '{'")
        }
    }

    fn parse_campaign(mut self) -> Result<Campaign, DklError> {
        self.expect_ident("campaign")?;
        let name = self.take_string("campaign name")?;
        self.expect_left_brace()?;
        let mut missions = Vec::new();
        while self.current().kind != TokenKind::RightBrace {
            if self.current().kind == TokenKind::Eof {
                return self.error("unterminated campaign block");
            }
            missions.push(self.parse_mission()?);
        }
        self.advance();
        if self.current().kind != TokenKind::Eof {
            return self.error("unexpected content after campaign block");
        }
        validate(&Campaign { name: name.clone(), missions: missions.clone() })?;
        Ok(Campaign { name, missions })
    }

    fn parse_mission(&mut self) -> Result<Mission, DklError> {
        self.expect_ident("mission")?;
        let name = self.take_string("mission name")?;
        self.expect_left_brace()?;

        let mut engine = None;
        let mut priority = None;
        let mut requires = None;

        while self.current().kind != TokenKind::RightBrace {
            if self.current().kind == TokenKind::Eof {
                return self.error(format!("unterminated mission '{name}' block"));
            }
            let property = match self.advance().kind {
                TokenKind::Ident(value) => value,
                _ => return self.error("expected mission property: engine, priority, or requires"),
            };
            match property.as_str() {
                "engine" => {
                    if engine.is_some() { return self.error("duplicate 'engine' property"); }
                    let value = match self.advance().kind {
                        TokenKind::Ident(value) => value,
                        _ => return self.error("expected engine name: rust, cpp, or zig"),
                    };
                    engine = Some(match value.as_str() {
                        "rust" => Engine::Rust,
                        "cpp" => Engine::Cpp,
                        "zig" => Engine::Zig,
                        _ => return self.error(format!("unsupported engine '{value}'")),
                    });
                }
                "priority" => {
                    if priority.is_some() { return self.error("duplicate 'priority' property"); }
                    priority = match self.advance().kind {
                        TokenKind::Number(value) => Some(value),
                        _ => return self.error("expected integer priority from 1 to 5"),
                    };
                }
                "requires" => {
                    if requires.is_some() { return self.error("duplicate 'requires' property"); }
                    requires = Some(self.take_string("required capability")?);
                }
                other => return self.error(format!("unknown mission property '{other}'")),
            }
        }
        self.advance();

        let engine = engine.ok_or_else(|| self.make_error(format!("mission '{name}' is missing 'engine'")))?;
        let priority = priority.ok_or_else(|| self.make_error(format!("mission '{name}' is missing 'priority'")))?;
        let requires = requires.ok_or_else(|| self.make_error(format!("mission '{name}' is missing 'requires'")))?;
        if !(1..=5).contains(&priority) {
            return self.error(format!("mission '{name}' priority must be between 1 and 5"));
        }
        Ok(Mission { name, engine, priority: priority as u8, requires })
    }

    fn make_error(&self, message: String) -> DklError {
        let token = self.current();
        DklError { line: token.line, column: token.column, message }
    }
}

pub fn parse(source: &str) -> Result<Campaign, DklError> {
    let tokens = Lexer::new(source).tokenize()?;
    Parser { tokens, cursor: 0 }.parse_campaign()
}

pub fn validate(campaign: &Campaign) -> Result<(), DklError> {
    if campaign.name.trim().is_empty() {
        return Err(DklError { line: 1, column: 1, message: "campaign name must not be empty".into() });
    }
    let mut names = HashSet::with_capacity(campaign.missions.len());
    for mission in &campaign.missions {
        if !names.insert(mission.name.to_lowercase()) {
            return Err(DklError { line: 1, column: 1, message: format!("duplicate mission name '{}'", mission.name) });
        }
        if !(1..=5).contains(&mission.priority) {
            return Err(DklError { line: 1, column: 1, message: format!("mission '{}' priority must be between 1 and 5", mission.name) });
        }
        if mission.requires.trim().is_empty() {
            return Err(DklError { line: 1, column: 1, message: format!("mission '{}' requires a capability", mission.name) });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str = r#"
        // Minimal campaign
        campaign "Necropolis" {
            mission "Control plane" {
                engine rust
                priority 1
                requires "crypt"
            }
            mission "Worker pool" {
                engine cpp
                priority 2
                requires "grave-scheduler"
            }
            mission "Binary parser" {
                engine zig
                priority 3
                requires "rune"
            }
        }
    "#;

    #[test]
    fn parses_all_supported_engines() {
        let campaign = parse(VALID).expect("valid DKL");
        assert_eq!(campaign.name, "Necropolis");
        assert_eq!(campaign.missions.len(), 3);
        assert_eq!(campaign.missions[0].engine, Engine::Rust);
        assert_eq!(campaign.missions[1].engine, Engine::Cpp);
        assert_eq!(campaign.missions[2].engine, Engine::Zig);
    }

    #[test]
    fn parses_escaped_strings_and_comments() {
        let source = r#"campaign "A \"quoted\" campaign" {
            mission "Line\nbreak" { engine rust priority 1 requires "crypt" }
        }"#;
        let campaign = parse(source).expect("escaped strings");
        assert_eq!(campaign.name, "A \"quoted\" campaign");
        assert_eq!(campaign.missions[0].name, "Line\nbreak");
    }

    #[test]
    fn rejects_unknown_engine() {
        let source = r#"campaign "x" { mission "y" { engine python priority 1 requires "z" } }"#;
        assert!(parse(source).unwrap_err().message.contains("unsupported engine"));
    }

    #[test]
    fn rejects_missing_properties() {
        let source = r#"campaign "x" { mission "y" { engine rust priority 1 } }"#;
        assert!(parse(source).unwrap_err().message.contains("missing 'requires'"));
    }

    #[test]
    fn rejects_priority_out_of_range() {
        let source = r#"campaign "x" { mission "y" { engine rust priority 6 requires "z" } }"#;
        assert!(parse(source).unwrap_err().message.contains("between 1 and 5"));
    }

    #[test]
    fn rejects_duplicate_mission_names_case_insensitively() {
        let source = r#"campaign "x" {
            mission "Crypt" { engine rust priority 1 requires "a" }
            mission "crypt" { engine rust priority 2 requires "b" }
        }"#;
        assert!(parse(source).unwrap_err().message.contains("duplicate mission"));
    }

    #[test]
    fn rejects_trailing_content() {
        let source = r#"campaign "x" { } garbage"#;
        assert!(parse(source).unwrap_err().message.contains("unexpected content"));
    }

    #[test]
    fn reports_unterminated_strings() {
        assert!(parse("campaign \"broken {").unwrap_err().message.contains("unterminated string"));
    }
}
