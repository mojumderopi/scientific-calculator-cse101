//! Calculator engine: evaluates Casio-style expressions with exact results where possible.

mod base_n;
mod calculus;
mod complex;
mod matrix;
mod parser;
mod solve;
mod stats;
mod units;
mod value;
pub mod vector;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub use base_n::{Base, base_n, in_base};
pub use complex::Complex;
pub use matrix::{Matrix, solve_linear};
pub use solve::{Solutions, polynomial_roots, solve};
pub use stats::{binomial, inverse_normal, normal_between, normal_density, poisson, regression, summary};
pub use units::{UNITS, Unit, convert, convert_text};
pub use value::Value;

use parser::{Expr, Func};
use std::cell::Cell;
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

/// How much work one calculation may do, in steps of roughly 0.1 µs.
pub const FULL_EFFORT: u32 = 20_000_000;
/// For live previews, which run on every key press.
pub const PREVIEW_EFFORT: u32 = 3_000_000;

/// What an expression is evaluated against. `evaluate` never changes it, so live
/// previews are safe; the caller stores the result in `ans` when the user presses `=`.
#[derive(Clone, Debug)]
pub struct Context {
    pub angle: AngleMode,
    /// Allows `i` and results that are not real numbers.
    pub complex: bool,
    pub ans: Complex,
    /// `A`–`F`, `x` and `y`.
    pub vars: BTreeMap<char, Complex>,
    pub effort: u32,
}

impl Default for Context {
    fn default() -> Self {
        Context {
            angle: AngleMode::default(),
            complex: false,
            ans: Complex::default(),
            vars: BTreeMap::new(),
            effort: FULL_EFFORT,
        }
    }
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

pub fn evaluate(input: &str, context: &Context) -> Result<Complex, CalcError> {
    eval(&parser::parse(input)?, &Env::new(context), None)
}

/// Evaluates something that has to be a real number, like a matrix cell or a data point.
pub fn evaluate_real(input: &str, context: &Context) -> Result<Value, CalcError> {
    evaluate(input, context)?.real("This")
}

pub enum Quick {
    Value(Complex),
    Roots(Solutions),
    Converted(Value, &'static str),
}

/// Anything a person might type: `2+3=`, `5 km to mi`, `x^2=4` or `solve cos(x)=x`.
pub fn quick(input: &str, context: &Context) -> Result<Quick, CalcError> {
    let input = input.strip_suffix('=').unwrap_or(input);
    let start = input.len() - input.trim_start().len();
    let word = input.get(start..start + 5).unwrap_or_default();
    let equation = if word.eq_ignore_ascii_case("solve") {
        Some(start + 5)
    } else {
        input.contains('=').then_some(0)
    };
    if let Some(skip) = equation {
        return solve(&input[skip..], &Value::default(), context)
            .map(Quick::Roots)
            .map_err(|mut error| {
                error.position = error.position.map(|at| at + skip);
                error
            });
    }
    if let Some(converted) = convert_text(input, context) {
        return converted.map(|(value, unit)| Quick::Converted(value, unit));
    }
    evaluate(input, context).map(Quick::Value)
}

/// `f(x)` for x from `start` to `end`. A row where f is undefined holds its error.
#[allow(clippy::type_complexity)]
pub fn table(
    f: &str,
    start: &str,
    end: &str,
    step: &str,
    context: &Context,
) -> Result<Vec<(Value, Result<Complex, CalcError>)>, CalcError> {
    let expr = parser::parse(f)?;
    let end = evaluate_real(end, context)?;
    let step = evaluate_real(step, context)?;
    let mut x = evaluate_real(start, context)?;
    let rows = end.sub(x.clone())?.div(step.clone())?.to_f64();
    if !(0.0..200.0).contains(&rows) {
        return Err(CalcError::new(
            "Check start, end and step: a table has 1 to 200 rows",
        ));
    }
    let env = Env::new(context);
    let mut table = Vec::new();
    for _ in 0..=rows as usize {
        let y = eval(&expr, &env, Some(&x.clone().into()));
        table.push((x.clone(), y));
        x = x.add(step.clone())?;
    }
    Ok(table)
}

/// The context plus the work left before giving up.
struct Env<'a> {
    context: &'a Context,
    effort: Cell<u32>,
}

impl<'a> Env<'a> {
    fn new(context: &'a Context) -> Self {
        Env {
            context,
            effort: Cell::new(context.effort),
        }
    }

