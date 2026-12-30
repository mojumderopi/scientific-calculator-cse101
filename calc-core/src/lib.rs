//! Calculator engine: evaluates Casio-style expressions with exact results where possible.

mod parser;
mod value;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub use value::Value;

use parser::{Expr, Func};
use std::collections::BTreeMap;
use std::fmt;

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum AngleMode {
    #[default]
    Deg,
    Rad,
    Grad,
}

impl AngleMode {
    /// Units in a full turn; `None` for radians, where it is irrational.
    fn per_turn(self) -> Option<usize> {
        match self {
            AngleMode::Deg => Some(360),
            AngleMode::Grad => Some(400),
            AngleMode::Rad => None,
        }
    }
}

/// What an expression is evaluated against. `evaluate` never changes it, so live
/// previews are safe; the caller stores the result in `ans` when the user presses `=`.
#[derive(Clone, Debug, Default)]
pub struct Context {
    pub angle: AngleMode,
    pub ans: Value,
    /// `A`–`F`, `x` and `y`.
    pub vars: BTreeMap<char, Value>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CalcError {
    pub message: String,
    /// Character index in the input, when the problem is at one place.
    pub position: Option<usize>,
}

impl CalcError {
    fn new(message: impl Into<String>) -> Self {
        CalcError {
            message: message.into(),
            position: None,
        }
    }

    fn at(position: usize, message: impl Into<String>) -> Self {
        CalcError {
            message: message.into(),
            position: Some(position),
        }
    }
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CalcError {}

pub fn evaluate(input: &str, context: &Context) -> Result<Value, CalcError> {
    eval(&parser::parse(input)?, context)
}

fn eval(expr: &Expr, context: &Context) -> Result<Value, CalcError> {
    match expr {
        Expr::Num(value) => Ok(value.clone()),
        Expr::Ans => Ok(context.ans.clone()),
        Expr::Var(name) => context
            .vars
            .get(name)
            .cloned()
            .ok_or_else(|| CalcError::new(format!("{name} has no value yet"))),
        Expr::Neg(x) => Ok(eval(x, context)?.neg()),
        Expr::Factorial(x) => eval(x, context)?.factorial(),
        Expr::Percent(x) => binary('/', eval(x, context)?, Value::rational(100.into())),
        Expr::Bin(op, a, b) => {
            let (a, b) = (eval(a, context)?, eval(b, context)?);
            binary(*op, a, b)
        }
        Expr::Call(func, x) => call(*func, eval(x, context)?, context.angle),
    }
}

// Kept out of `eval` so its stack frame stays small: it recurses once per operator.
#[inline(never)]
fn binary(op: char, a: Value, b: Value) -> Result<Value, CalcError> {
    match op {
        '+' => a.add(b),
        '-' => a.sub(b),
        '*' => a.mul(b),
        '/' => a.div(b),
        _ => a.pow(b),
    }
}

#[inline(never)]
fn call(func: Func, x: Value, angle: AngleMode) -> Result<Value, CalcError> {
    match func {
        Func::Sin => x.sin(angle),
        Func::Cos => x.cos(angle),
        Func::Tan => x.tan(angle),
        Func::Asin => x.asin(angle),
        Func::Acos => x.acos(angle),
        Func::Atan => x.atan(angle),
        Func::Log => x.log10(),
        Func::Ln => x.ln(),
        Func::Sqrt => x.sqrt(),
    }
}
