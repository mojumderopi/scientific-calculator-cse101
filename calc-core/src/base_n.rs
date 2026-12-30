//! 32-bit integer arithmetic in binary, octal, decimal and hexadecimal.

use crate::CalcError;

type Result<T> = std::result::Result<T, CalcError>;

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Base {
    Bin = 2,
    Oct = 8,
    Dec = 10,
    Hex = 16,
}

/// Binary operators, loosest first, in the order most programming languages use.
const LEVELS: [&[&str]; 6] = [
    &["or", "|"],
    &["xor", "^"],
    &["and", "&"],
    &["<<", ">>"],
    &["+", "-"],
    &["*", "/", "mod", "%"],
];

/// Evaluates e.g. `FF and 0F` with numbers read in `base`.
pub fn base_n(input: &str, base: Base) -> Result<i32> {
    let mut parser = Parser {
        tokens: tokenize(input)?,
        pos: 0,
        base,
        depth: 0,
    };
    if parser.tokens.is_empty() {
        return Err(CalcError::new("Nothing to calculate"));
    }
    let value = parser.level(0)?;
    match parser.tokens.get(parser.pos) {
        None => Ok(value),
        Some((token, at)) => Err(CalcError::at(*at, format!("Unexpected '{token}'"))),
    }
}

/// Negative numbers show as two's complement except in decimal.
pub fn in_base(value: i32, base: Base) -> String {
    match base {
        Base::Bin => format!("{value:b}"),
        Base::Oct => format!("{value:o}"),
        Base::Dec => value.to_string(),
        Base::Hex => format!("{value:X}"),
    }
}

fn tokenize(input: &str) -> Result<Vec<(String, usize)>> {
    let chars: Vec<char> = input.chars().collect();
    if chars.len() > 500 {
        return Err(CalcError::new("Expression is too long (limit 500 characters)"));
    }
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let start = i;
        i += 1;
        match chars[start] {
            c if c.is_whitespace() => continue,
            c if c.is_ascii_alphanumeric() => {
                while chars.get(i).is_some_and(char::is_ascii_alphanumeric) {
                    i += 1;
                }
            }
            c @ ('<' | '>') if chars.get(i) == Some(&c) => i += 1,
            _ => {}
        }
        let token: String = chars[start..i].iter().collect();
        let token = match token.as_str() {
            "×" => "*".into(),
            "÷" => "/".into(),
            "−" => "-".into(),
            _ => token.to_ascii_lowercase(),
        };
        tokens.push((token, start));
    }
    Ok(tokens)
}

struct Parser {
    tokens: Vec<(String, usize)>,
    pos: usize,
    base: Base,
    depth: usize,
}

impl Parser {
    fn level(&mut self, level: usize) -> Result<i32> {
        let Some(operators) = LEVELS.get(level) else {
            return self.unary();
        };
        let mut left = self.level(level + 1)?;
        while let Some((token, at)) = self.tokens.get(self.pos).cloned()
            && operators.contains(&token.as_str())
        {
            self.pos += 1;
            let right = self.level(level + 1)?;
            left = apply(&token, left.into(), right.into())
                .map_err(|message| CalcError::at(at, message))?;
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<i32> {
        let Some((token, at)) = self.tokens.get(self.pos).cloned() else {
            return Err(CalcError::new("Expression is incomplete"));
        };
        if self.depth == 50 {
            return Err(CalcError::at(at, "Expression is nested too deeply"));
        }
        self.pos += 1;
        self.depth += 1;
        let value = match token.as_str() {
            "not" | "~" => Ok(!self.unary()?),
            // the lowest number, whose positive half does not fit
            "-" if self.base == Base::Dec && self.next_is("2147483648") => {
                self.pos += 1;
                Ok(i32::MIN)
            }
            "-" | "neg" => self
                .unary()?
                .checked_neg()
                .ok_or_else(|| CalcError::at(at, OUT_OF_RANGE)),
            "(" => {
                let inner = self.level(0)?;
                match self.tokens.get(self.pos) {
                    Some((token, _)) if token == ")" => self.pos += 1,
                    None => {}
                    Some((_, at)) => return Err(CalcError::at(*at, "Expected ')'")),
                }
                Ok(inner)
            }
            _ => self.number(&token, at),
        };
        self.depth -= 1;
        value
    }

    fn next_is(&self, text: &str) -> bool {
        self.tokens.get(self.pos).is_some_and(|(token, _)| token == text)
    }

    fn number(&self, token: &str, at: usize) -> Result<i32> {
        let radix = self.base as u32;
        if !token.chars().all(|c| c.is_digit(radix)) {
            return Err(CalcError::at(
                at,
                format!("'{token}' is not a base {radix} number"),
            ));
        }
        let value = i64::from_str_radix(token, radix).unwrap_or(i64::MAX);
        // FFFFFFFF means -1, but decimal numbers stay as written
        let limit: i64 = if self.base == Base::Dec { i32::MAX.into() } else { u32::MAX.into() };
        if value > limit {
            return Err(CalcError::at(at, OUT_OF_RANGE));
        }
        Ok(value as i32)
    }
}

const OUT_OF_RANGE: &str = "Out of range for a 32-bit number";

fn apply(operator: &str, a: i64, b: i64) -> std::result::Result<i32, &'static str> {
    let result = match operator {
        "or" | "|" => a | b,
        "xor" | "^" => a ^ b,
        "and" | "&" => a & b,
        "<<" | ">>" if !(0..32).contains(&b) => return Err("Shift by 0 to 31 places"),
        // bits shifted out of the top are lost, as in hardware
        "<<" => ((a as i32) << b).into(),
        ">>" => a >> b,
        "+" => a + b,
        "-" => a - b,
        "*" => a * b,
        _ if b == 0 => return Err("Cannot divide by zero"),
        "/" => a / b,
        _ => a % b,
    };
    result.try_into().map_err(|_| OUT_OF_RANGE)
}
