//! Text → tokens → AST.
//!
//! Precedence, tightest first: `!` `%`, then `^` (right-associative), implicit
//! multiplication, unary minus, `*` `/`, `+` `-`. Implicit multiplication binds
//! tighter than division as on the Casio fx-991: `1/2pi` is `1/(2pi)`.

use crate::CalcError;
use crate::value::Value;
use dashu::rational::RBig;

const MAX_CHARS: usize = 500;
const MAX_DEPTH: usize = 100;
const MAX_EXPONENT: i32 = 9999;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Func {
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Log,
    Ln,
    Sqrt,
}

#[derive(Debug)]
pub enum Expr {
    Num(Value),
    Ans,
    Var(char),
    Neg(Box<Expr>),
    Bin(char, Box<Expr>, Box<Expr>),
    Call(Func, Box<Expr>),
    Factorial(Box<Expr>),
    Percent(Box<Expr>),
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Num(RBig),
    Name(&'static str),
    Var(char),
    Func(&'static str, Func),
    Sym(char),
    End,
}

const FUNCS: [(&str, Func); 9] = [
    ("asin", Func::Asin),
    ("acos", Func::Acos),
    ("atan", Func::Atan),
    ("sqrt", Func::Sqrt),
    ("sin", Func::Sin),
    ("cos", Func::Cos),
    ("tan", Func::Tan),
    ("log", Func::Log),
    ("ln", Func::Ln),
];

fn lookup(name: &str) -> Option<Token> {
    if let Some((name, func)) = FUNCS.iter().find(|(n, _)| *n == name) {
        return Some(Token::Func(name, *func));
    }
    match name {
        "pi" => Some(Token::Name("pi")),
        "e" => Some(Token::Name("e")),
        "ans" | "Ans" => Some(Token::Name("Ans")),
        _ => match name.as_bytes() {
            [c @ (b'A'..=b'F' | b'x' | b'y')] => Some(Token::Var(*c as char)),
            _ => None,
        },
    }
}

/// Splits a run of letters into names, longest first, so `xsin` is `x·sin`.
fn split_names(run: &str, at: usize, out: &mut Vec<(Token, usize)>) -> Result<(), CalcError> {
    // `SIN`, `Sin` and `Asin` are accepted whole; single letters stay case-sensitive (e vs E).
    if run.len() > 1
        && let Some(token) = lookup(&run.to_ascii_lowercase())
    {
        out.push((token, at));
        return Ok(());
    }
    let mut start = 0;
    while start < run.len() {
        let found = (start + 1..=run.len())
            .rev()
            .find_map(|end| lookup(&run[start..end]).map(|token| (token, end)));
        let Some((token, end)) = found else {
            return Err(CalcError::at(at, format!("Unknown name '{run}'")));
        };
        out.push((token, at + start));
        start = end;
    }
    Ok(())
}

fn tokenize(input: &str) -> Result<Vec<(Token, usize)>, CalcError> {
    let chars: Vec<char> = input.chars().collect();
    if chars.len() > MAX_CHARS {
        return Err(CalcError::new(format!(
            "Expression is too long (limit {MAX_CHARS} characters)"
        )));
    }
    let digits_from = |mut i: usize| {
        while chars.get(i).is_some_and(char::is_ascii_digit) {
            i += 1;
        }
        i
    };

    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let start = i;
        match chars[i] {
            c if c.is_whitespace() => i += 1,
            c if c.is_ascii_digit() || c == '.' => {
                i = digits_from(i);
                let mut text: String = chars[start..i].iter().collect();
                if chars.get(i) == Some(&'.') {
                    let end = digits_from(i + 1);
                    let fraction: String = chars[i + 1..end].iter().collect();
                    if text.is_empty() && fraction.is_empty() {
                        return Err(CalcError::at(start, "A decimal point needs digits"));
                    }
                    if chars.get(end) == Some(&'.') {
                        return Err(CalcError::at(end, "This number has two decimal points"));
                    }
                    text = format!("0{text}.{fraction}0");
                    i = end;
                }
                // `2e3` is 2000, but `2e` alone is 2·e
                if matches!(chars.get(i), Some('e' | 'E')) {
                    let sign = matches!(chars.get(i + 1), Some('+' | '-' | '−')) as usize;
                    let end = digits_from(i + 1 + sign);
                    if end > i + 1 + sign {
                        let exponent: String = chars[i + 1 + sign..end].iter().collect();
                        // cap before building the number: 1e999999999 would exhaust memory
                        if exponent.parse::<i32>().is_ok_and(|e| e <= MAX_EXPONENT) {
                            let minus = sign == 1 && chars[i + 1] != '+';
                            text += if minus { "e-" } else { "e" };
                            text += &exponent;
                        } else {
                            return Err(CalcError::at(
                                i,
                                format!("Exponent is out of range (limit ±{MAX_EXPONENT})"),
                            ));
                        }
                        i = end;
                    }
                }
                let number = RBig::from_str_decimal(&text)
                    .map_err(|_| CalcError::at(start, "Invalid number"))?;
                tokens.push((Token::Num(number), start));
            }
            c if c.is_ascii_alphabetic() => {
                while chars.get(i).is_some_and(char::is_ascii_alphabetic) {
                    i += 1;
                }
                let run: String = chars[start..i].iter().collect();
                split_names(&run, start, &mut tokens)?;
            }
            c => {
                tokens.push((
                    match c {
                        'π' => Token::Name("pi"),
                        '×' | '·' => Token::Sym('*'),
                        '÷' => Token::Sym('/'),
                        '−' => Token::Sym('-'),
                        '+' | '-' | '*' | '/' | '^' | '(' | ')' | '!' | '%' | '√' => Token::Sym(c),
                        _ => {
                            return Err(CalcError::at(start, format!("Unexpected character '{c}'")));
                        }
                    },
                    start,
                ));
                i += 1;
            }
        }
    }
    tokens.push((Token::End, chars.len()));
    Ok(tokens)
}

struct Parser {
    tokens: Vec<(Token, usize)>,
    pos: usize,
    depth: usize,
}

type Parsed = Result<Expr, CalcError>;

pub fn parse(input: &str) -> Parsed {
    let mut parser = Parser {
        tokens: tokenize(input)?,
        pos: 0,
        depth: 0,
    };
    if parser.peek() == &Token::End {
        return Err(CalcError::new("Nothing to calculate"));
    }
    let expr = parser.sum()?;
    match parser.peek() {
        Token::End => Ok(expr),
        Token::Sym(')') => Err(parser.error("This ')' has no matching '('")),
        _ => Err(parser.unexpected()),
    }
}

impl Parser {
    fn peek(&self) -> &Token {
        &self.tokens[self.pos].0
    }

