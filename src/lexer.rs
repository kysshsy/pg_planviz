use crate::types::Token;

#[derive(Clone)]
pub struct Lexer {
    chars: Vec<char>,
    pos: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Lexer {
            chars: input.chars().collect(),
            pos: 0,
        }
    }

    pub fn peek(&self) -> Option<char> {
        if self.pos < self.chars.len() {
            Some(self.chars[self.pos])
        } else {
            None
        }
    }

    pub fn advance(&mut self) -> Option<char> {
        if self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            self.pos += 1;
            Some(c)
        } else {
            None
        }
    }

    pub fn skip_whitespace(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    pub fn read_identifier(&mut self) -> String {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || c == '_' || c == '.' || c == '-' {
                s.push(c);
                self.advance();
            } else {
                break;
            }
        }
        s
    }

    pub fn read_value(&mut self) -> String {
        let mut s = String::new();
        let mut depth = 0;

        while let Some(c) = self.peek() {
            match c {
                '(' | '<' | '{' => {
                    depth += 1;
                    s.push(c);
                    self.advance();
                }
                ')' | '>' | '}' => {
                    if depth > 0 {
                        depth -= 1;
                        s.push(c);
                        self.advance();
                    } else {
                        break;
                    }
                }
                ':' if depth == 0 => break,
                '\n' if depth == 0 => {
                    self.advance();
                    self.skip_whitespace();
                    if let Some(next) = self.peek() {
                        if next == ':' || next == '}' {
                            break;
                        }
                    }
                    s.push(' ');
                }
                _ => {
                    s.push(c);
                    self.advance();
                }
            }
        }
        s.trim().to_string()
    }

    pub fn next_token(&mut self) -> Option<Token> {
        self.skip_whitespace();
        match self.peek()? {
            '{' => {
                self.advance();
                Some(Token::LeftBrace)
            }
            '}' => {
                self.advance();
                Some(Token::RightBrace)
            }
            '(' => {
                self.advance();
                Some(Token::LeftParen)
            }
            ')' => {
                self.advance();
                Some(Token::RightParen)
            }
            ':' => {
                self.advance();
                Some(Token::Colon)
            }
            '<' => {
                self.advance();
                if let Some('>') = self.peek() {
                    self.advance();
                    Some(Token::Empty)
                } else {
                    Some(Token::Identifier("<".to_string()))
                }
            }
            _ => {
                let id = self.read_identifier();
                if id.is_empty() {
                    None
                } else {
                    Some(Token::Identifier(id))
                }
            }
        }
    }

    pub fn peek_token(&self) -> Option<Token> {
        let mut temp_lexer = self.clone();
        temp_lexer.next_token()
    }

    pub fn get_pos(&self) -> usize {
        self.pos
    }

    pub fn set_pos(&mut self, pos: usize) {
        self.pos = pos;
    }
}
