use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Keyword(Keyword),
    Identifier(String),
    StringLiteral(String),
    NumericLiteral(f64),
    Star,
    Comma,
    Semicolon,
    LParen,
    RParen,
    Eq,
    Neq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    Plus,
    Minus,
    Asterisk,
    Slash,
    Percent,
    Dot,
    And,
    Or,
    Asc,
    Desc,
    EOF,
}

#[derive(Debug, Clone, PartialEq, Copy)]
pub enum Keyword {
    Select,
    From,
    Where,
    Group,
    By,
    Order,
    Having,
    Limit,
    Join,
    Inner,
    Left,
    Right,
    On,
    And,
    Or,
    As,
    Asc,
    Desc,
    Distinct,
    Count,
    Sum,
    Avg,
    Min,
    Max,
    True,
    False,
    Null,
    Is,
    Not,
    In,
    Between,
    Like,
    Case,
    When,
    Then,
    Else,
    End,
    Int,
    BigInt,
    Float,
    Double,
    Boolean,
    String,
    Date,
    Timestamp,
    Create,
    Table,
    Insert,
    Into,
    Values,
}

#[derive(Debug, Clone)]
pub struct Lexer {
    input: Vec<char>,
    pos: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Self {
            input: input.chars().collect(),
            pos: 0,
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();
        while self.pos < self.input.len() {
            self.skip_whitespace();
            if self.pos >= self.input.len() {
                break;
            }
            let ch = self.input[self.pos];
            if ch == '\n' || ch == '\r' {
                self.pos += 1;
                continue;
            }
            if ch == '-' && self.pos + 1 < self.input.len() && self.input[self.pos + 1] == '-' {
                self.skip_line_comment();
                continue;
            }
            if ch == '/' && self.pos + 1 < self.input.len() && self.input[self.pos + 1] == '*' {
                self.skip_block_comment()?;
                continue;
            }
            let token = self.next_token()?;
            tokens.push(token);
        }
        tokens.push(Token::EOF);
        Ok(tokens)
    }