    fn spend(&self, steps: u32) -> Result<(), CalcError> {
        // stays used up once it reaches 0, so `spend(0)` tells whether that happened
        let left = self.effort.get().checked_sub(steps).filter(|&left| left > 0);
        self.effort.set(left.unwrap_or(0));
        left.map(|_| ())
            .ok_or_else(|| CalcError::new("This takes too long to calculate"))
    }
}

/// `x` is the bound variable inside an integral, sum, table or equation.
fn eval(expr: &Expr, env: &Env, x: Option<&Complex>) -> Result<Complex, CalcError> {
    env.spend(100)?;
    match expr {
        Expr::Num(value) if !value.is_real() && !env.context.complex => {
            Err(CalcError::new("i needs Complex mode"))
        }
        Expr::Num(value) => Ok(value.clone()),
        Expr::Ans => Ok(env.context.ans.clone()),
        Expr::Var(name) => x
            .filter(|_| *name == 'x')
            .or_else(|| env.context.vars.get(name))
            .cloned()
            .ok_or_else(|| CalcError::new(format!("{name} has no value yet"))),
        Expr::Neg(a) => Ok(eval(a, env, x)?.neg()),
        Expr::Factorial(a) => Ok(eval(a, env, x)?.real("Factorial")?.factorial()?.into()),
        Expr::Percent(a) => binary('/', eval(a, env, x)?, Value::integer(100).into(), env),
        Expr::Bin(op, a, b) => {
            let (a, b) = (eval(a, env, x)?, eval(b, env, x)?);
            binary(*op, a, b, env)
        }
        Expr::Call(func, args) => match func {
            Func::Integral | Func::Derivative | Func::Sum | Func::Product => {
                calculus::call(*func, args, env, x)
            }
            _ => {
                let first = eval(&args[0], env, x)?;
                let second = args.get(1).map(|arg| eval(arg, env, x)).transpose()?;
                call(*func, first, second, env)
            }
        },
    }
}

// Kept out of `eval` so its stack frame stays small: it recurses once per operator.
#[inline(never)]
fn binary(op: char, a: Complex, b: Complex, env: &Env) -> Result<Complex, CalcError> {
    match op {
        '+' => a.add(b),
        '-' => a.sub(b),
        '*' => a.mul(b),
        '/' => a.div(b),
        '∠' => {
            if !env.context.complex {
                return Err(CalcError::new("∠ needs Complex mode"));
            }
            env.spend(5000)?;
            Complex::from_polar(a.real("∠")?, b.real("∠")?, env.context.angle)
        }
        _ => {
            env.spend(2000)?;
            a.pow(b, !env.context.complex)
        }
    }
}

#[inline(never)]
fn call(func: Func, a: Complex, b: Option<Complex>, env: &Env) -> Result<Complex, CalcError> {
    env.spend(5000)?;
    let angle = env.context.angle;
    match func {
        Func::Abs => return Ok(a.abs()?.into()),
        Func::Arg => return Ok(a.arg(angle)?.into()),
        Func::Conj => return Ok(a.conj()),
        Func::Sqrt if env.context.complex => return a.sqrt(),
        Func::Ln if env.context.complex => return a.ln(),
        _ => {}
    }
    let a = a.real("This function")?;
    let b = b.map(|b| b.real("This function")).transpose()?;
    let result = match (func, b) {
        (Func::Sin, _) => a.sin(angle),
        (Func::Cos, _) => a.cos(angle),
        (Func::Tan, _) => a.tan(angle),
        (Func::Asin, _) => a.asin(angle),
        (Func::Acos, _) => a.acos(angle),
        (Func::Atan, _) => a.atan(angle),
        (Func::Sinh, _) => a.sinh(),
        (Func::Cosh, _) => a.cosh(),
        (Func::Tanh, _) => a.tanh(),
        (Func::Asinh, _) => a.asinh(),
        (Func::Acosh, _) => a.acosh(),
        (Func::Atanh, _) => a.atanh(),
        (Func::Log, Some(x)) => x.ln()?.div(a.ln()?),
        (Func::Log, None) => a.log10(),
        (Func::Ln, _) => a.ln(),
        (Func::Root, Some(x)) => x.pow(a.inv()?),
        (Func::Ncr, Some(r)) => a.choose(r, true),
        (Func::Npr, Some(r)) => a.choose(r, false),
        (Func::Gcd, Some(b)) => a.gcd(b),
        (Func::Lcm, Some(b)) => a.lcm(b),
        _ => a.sqrt(),
    };
    Ok(result?.into())
}
