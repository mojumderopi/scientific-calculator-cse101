//! Text → tokens → AST.
//!
//! Precedence, tightest first: `!` `%`, then `^` (right-associative), `∠`, implicit
//! multiplication, unary minus, `*` `/`, `+` `-`. Implicit multiplication binds
//! tighter than division as on the Casio fx-991: `1/2pi` is `1/(2pi)`.

use crate::CalcError;
use crate::complex::Complex;
use crate::value::Value;
use dashu::rational::RBig;

const MAX_CHARS: usize = 500;
const MAX_DEPTH: usize = 100;
const MAX_EXPONENT: i32 = 9999;

impl Expr {
    pub fn has_integral(&self) -> bool {
        match self {
            Expr::Num(_) | Expr::Ans | Expr::Var(_) => false,
            Expr::Neg(a) | Expr::Factorial(a) | Expr::Percent(a) => a.has_integral(),
            Expr::Bin(_, a, b) => a.has_integral() || b.has_integral(),
            Expr::Call(Func::Integral, _) => true,
            Expr::Call(_, args) => args.iter().any(Expr::has_integral),
        }
    }

    pub fn uses_x(&self) -> bool {
        match self {
            Expr::Num(_) | Expr::Ans => false,
            Expr::Var(name) => *name == 'x',
            Expr::Neg(a) | Expr::Factorial(a) | Expr::Percent(a) => a.uses_x(),
            Expr::Bin(_, a, b) => a.uses_x() || b.uses_x(),
            // these bind their own x in the first argument
            Expr::Call(Func::Integral | Func::Derivative | Func::Sum | Func::Product, args) => {
                args[1..].iter().any(Expr::uses_x)
            }
            Expr::Call(_, args) => args.iter().any(Expr::uses_x),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Func {
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Sinh,
    Cosh,
    Tanh,
    Asinh,
    Acosh,
    Atanh,
    Log,
    Ln,
    Sqrt,
    Root,
    Abs,
    Arg,
    Conj,
    Ncr,
    Npr,
    Gcd,
    Lcm,
    Integral,
    Derivative,
    Sum,
    Product,
}

#[derive(Debug)]
pub enum Expr {
    Num(Complex),
    Ans,
    Var(char),
    Neg(Box<Expr>),
    Bin(char, Box<Expr>, Box<Expr>),
    Call(Func, Vec<Expr>),
    Factorial(Box<Expr>),
    Percent(Box<Expr>),
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Num(RBig),
    Name(&'static str),
    Var(char),
    Func(&'static Signature),
    Sym(char),
    End,
}

/// A function's name, how many arguments it takes, and an example for error messages.
#[derive(Debug, PartialEq)]
struct Signature {
    name: &'static str,
    func: Func,
    args: (usize, usize),
    example: &'static str,
}

const fn f(name: &'static str, func: Func, args: (usize, usize), example: &'static str) -> Signature {
    Signature {
        name,
        func,
        args,
        example,
    }
}

static FUNCS: [Signature; 29] = [
    f("sin", Func::Sin, (1, 1), "sin(2)"),
    f("cos", Func::Cos, (1, 1), "cos(2)"),
    f("tan", Func::Tan, (1, 1), "tan(2)"),
    f("asin", Func::Asin, (1, 1), "asin(0.5)"),
    f("acos", Func::Acos, (1, 1), "acos(0.5)"),
    f("atan", Func::Atan, (1, 1), "atan(2)"),
    f("sinh", Func::Sinh, (1, 1), "sinh(2)"),
    f("cosh", Func::Cosh, (1, 1), "cosh(2)"),
    f("tanh", Func::Tanh, (1, 1), "tanh(2)"),
    f("asinh", Func::Asinh, (1, 1), "asinh(2)"),
    f("acosh", Func::Acosh, (1, 1), "acosh(2)"),
    f("atanh", Func::Atanh, (1, 1), "atanh(0.5)"),
    f("log", Func::Log, (1, 2), "log(2) or log(base, 2)"),
    f("ln", Func::Ln, (1, 1), "ln(2)"),
    f("sqrt", Func::Sqrt, (1, 1), "sqrt(2)"),
    f("root", Func::Root, (2, 2), "root(3, 8)"),
    f("abs", Func::Abs, (1, 1), "abs(-2)"),
    f("arg", Func::Arg, (1, 1), "arg(1+i)"),
    f("conj", Func::Conj, (1, 1), "conj(1+i)"),
    f("nCr", Func::Ncr, (2, 2), "nCr(5, 2)"),
    f("nPr", Func::Npr, (2, 2), "nPr(5, 2)"),
    f("gcd", Func::Gcd, (2, 2), "gcd(12, 18)"),
    f("lcm", Func::Lcm, (2, 2), "lcm(4, 6)"),
    f("int", Func::Integral, (3, 3), "int(x^2, 0, 1)"),
    f("diff", Func::Derivative, (2, 2), "diff(x^2, 3)"),
    f("sum", Func::Sum, (3, 3), "sum(x^2, 1, 10)"),
    f("prod", Func::Product, (3, 3), "prod(x, 1, 5)"),
    f("ncr", Func::Ncr, (2, 2), "nCr(5, 2)"),
    f("npr", Func::Npr, (2, 2), "nPr(5, 2)"),
];

fn lookup(name: &str) -> Option<Token> {
    if let Some(signature) = FUNCS.iter().find(|s| s.name == name) {
        return Some(Token::Func(signature));
    }
    match name {
        "pi" => Some(Token::Name("pi")),
        "e" => Some(Token::Name("e")),
        "i" => Some(Token::Name("i")),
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
                        '+' | '-' | '*' | '/' | '^' | '(' | ')' | '!' | '%' | '√' | ',' | '∠' | '=' => {
                            Token::Sym(c)
                        }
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
        Token::Sym('=') => Err(parser.error("Use solve for an equation, like solve x^2=4")),
        Token::Sym(',') => Err(parser.error("A comma only belongs between function arguments")),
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
        let mut left = self.polar()?;
        loop {
            match self.peek() {
                Token::Num(_) if matches!(self.tokens[self.pos - 1].0, Token::Num(_)) => {
                    return Err(self.error("Missing operator between two numbers"));
                }
                Token::Num(_)
                | Token::Name(_)
                | Token::Var(_)
                | Token::Func(_)
                | Token::Sym('(' | '√') => {
                    left = Expr::Bin('*', Box::new(left), Box::new(self.polar()?));
                }
                _ => return Ok(left),
            }
        }
    }

    /// `r∠θ`
    fn polar(&mut self) -> Parsed {
        let size = self.power()?;
        if !self.eat('∠') {
            return Ok(size);
        }
        let angle = self.nested(Self::exponent)?;
        Ok(Expr::Bin('∠', Box::new(size), Box::new(angle)))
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
        for _ in 0..MAX_DEPTH {
            if self.eat('!') {
                expr = Expr::Factorial(Box::new(expr));
            } else if self.eat('%') {
                expr = Expr::Percent(Box::new(expr));
            } else {
                return Ok(expr);
            }
        }
        Err(self.error("Expression is nested too deeply"))
    }

    fn primary(&mut self) -> Parsed {
        let token = self.peek().clone();
        if token == Token::End {
            return Err(self.unexpected());
        }
        let expr = match token {
            Token::Num(n) => Expr::Num(Value::rational(n).into()),
            Token::Name("pi") => Expr::Num(Value::pi().into()),
            Token::Name("e") => Expr::Num(Value::e().into()),
            Token::Name("i") => Expr::Num(Complex::i()),
            Token::Name(_) => Expr::Ans,
            Token::Var(name) => Expr::Var(name),
            Token::Func(signature) => return self.call(signature),
            Token::Sym('(') => {
                self.pos += 1;
                return self.close_paren();
            }
            Token::Sym('√') => {
                self.pos += 1;
                return Ok(Expr::Call(
                    Func::Sqrt,
                    vec![self.nested(Self::primary)?],
                ));
            }
            _ => return Err(self.unexpected()),
        };
        self.pos += 1;
        Ok(expr)
    }

    fn call(&mut self, signature: &Signature) -> Parsed {
        self.pos += 1;
        if !self.eat('(') {
            return Err(self.error(format!(
                "{} needs parentheses, like {}",
                signature.name, signature.example
            )));
        }
        let mut args = vec![self.sum()?];
        while self.eat(',') {
            args.push(self.sum()?);
        }
        let (least, most) = signature.args;
        if !(least..=most).contains(&args.len()) {
            return Err(self.error(format!(
                "{} is written like {}",
                signature.name, signature.example
            )));
        }
        self.expect_close()?;
        Ok(Expr::Call(signature.func, args))
    }

    /// The rest of a parenthesised group. As on Casio, a `)` may be left off at the end.
    fn close_paren(&mut self) -> Parsed {
        let inner = self.sum()?;
        self.expect_close()?;
        Ok(inner)
    }

    fn expect_close(&mut self) -> Result<(), CalcError> {
        if self.eat(')') || self.peek() == &Token::End {
            Ok(())
        } else {
            Err(self.error("Expected ')'"))
        }
    }
}
