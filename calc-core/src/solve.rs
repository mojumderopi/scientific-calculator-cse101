//! Equations in x: exact where the equation is a polynomial, a numeric search otherwise.

use crate::calculus::Fast;
use crate::complex::Complex;
use crate::parser::{self, Expr};
use crate::value::Value;
use crate::{CalcError, Context, Env, eval};
use std::cmp::Ordering;

type Result<T> = std::result::Result<T, CalcError>;

/// Coefficients, constant term first.
type Poly = Vec<Value>;

const MAX_DEGREE: usize = 12;

#[derive(Debug)]
pub struct Solutions {
    pub roots: Vec<Complex>,
    /// False when a numeric search found one solution and there may be others.
    pub complete: bool,
}

/// Solves `left = right` (or `left = 0`) for x. A numeric search starts from `guess`.
pub fn solve(equation: &str, guess: &Value, context: &Context) -> Result<Solutions> {
    let (left, right) = equation.split_once('=').unwrap_or((equation, "0"));
    let left_expr = parser::parse(left)?;
    let right_expr = parser::parse(right).map_err(|mut error| {
        error.position = error.position.map(|at| at + left.chars().count() + 1);
        error
    })?;
    if !left_expr.uses_x() && !right_expr.uses_x() {
        return Err(CalcError::new("The equation needs an x to solve for"));
    }
    let env = Env::new(context);
    if let (Some(left), Some(right)) = (to_poly(&left_expr, &env)?, to_poly(&right_expr, &env)?) {
        let roots = polynomial_roots(add(left, scale(right, &Value::integer(-1))?)?)?;
        return Ok(Solutions {
            roots,
            complete: true,
        });
    }
    let difference = Expr::Bin('-', Box::new(left_expr), Box::new(right_expr));
    let root = search(&difference, guess.to_f64(), &env)?;
    Ok(Solutions {
        roots: vec![root.into()],
        complete: false,
    })
}

/// Distinct roots of a polynomial given constant term first: real ones in order, then complex.
pub fn polynomial_roots(mut p: Vec<Value>) -> Result<Vec<Complex>> {
    trim(&mut p);
    match p.len() {
        0 => return Err(CalcError::new("True for every x")),
        1 => return Err(CalcError::new("No solution")),
        _ => {}
    }
    let mut roots: Vec<Complex> = Vec::new();
    if p[0].is_zero() {
        roots.push(Complex::default());
        while p[0].is_zero() {
            p.remove(0);
        }
    }
    // Dividing by gcd(p, p') leaves each repeated root once
    let repeated = gcd(p.clone(), slope(&p)?)?;
    if repeated.len() > 1 {
        p = divide(p, &repeated)?.0;
    }
    while p.len() > 3 {
        let found = all_roots(&p)?;
        let fraction = found
            .iter()
            .filter(|z| z.is_real())
            .filter_map(|z| z.re.nearest_fraction(25))
            .find(|x| at(&p, x).is_ok_and(|y| y.is_zero()));
        let Some(x) = fraction else {
            roots.extend(found);
            p.clear();
            break;
        };
        // Divide out x - root exactly; a quadratic left at the end is solved exactly too
        p = divide(p, &vec![x.clone().neg(), Value::integer(1)])?.0;
        roots.push(x.into());
    }
    match p.as_slice() {
        [b, a] => roots.push(b.clone().neg().div(a.clone())?.into()),
        [c, b, a] => {
            let product = Value::integer(4).mul(a.clone())?.mul(c.clone())?;
            let root = Complex::from(b.clone().mul(b.clone())?.sub(product)?).sqrt()?;
            let double = Complex::from(a.clone().mul(Value::integer(2))?);
            let minus_b = Complex::from(b.clone().neg());
            roots.push(minus_b.clone().add(root.clone())?.div(double.clone())?);
            roots.push(minus_b.sub(root)?.div(double)?);
        }
        _ => {}
    }
    roots.sort_by(|a, b| {
        let by = |x: &Value, y: &Value| x.to_f64().total_cmp(&y.to_f64());
        b.is_real()
            .cmp(&a.is_real())
            .then(by(&a.re, &b.re))
            .then(by(&b.im, &a.im))
    });
    Ok(roots)
}