    fn eat(&mut self, symbol: char) -> bool {
        let found = self.peek() == &Token::Sym(symbol);
        self.pos += found as usize;
        found
    }

    fn error(&self, message: impl Into<String>) -> CalcError {
        CalcError::at(self.tokens[self.pos].1, message)
    }

    fn unexpected(&self) -> CalcError {
        match self.peek() {
            Token::Sym(c) => self.error(format!("Expected a number before '{c}'")),
            _ => self.error("Expression is incomplete: expected a number at the end"),
        }
    }

    /// Every recursive rule goes through here, so deep nesting cannot overflow the stack.
    fn nested(&mut self, rule: fn(&mut Self) -> Parsed) -> Parsed {
        if self.depth == MAX_DEPTH {
            return Err(self.error("Expression is nested too deeply"));
        }
        self.depth += 1;
        let result = rule(self);
        self.depth -= 1;
        result
    }

    fn sum(&mut self) -> Parsed {
        let mut left = self.product()?;
        loop {
            let op = if self.eat('+') {
                '+'
            } else if self.eat('-') {
                '-'
            } else {
                return Ok(left);
            };
            left = Expr::Bin(op, Box::new(left), Box::new(self.product()?));
        }
    }

    fn product(&mut self) -> Parsed {
        let mut left = self.nested(Self::signed)?;
        loop {
            let op = if self.eat('*') {
                '*'
            } else if self.eat('/') {
                '/'
            } else {
                return Ok(left);
            };
            left = Expr::Bin(op, Box::new(left), Box::new(self.nested(Self::signed)?));
        }
    }

    fn signed(&mut self) -> Parsed {
        if self.eat('+') {
            self.nested(Self::signed)
        } else if self.eat('-') {
            Ok(Expr::Neg(Box::new(self.nested(Self::signed)?)))
        } else {
            self.implicit_product()
        }
    }

    fn implicit_product(&mut self) -> Parsed {
        let mut left = self.power()?;
        loop {
            match self.peek() {
                Token::Num(_) if matches!(self.tokens[self.pos - 1].0, Token::Num(_)) => {
                    return Err(self.error("Missing operator between two numbers"));
                }
                Token::Num(_)
                | Token::Name(_)
                | Token::Var(_)
                | Token::Func(..)
                | Token::Sym('(' | '√') => {
                    left = Expr::Bin('*', Box::new(left), Box::new(self.power()?));
                }
                _ => return Ok(left),
            }
        }
    }

    fn power(&mut self) -> Parsed {
        let base = self.postfix()?;
        if !self.eat('^') {
            return Ok(base);
        }
        let exponent = self.nested(Self::exponent)?;
        Ok(Expr::Bin('^', Box::new(base), Box::new(exponent)))
    }

    fn exponent(&mut self) -> Parsed {
        if self.eat('+') {
            self.nested(Self::exponent)
        } else if self.eat('-') {
            Ok(Expr::Neg(Box::new(self.nested(Self::exponent)?)))
        } else {
            self.power()
        }
    }

    fn postfix(&mut self) -> Parsed {
        let mut expr = self.nested(Self::primary)?;
        loop {
            if self.eat('!') {
                expr = Expr::Factorial(Box::new(expr));
            } else if self.eat('%') {
                expr = Expr::Percent(Box::new(expr));
            } else {
                return Ok(expr);
            }
        }
    }

    fn primary(&mut self) -> Parsed {
        let token = self.peek().clone();
        if token == Token::End {
            return Err(self.unexpected());
        }
        let expr = match token {
            Token::Num(n) => Expr::Num(Value::rational(n)),
            Token::Name("pi") => Expr::Num(Value::pi()),
            Token::Name("e") => Expr::Num(Value::e()),
            Token::Name(_) => Expr::Ans,
            Token::Var(name) => Expr::Var(name),
            Token::Func(name, func) => {
                self.pos += 1;
                if !self.eat('(') {
                    return Err(self.error(format!("{name} needs parentheses, like {name}(2)")));
                }
                return Ok(Expr::Call(func, Box::new(self.close_paren()?)));
            }
            Token::Sym('(') => {
                self.pos += 1;
                return self.close_paren();
            }
            Token::Sym('√') => {
                self.pos += 1;
                return Ok(Expr::Call(
                    Func::Sqrt,
                    Box::new(self.nested(Self::primary)?),
                ));
            }
            _ => return Err(self.unexpected()),
        };
        self.pos += 1;
        Ok(expr)
    }

    /// The rest of a parenthesised group. As on Casio, a `)` may be left off at the end.
    fn close_paren(&mut self) -> Parsed {
        let inner = self.sum()?;
        if self.eat(')') || self.peek() == &Token::End {
            Ok(inner)
        } else {
            Err(self.error("Expected ')'"))
        }
    }
}
