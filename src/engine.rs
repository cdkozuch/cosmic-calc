use std::fmt;

const MAX_PARSE_DEPTH: usize = 64;

#[derive(Debug, Clone, PartialEq)]
pub enum CalcError {
    DivisionByZero,
    InvalidExpression,
    DomainError,
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalcError::DivisionByZero => write!(f, "Cannot divide by zero"),
            CalcError::InvalidExpression => write!(f, "Syntax error"),
            CalcError::DomainError => write!(f, "Math domain error"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct HistoryEntry {
    pub expression: String,
    pub result: String,
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(f64),
    Plus,
    Minus,
    Mul,
    Div,
    Percent,
    Power,
    LParen,
    RParen,
    Sqrt,
}

pub fn evaluate(expr: &str) -> Result<f64, CalcError> {
    let tokens = tokenize(expr)?;
    if tokens.is_empty() {
        return Ok(0.0);
    }
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
    };
    let val = parser.parse_expr(0)?;
    if parser.pos < parser.tokens.len() {
        return Err(CalcError::InvalidExpression);
    }
    if val.is_nan() || val.is_infinite() {
        return Err(CalcError::DomainError);
    }
    Ok(val)
}

pub fn format_number(val: f64) -> String {
    if val == 0.0 {
        return "0".to_string();
    }
    if !val.is_finite() {
        return "Error".to_string();
    }
    let abs = val.abs();
    if abs >= 1e15 || abs < 1e-10 {
        return format!("{:.6e}", val);
    }
    // Clean up floating point representation noise (e.g. 0.1 + 0.2)
    let rounded = (val * 1e12).round() / 1e12;
    if rounded.fract() == 0.0 && rounded.abs() < 1e15 {
        format!("{}", rounded as i64)
    } else {
        let s = format!("{:.10}", rounded);
        let s = s.trim_end_matches('0').trim_end_matches('.');
        s.to_string()
    }
}

fn tokenize(expr: &str) -> Result<Vec<Token>, CalcError> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = expr.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }

        if ch.is_ascii_digit() || ch == '.' {
            let start = i;
            let mut dot_count = if ch == '.' { 1 } else { 0 };
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                if chars[i] == '.' {
                    dot_count += 1;
                    if dot_count > 1 {
                        return Err(CalcError::InvalidExpression);
                    }
                }
                i += 1;
            }
            let num_str: String = chars[start..i].iter().collect();
            let num: f64 = num_str.parse().map_err(|_| CalcError::InvalidExpression)?;
            tokens.push(Token::Number(num));
            continue;
        }

        match ch {
            '+' => tokens.push(Token::Plus),
            '-' | '−' => tokens.push(Token::Minus),
            '*' | '×' => tokens.push(Token::Mul),
            '/' | '÷' => tokens.push(Token::Div),
            '%' => tokens.push(Token::Percent),
            '^' => tokens.push(Token::Power),
            '(' => tokens.push(Token::LParen),
            ')' => tokens.push(Token::RParen),
            '√' => tokens.push(Token::Sqrt),
            'π' => tokens.push(Token::Number(std::f64::consts::PI)),
            _ => return Err(CalcError::InvalidExpression),
        }
        i += 1;
    }

    Ok(tokens)
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<Token> {
        let tok = self.tokens.get(self.pos).cloned();
        if tok.is_some() {
            self.pos += 1;
        }
        tok
    }

    fn check_depth(depth: usize) -> Result<(), CalcError> {
        if depth > MAX_PARSE_DEPTH {
            Err(CalcError::InvalidExpression)
        } else {
            Ok(())
        }
    }

    fn parse_expr(&mut self, depth: usize) -> Result<f64, CalcError> {
        Self::check_depth(depth)?;
        let mut left = self.parse_term(depth)?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Plus => {
                    self.next();
                    left += self.parse_term(depth)?;
                }
                Token::Minus => {
                    self.next();
                    left -= self.parse_term(depth)?;
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_term(&mut self, depth: usize) -> Result<f64, CalcError> {
        let mut left = self.parse_power(depth)?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Mul => {
                    self.next();
                    left *= self.parse_power(depth)?;
                }
                Token::Div => {
                    self.next();
                    let right = self.parse_power(depth)?;
                    if right == 0.0 {
                        return Err(CalcError::DivisionByZero);
                    }
                    left /= right;
                }
                Token::Percent => {
                    self.next();
                    left /= 100.0;
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_power(&mut self, depth: usize) -> Result<f64, CalcError> {
        Self::check_depth(depth)?;
        let base = self.parse_unary(depth)?;
        if let Some(Token::Power) = self.peek() {
            self.next();
            let exp = self.parse_power(depth + 1)?;
            Ok(base.powf(exp))
        } else {
            Ok(base)
        }
    }

    fn parse_unary(&mut self, depth: usize) -> Result<f64, CalcError> {
        Self::check_depth(depth)?;
        match self.peek() {
            Some(Token::Minus) => {
                self.next();
                Ok(-self.parse_unary(depth + 1)?)
            }
            Some(Token::Plus) => {
                self.next();
                self.parse_unary(depth + 1)
            }
            Some(Token::Sqrt) => {
                self.next();
                let val = self.parse_unary(depth + 1)?;
                if val < 0.0 {
                    return Err(CalcError::DomainError);
                }
                Ok(val.sqrt())
            }
            _ => self.parse_primary(depth),
        }
    }

    fn parse_primary(&mut self, depth: usize) -> Result<f64, CalcError> {
        match self.next() {
            Some(Token::Number(n)) => Ok(n),
            Some(Token::LParen) => {
                let val = self.parse_expr(depth + 1)?;
                match self.next() {
                    Some(Token::RParen) => Ok(val),
                    _ => Err(CalcError::InvalidExpression),
                }
            }
            _ => Err(CalcError::InvalidExpression),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_precedence_and_parens() {
        assert_eq!(evaluate("2 + 3 × 4").unwrap(), 14.0);
        assert_eq!(evaluate("(2 + 3) × 4").unwrap(), 20.0);
        assert_eq!(evaluate("2^3^2").unwrap(), 512.0);
    }

    #[test]
    fn test_unary_and_sqrt() {
        assert_eq!(evaluate("-5 + 8").unwrap(), 3.0);
        assert_eq!(evaluate("√16 + 2").unwrap(), 6.0);
        assert_eq!(evaluate("√-4"), Err(CalcError::DomainError));
    }

    #[test]
    fn test_div_zero_and_formatting() {
        assert_eq!(evaluate("10 ÷ 0"), Err(CalcError::DivisionByZero));
        assert_eq!(format_number(0.1 + 0.2), "0.3");
        assert_eq!(format_number(42.0), "42");
        assert_ne!(format_number(1e300), "inf");
    }

    #[test]
    fn test_recursion_depth_limit() {
        let deep = format!("{}1{}", "(".repeat(100), ")".repeat(100));
        assert_eq!(evaluate(&deep), Err(CalcError::InvalidExpression));
    }
}