/// The expression as a polynomial in x, or `None` if it is something else.
fn to_poly(expr: &Expr, env: &Env) -> Result<Option<Poly>> {
    if !expr.uses_x() {
        let value = eval(expr, env, None)?.real("solve")?;
        return Ok(Some(vec![value]));
    }
    Ok(match expr {
        Expr::Var(_) => Some(vec![Value::default(), Value::integer(1)]),
        Expr::Neg(a) => match to_poly(a, env)? {
            Some(a) => Some(scale(a, &Value::integer(-1))?),
            None => None,
        },
        Expr::Bin(op, a, b) => {
            let (Some(a), Some(b)) = (to_poly(a, env)?, to_poly(b, env)?) else {
                return Ok(None);
            };
            match op {
                '+' => Some(add(a, b)?),
                '-' => Some(add(a, scale(b, &Value::integer(-1))?)?),
                '*' if a.len() + b.len() <= MAX_DEGREE + 2 => Some(multiply(&a, &b)?),
                '/' if b.len() == 1 => Some(scale(a, &b[0].clone().inv()?)?),
                '^' if b.len() == 1 => {
                    let power = b[0].to_integer().and_then(|n| usize::try_from(n).ok());
                    match power {
                        Some(n) if (a.len() - 1) * n <= MAX_DEGREE => {
                            let mut result = vec![Value::integer(1)];
                            for _ in 0..n {
                                result = multiply(&result, &a)?;
                            }
                            Some(result)
                        }
                        _ => None,
                    }
                }
                _ => None,
            }
        }
        _ => None,
    })
}

fn trim(p: &mut Poly) {
    while p.last().is_some_and(Value::is_zero) {
        p.pop();
    }
}

fn add(mut a: Poly, b: Poly) -> Result<Poly> {
    a.resize(a.len().max(b.len()), Value::default());
    for (x, y) in a.iter_mut().zip(b) {
        *x = x.clone().add(y)?;
    }
    Ok(a)
}

fn scale(a: Poly, by: &Value) -> Result<Poly> {
    a.into_iter().map(|x| x.mul(by.clone())).collect()
}

fn multiply(a: &Poly, b: &Poly) -> Result<Poly> {
    let mut product = vec![Value::default(); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            product[i + j] = product[i + j].clone().add(x.clone().mul(y.clone())?)?;
        }
    }
    Ok(product)
}

fn slope(p: &Poly) -> Result<Poly> {
    p.iter()
        .enumerate()
        .skip(1)
        .map(|(n, c)| c.clone().mul(Value::integer(n as i64)))
        .collect()
}

/// Quotient and remainder.
fn divide(mut a: Poly, b: &Poly) -> Result<(Poly, Poly)> {
    let lead = b.last().expect("the divisor is not zero").clone().inv()?;
    let mut quotient = vec![Value::default(); (a.len() + 1).saturating_sub(b.len())];
    while a.len() >= b.len() {
        let shift = a.len() - b.len();
        let factor = a[a.len() - 1].clone().mul(lead.clone())?;
        for (i, c) in b.iter().enumerate() {
            a[shift + i] = a[shift + i].clone().sub(c.clone().mul(factor.clone())?)?;
        }
        // cancels by construction, even if rounding left a trace
        a.pop();
        quotient[shift] = factor;
    }
    trim(&mut a);
    Ok((quotient, a))
}

fn gcd(mut a: Poly, mut b: Poly) -> Result<Poly> {
    while !b.is_empty() {
        let lead = b[b.len() - 1].clone().inv()?;
        b = scale(b, &lead)?;
        let remainder = divide(a, &b)?.1;
        a = b;
        b = remainder;
    }
    Ok(a)
}

fn at(p: &Poly, x: &Value) -> Result<Value> {
    p.iter()
        .rev()
        .try_fold(Value::default(), |sum, c| sum.mul(x.clone())?.add(c.clone()))
}

/// Durand-Kerner: improves all roots of a polynomial without repeated roots together.
fn all_roots(p: &Poly) -> Result<Vec<Complex>> {
    let lead = p[p.len() - 1].clone().inv()?;
    let monic: Vec<Complex> = scale(p.clone(), &lead)?
        .into_iter()
        .map(|c| c.approximate().into())
        .collect();
    let n = p.len() - 1;
    // A radius of the right order: the geometric mean of the roots' sizes
    let radius = monic[0].re.to_f64().abs().powf(1.0 / n as f64);
    let mut roots: Vec<Complex> = (0..n)
        .map(|k| {
            let turn = std::f64::consts::TAU * k as f64 / n as f64 + 0.4;
            Complex {
                re: Value::from_f64(radius * turn.cos(), 15).approximate(),
                im: Value::from_f64(radius * turn.sin(), 15).approximate(),
            }
        })
        .collect();
    for _ in 0..200 {
        let mut largest_change = 0.0f64;
        for i in 0..n {
            let z = roots[i].clone();
            let mut top = Complex::default();
            for c in monic.iter().rev() {
                top = top.mul(z.clone())?.add(c.clone())?;
            }
            let mut bottom = Complex::from(Value::integer(1));
            for (j, other) in roots.iter().enumerate() {
                if i != j {
                    bottom = bottom.mul(z.clone().sub(other.clone())?)?;
                }
            }
            let change = top.div(bottom)?;
            let size = z.clone().abs()?.to_f64().max(f64::MIN_POSITIVE);
            largest_change = largest_change.max(change.clone().abs()?.to_f64() / size);
            let next = z.sub(change)?;
            roots[i] = Complex {
                re: next.re.approximate(),
                im: next.im.approximate(),
            };
        }
        if largest_change < 1e-42 {
            return Ok(roots.into_iter().map(clean).collect());
        }
    }
    Err(CalcError::new("The roots could not be found"))
}