    fn skip_whitespace(&mut self) {
        while self.pos < self.input.len() {
            let ch = self.input[self.pos];
            if ch.is_whitespace() {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn skip_line_comment(&mut self) {
        while self.pos < self.input.len() {
            let ch = self.input[self.pos];
            if ch == '\n' {
                break;
            }
            self.pos += 1;
        }
    }

    fn skip_block_comment(&mut self) -> Result<(), String> {
        self.pos += 2;
        while self.pos + 1 < self.input.len() {
            if self.input[self.pos] == '*' && self.input[self.pos + 1] == '/' {
                self.pos += 2;
                return Ok(());
            }
            self.pos += 1;
        }
        Err("Unterminated block comment".to_string())
    }

    fn next_token(&mut self) -> Result<Token, String> {
        let ch = self.input[self.pos];
        match ch {
            '(' => { self.pos += 1; Ok(Token::LParen) }
            ')' => { self.pos += 1; Ok(Token::RParen) }
            ',' => { self.pos += 1; Ok(Token::Comma) }
            ';' => { self.pos += 1; Ok(Token::Semicolon) }
            '.' => { self.pos += 1; Ok(Token::Dot) }
            '*' => { self.pos += 1; Ok(Token::Star) }
            '+' => { self.pos += 1; Ok(Token::Plus) }
            '-' => { self.pos += 1; Ok(Token::Minus) }
            '/' => { self.pos += 1; Ok(Token::Slash) }
            '%' => { self.pos += 1; Ok(Token::Percent) }
            '=' => { self.pos += 1; Ok(Token::Eq) }
            '>' => {
                self.pos += 1;
                if self.pos < self.input.len() && self.input[self.pos] == '=' {
                    self.pos += 1;
                    Ok(Token::GtEq)
                } else {
                    Ok(Token::Gt)
                }
            }
            '<' => {
                self.pos += 1;
                if self.pos < self.input.len() && self.input[self.pos] == '=' {
                    self.pos += 1;
                    Ok(Token::LtEq)
                } else if self.pos < self.input.len() && self.input[self.pos] == '>' {
                    self.pos += 1;
                    Ok(Token::Neq)
                } else {
                    Ok(Token::Lt)
                }
            }
            '!' => {
                if self.pos + 1 < self.input.len() && self.input[self.pos + 1] == '=' {
                    self.pos += 2;
                    Ok(Token::Neq)
                } else {
                    Err(format!("Unexpected character: {}", ch))
                }
            }
            '&' => {
                if self.pos + 1 < self.input.len() && self.input[self.pos + 1] == '&' {
                    self.pos += 2;
                    Ok(Token::And)
                } else {
                    Err(format!("Unexpected character: {}", ch))
                }
            }
            '|' => {
                if self.pos + 1 < self.input.len() && self.input[self.pos + 1] == '|' {
                    self.pos += 2;
                    Ok(Token::Or)
                } else {
                    Err(format!("Unexpected character: {}", ch))
                }
            }
            '\'' | '"' => self.read_string_literal(ch),
            '0'..='9' => self.read_numeric_literal(),
            'a'..='z' | 'A'..='Z' | '_' => self.read_identifier_or_keyword(),
            _ => Err(format!("Caractère inattendu: {}", ch)),
        }
    }

    fn read_string_literal(&mut self, quote: char) -> Result<Token, String> {
        self.pos += 1;
        let mut value = String::new();
        while self.pos < self.input.len() {
            let ch = self.input[self.pos];
            if ch == quote {
                self.pos += 1;
                return Ok(Token::StringLiteral(value));
            }
            if ch == '\\' && self.pos + 1 < self.input.len() {
                self.pos += 1;
                let next = self.input[self.pos];
                match next {
                    'n' => value.push('\n'),
                    't' => value.push('\t'),
                    '\\' => value.push('\\'),
                    '\'' => value.push('\''),
                    '"' => value.push('"'),
                    _ => {
                        value.push('\\');
                        value.push(next);
                    }
                }
            } else {
                value.push(ch);
                self.pos += 1;
            }
        }
        Err("Chaîne de caractères non terminée".to_string())
    }

    fn read_numeric_literal(&mut self) -> Result<Token, String> {
        let mut value = String::new();
        while self.pos < self.input.len() && self.input[self.pos].is_ascii_digit() {
            value.push(self.input[self.pos]);
            self.pos += 1;
        }
        if self.pos < self.input.len() && self.input[self.pos] == '.' {
            value.push('.');
            self.pos += 1;
            while self.pos < self.input.len() && self.input[self.pos].is_ascii_digit() {
                value.push(self.input[self.pos]);
                self.pos += 1;
            }
            value.parse::<f64>()
                .map(Token::NumericLiteral)
                .map_err(|e| format!("Erreur de parsing numérique: {}", e))
        } else {
            value.parse::<f64>()
                .map(Token::NumericLiteral)
                .map_err(|e| format!("Erreur de parsing numérique: {}", e))
        }
    }

    fn read_identifier_or_keyword(&mut self) -> Result<Token, String> {
        let mut value = String::new();
        while self.pos < self.input.len() {
            let ch = self.input[self.pos];
            if ch.is_ascii_alphanumeric() || ch == '_' || ch == '$' {
                value.push(ch);
                self.pos += 1;
            } else {
                break;
            }
        }
        let upper = value.to_uppercase();
        let keyword = match upper.as_str() {
            "SELECT" => Some(Token::Keyword(Keyword::Select)),
            "FROM" => Some(Token::Keyword(Keyword::From)),
            "WHERE" => Some(Token::Keyword(Keyword::Where)),
            "GROUP" => Some(Token::Keyword(Keyword::Group)),
            "BY" => Some(Token::Keyword(Keyword::By)),
            "ORDER" => Some(Token::Keyword(Keyword::Order)),
            "HAVING" => Some(Token::Keyword(Keyword::Having)),
            "LIMIT" => Some(Token::Keyword(Keyword::Limit)),
            "JOIN" => Some(Token::Keyword(Keyword::Join)),
            "INNER" => Some(Token::Keyword(Keyword::Inner)),
            "LEFT" => Some(Token::Keyword(Keyword::Left)),
            "RIGHT" => Some(Token::Keyword(Keyword::Right)),
            "ON" => Some(Token::Keyword(Keyword::On)),
            "AND" => Some(Token::Keyword(Keyword::And)),
            "OR" => Some(Token::Keyword(Keyword::Or)),
            "AS" => Some(Token::Keyword(Keyword::As)),
            "ASC" => Some(Token::Keyword(Keyword::Asc)),
            "DESC" => Some(Token::Keyword(Keyword::Desc)),
            "DISTINCT" => Some(Token::Keyword(Keyword::Distinct)),
            "COUNT" => Some(Token::Keyword(Keyword::Count)),
            "SUM" => Some(Token::Keyword(Keyword::Sum)),
            "AVG" => Some(Token::Keyword(Keyword::Avg)),
            "MIN" => Some(Token::Keyword(Keyword::Min)),
            "MAX" => Some(Token::Keyword(Keyword::Max)),
            "TRUE" => Some(Token::Keyword(Keyword::True)),
            "FALSE" => Some(Token::Keyword(Keyword::False)),
            "NULL" => Some(Token::Keyword(Keyword::Null)),
            "IS" => Some(Token::Keyword(Keyword::Is)),
            "NOT" => Some(Token::Keyword(Keyword::Not)),
            "IN" => Some(Token::Keyword(Keyword::In)),
            "BETWEEN" => Some(Token::Keyword(Keyword::Between)),
            "LIKE" => Some(Token::Keyword(Keyword::Like)),
            "INT" | "INTEGER" => Some(Token::Keyword(Keyword::Int)),
            "BIGINT" => Some(Token::Keyword(Keyword::BigInt)),
            "FLOAT" | "REAL" => Some(Token::Keyword(Keyword::Float)),
            "DOUBLE" => Some(Token::Keyword(Keyword::Double)),
            "BOOLEAN" | "BOOL" => Some(Token::Keyword(Keyword::Boolean)),
            "TEXT" | "VARCHAR" | "STRING" => Some(Token::Keyword(Keyword::String)),
            "DATE" => Some(Token::Keyword(Keyword::Date)),
            "TIMESTAMP" => Some(Token::Keyword(Keyword::Timestamp)),
            "CREATE" => Some(Token::Keyword(Keyword::Create)),
            "TABLE" => Some(Token::Keyword(Keyword::Table)),
            "INSERT" => Some(Token::Keyword(Keyword::Insert)),
            "INTO" => Some(Token::Keyword(Keyword::Into)),
            "VALUES" => Some(Token::Keyword(Keyword::Values)),
            _ => None,
        };
        keyword.unwrap_or_else(|| Token::Identifier(value))
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Keyword(k) => write!(f, "{:?}", k),
            Token::Identifier(s) => write!(f, "{}", s),
            Token::StringLiteral(s) => write!(f, "'{}'", s),
            Token::NumericLiteral(n) => write!(f, "{}", n),
            Token::Star => write!(f, "*"),
            Token::Comma => write!(f, ","),
            Token::Semicolon => write!(f, ";"),
            Token::LParen => write!(f, "("),
            Token::RParen => write!(f, ")"),
            Token::Eq => write!(f, "="),
            Token::Neq => write!(f, "!="),
            Token::Lt => write!(f, "<"),
            Token::LtEq => write!(f, "<="),
            Token::Gt => write!(f, ">"),
            Token::GtEq => write!(f, ">="),
            Token::Plus => write!(f, "+"),
            Token::Minus => write!(f, "-"),
            Token::Asterisk => write!(f, "*"),
            Token::Slash => write!(f, "/"),
            Token::Percent => write!(f, "%"),
            Token::Dot => write!(f, "."),
            Token::And => write!(f, "AND"),
            Token::Or => write!(f, "OR"),
            Token::Asc => write!(f, "ASC"),
            Token::Desc => write!(f, "DESC"),
            Token::EOF => write!(f, "EOF"),
        }
    }
}