/// Drops a real or imaginary part that is only rounding noise.
fn clean(z: Complex) -> Complex {
    let (re, im) = (z.re.to_f64().abs(), z.im.to_f64().abs());
    let keep = |x: Value, size: f64| {
        if size < 1e-35 * (re + im) { Value::default() } else { x.settle() }
    };
    Complex {
        re: keep(z.re, re),
        im: keep(z.im, im),
    }
}

/// Looks outward from `guess` for a sign change, then sharpens the root to full precision.
fn search(f: &Expr, guess: f64, env: &Env) -> Result<Value> {
    let not_found = || {
        env.spend(0)
            .err()
            .unwrap_or_else(|| CalcError::new("No solution found near the starting value"))
    };
    let fast = Fast::new(f, env)?;
    let g = |x: f64| fast.at(x, env);
    let rough = bracket(&g, guess)
        .or_else(|| newton(&g, guess))
        .ok_or_else(not_found)?;

    // Secant steps with 50-digit numbers
    let slow = |x: &Value| eval(f, env, Some(&x.clone().into()))?.real("solve");
    let polish = || -> Result<Option<Value>> {
        let mut a = Value::from_f64(rough, 17);
        let nudge = Value::from_f64(rough.abs().max(1e-3) * 1e-13, 3);
        let mut b = a.clone().add(nudge)?.approximate();
        let mut fa = slow(&a)?;
        for _ in 0..8 {
            let fb = slow(&b)?;
            if fb.is_zero() {
                return Ok(Some(b.settle()));
            }
            let change = b.clone().sub(a)?.mul(fb.clone())?.div(fb.clone().sub(fa)?)?;
            let next = b.clone().sub(change.clone())?.approximate();
            (a, fa, b) = (b, fb, next);
            if change.to_f64().abs() < 1e-38 * b.to_f64().abs().max(1e-10) {
                return Ok(Some(b.settle()));
            }
        }
        Ok(None)
    };
    if let Ok(Some(root)) = polish()
        && (root.to_f64() - rough).abs() <= 1e-6 * rough.abs().max(1e-3)
    {
        return Ok(root);
    }
    // A root where the curve only touches zero: double precision gives about 7 digits
    Ok(Value::from_f64(rough, 7))
}

fn bracket(g: &impl Fn(f64) -> f64, guess: f64) -> Option<f64> {
    let start = g(guess);
    if start == 0.0 {
        return Some(guess);
    }
    let mut ends = [(guess, start), (guess, start)];
    let mut step = 0.01 * guess.abs().max(1.0);
    for _ in 0..500 {
        for (end, direction) in ends.iter_mut().zip([1.0, -1.0]) {
            let x = end.0 + direction * step;
            let y = g(x);
            if y == 0.0 {
                return Some(x);
            }
            if y.partial_cmp(&0.0) != end.1.partial_cmp(&0.0)
                && !y.is_nan()
                && !end.1.is_nan()
                && let Some(root) = bisect(g, *end, (x, y))
            {
                return Some(root);
            }
            *end = (x, y);
        }
        step *= 1.04;
    }
    None
}

/// `None` if the sign change is a jump or a pole, like tan at 90°.
fn bisect(g: &impl Fn(f64) -> f64, mut a: (f64, f64), mut b: (f64, f64)) -> Option<f64> {
    let limit = a.1.abs().min(b.1.abs());
    loop {
        let middle = (a.0 + b.0) / 2.0;
        if middle == a.0 || middle == b.0 {
            break;
        }
        let y = g(middle);
        match y.partial_cmp(&0.0)? {
            Ordering::Equal => return Some(middle),
            sign if Some(sign) == a.1.partial_cmp(&0.0) => a = (middle, y),
            _ => b = (middle, y),
        }
    }
    let best = if a.1.abs() < b.1.abs() { a } else { b };
    (best.1.abs() <= limit * 1e-3).then_some(best.0)
}

/// For roots without a sign change, such as cos(x) = 1.
fn newton(g: &impl Fn(f64) -> f64, mut x: f64) -> Option<f64> {
    for _ in 0..200 {
        let y = g(x);
        let h = 1e-6 * x.abs().max(1.0);
        let slope = (g(x + h) - g(x - h)) / (2.0 * h);
        if y.abs() < 1e-13 {
            return Some(x);
        }
        x -= y / slope;
        if !x.is_finite() {
            return None;
        }
    }
    None
}
