//! Integrals, derivatives, sums and products.

use crate::complex::Complex;
use crate::parser::{Expr, Func};
use crate::value::Value;
use crate::{AngleMode, CalcError, Env, eval};
use dashu::rational::RBig;

type Result<T> = std::result::Result<T, CalcError>;

/// `args` are the body in x, then the point or limits. The body binds its own x;
/// the limits see the x from outside.
pub(crate) fn call(func: Func, args: &[Expr], env: &Env, x: Option<&Complex>) -> Result<Complex> {
    let limits = args[1..]
        .iter()
        .map(|arg| eval(arg, env, x)?.real("A limit"))
        .collect::<Result<Vec<_>>>()?;
    match func {
        Func::Integral => {
            let f = Fast::new(&args[0], env)?;
            integrate(|x| f.at(x, env), &limits[0], &limits[1])
                .map_err(|error| env.spend(0).err().unwrap_or(error))
                .map(Complex::from)
        }
        Func::Derivative => derivative(&args[0], &limits[0], env).map(Complex::from),
        _ => {
            let bound = |value: &Value| {
                let n = value.to_integer().and_then(|n| i64::try_from(n).ok());
                n.ok_or_else(|| CalcError::new("sum and prod need whole-number limits"))
            };
            let (first, last) = (bound(&limits[0])?, bound(&limits[1])?);
            if first > last {
                return Err(CalcError::new("The upper limit is below the lower limit"));
            }
            let is_sum = matches!(func, Func::Sum);
            let mut total = Complex::from(Value::integer(!is_sum as i64));
            for n in first..=last {
                env.spend(500)?;
                let term = eval(&args[0], env, Some(&Value::integer(n).into()))?;
                total = if is_sum { total.add(term)? } else { total.mul(term)? };
            }
            Ok(total)
        }
    }
}

/// Central differences with 50-digit numbers, extrapolated once: the error is about 1e-60.
fn derivative(body: &Expr, at: &Value, env: &Env) -> Result<Value> {
    // integrals have about 14 digits, so the tiny step below would vanish and give 0
    if body.uses_x() && body.has_integral() {
        return Err(CalcError::new("diff cannot have an integral inside it"));
    }
    let f = |x: Value| eval(body, env, Some(&x.into()))?.real("diff");
    let digits = at.to_f64().abs().max(1.0).log10() as i32;
    let step = Value::integer(10).pow(Value::integer((digits - 15).into()))?;
    let half = step.clone().div(Value::integer(2))?;

    let middle = f(at.clone())?;
    let left = f(at.clone().sub(step.clone())?)?;
    let right = f(at.clone().add(step.clone())?)?;
    let from_left = middle.clone().sub(left.clone())?.div(step.clone())?.to_f64();
    let from_right = right.clone().sub(middle.clone())?.div(step.clone())?.to_f64();
    if (from_left - from_right).abs() > 1e-6 * from_left.abs().max(from_right.abs()).max(1e-6) {
        return Err(CalcError::new("The function has no derivative at this point"));
    }
    let wide = right.sub(left)?.div(step.clone())?.div(Value::integer(2))?;
    let narrow = f(at.clone().add(half.clone())?)?
        .sub(f(at.clone().sub(half)?)?)?
        .div(step)?;
    let slope = Value::integer(4).mul(narrow)?.sub(wide)?.div(Value::integer(3))?;
    slope.rounded(25, middle.to_f64().abs().max(1.0))
}

/// An expression in x prepared for quick machine-precision evaluation: integrals and
/// equation searches need thousands of points. NaN means undefined.
pub(crate) enum Fast<'a> {
    Const(f64),
    X,
    Neg(Box<Fast<'a>>),
    Bin(char, Box<Fast<'a>>, Box<Fast<'a>>),
    Call(Func, Box<Fast<'a>>, Option<Box<Fast<'a>>>),
    /// Anything rare enough to leave to the full evaluator.
    Slow(&'a Expr),
}

impl<'a> Fast<'a> {
    pub fn new(expr: &'a Expr, env: &Env) -> Result<Self> {
        if !expr.uses_x() {
            return Ok(Fast::Const(eval(expr, env, None)?.real("This")?.to_f64()));
        }
        let boxed = |expr: &'a Expr| Fast::new(expr, env).map(Box::new);
        Ok(match expr {
            Expr::Var(_) => Fast::X,
            Expr::Neg(a) => Fast::Neg(boxed(a)?),
            Expr::Percent(a) => Fast::Bin('/', boxed(a)?, Box::new(Fast::Const(100.0))),
            Expr::Bin(op @ ('+' | '-' | '*' | '/' | '^'), a, b) => {
                Fast::Bin(*op, boxed(a)?, boxed(b)?)
            }
            Expr::Call(
                func @ (Func::Sin
                | Func::Cos
                | Func::Tan
                | Func::Asin
                | Func::Acos
                | Func::Atan
                | Func::Sinh
                | Func::Cosh
                | Func::Tanh
                | Func::Asinh
                | Func::Acosh
                | Func::Atanh
                | Func::Log
                | Func::Ln
                | Func::Sqrt
                | Func::Abs),
                args,
            ) => Fast::Call(*func, boxed(&args[0])?, args.get(1).map(boxed).transpose()?),
            _ => Fast::Slow(expr),
        })
    }

    pub fn at(&self, x: f64, env: &Env) -> f64 {
        if env.spend(1).is_err() {
            return f64::NAN;
        }
        match self {
            Fast::Const(value) => *value,
            Fast::X => x,
            Fast::Neg(a) => -a.at(x, env),
            Fast::Bin(op, a, b) => {
                let (a, b) = (a.at(x, env), b.at(x, env));
                match op {
                    '+' => a + b,
                    '-' => a - b,
                    '*' => a * b,
                    '/' => a / b,
                    _ => real_power(a, b),
                }
            }
            Fast::Call(func, a, b) => {
                let a = a.at(x, env);
                let unit = match env.context.angle {
                    AngleMode::Deg => 180.0 / std::f64::consts::PI,
                    AngleMode::Rad => 1.0,
                    AngleMode::Grad => 200.0 / std::f64::consts::PI,
                };
                match func {
                    Func::Sin => (a / unit).sin(),
                    Func::Cos => (a / unit).cos(),
                    Func::Tan => (a / unit).tan(),
                    Func::Asin => a.asin() * unit,
                    Func::Acos => a.acos() * unit,
                    Func::Atan => a.atan() * unit,
                    Func::Sinh => a.sinh(),
                    Func::Cosh => a.cosh(),
                    Func::Tanh => a.tanh(),
                    Func::Asinh => a.asinh(),
                    Func::Acosh => a.acosh(),
                    Func::Atanh => a.atanh(),
                    Func::Ln => a.ln(),
                    Func::Sqrt => a.sqrt(),
                    Func::Abs => a.abs(),
                    _ => match b {
                        Some(b) => b.at(x, env).ln() / a.ln(),
                        None => a.log10(),
                    },
                }
            }
            Fast::Slow(expr) => RBig::try_from(x)
                .ok()
                .and_then(|x| eval(expr, env, Some(&Value::rational(x).into())).ok())
                .and_then(|y| y.real("").ok())
                .map_or(f64::NAN, |y| y.to_f64()),
        }
    }
}

/// Like `powf`, but odd roots of negative numbers are real: (-8)^(1/3) = -2.
fn real_power(a: f64, b: f64) -> f64 {
    let power = a.powf(b);
    if !power.is_nan() || a.is_nan() || b.is_nan() {
        return power;
    }
    for q in [3.0, 5.0, 7.0, 9.0] {
        let p = b * q;
        if (p - p.round()).abs() < 1e-12 {
            let sign = if p.round() % 2.0 == 0.0 { 1.0 } else { -1.0 };
            return sign * (-a).powf(b);
        }
    }
    f64::NAN
}

// Gauss-Kronrod 7-15 nodes and weights, from QUADPACK
#[allow(clippy::excessive_precision)]
const NODES: [f64; 8] = [
    0.991455371120812639206854697526329,
    0.949107912342758524526189684047851,
    0.864864423359769072789712788640926,
    0.741531185599394439863864773280788,
    0.586087235467691130294144691693013,
    0.405845151377397166906606412076961,
    0.207784955007898467600689403773245,
    0.0,
];
#[allow(clippy::excessive_precision)]
const KRONROD: [f64; 8] = [
    0.022935322010529224963732008058970,
    0.063092092629978553290700663189204,
    0.104790010322250183839876322541518,
    0.140653259715525918745189590510238,
    0.169004726639267902826583426598550,
    0.190350578064785409913256402421014,
    0.204432940075298892414161999234649,
    0.209482141084727828012999174891714,
];
#[allow(clippy::excessive_precision)]
const GAUSS: [f64; 4] = [
    0.129484966168869693270611432679082,
    0.279705391489276667901467771423780,
    0.381830050505118944950369775488975,
    0.417959183673469387755102040816327,
];

struct Piece {
    from: f64,
    to: f64,
    sum: f64,
    /// ∫|f|, the scale that rounding errors are measured against
    size: f64,
    error: f64,
}

fn piece(g: &impl Fn(f64) -> f64, from: f64, to: f64) -> Piece {
    let (middle, half) = ((from + to) / 2.0, (to - from) / 2.0);
    let (mut kronrod, mut gauss, mut size) = (0.0, 0.0, 0.0);
    for (i, node) in NODES.iter().enumerate() {
        let (left, right) = if *node == 0.0 {
            (g(middle), 0.0)
        } else {
            (g(middle - half * node), g(middle + half * node))
        };
        kronrod += KRONROD[i] * (left + right);
        size += KRONROD[i] * (left.abs() + right.abs());
        if i % 2 == 1 {
            gauss += GAUSS[i / 2] * (left + right);
        }
    }
    let difference = (kronrod - gauss).abs();
    // QUADPACK's estimate: the Kronrod sum is far better than its distance to the Gauss sum
    let error = if size > 0.0 {
        size * (200.0 * difference / size).powf(1.5).min(1.0)
    } else {
        0.0
    };
    Piece {
        from,
        to,
        sum: kronrod * half,
        size: size * half,
        error: error * half,
    }
}

/// Adaptive integration that reports only the digits its error estimate supports.
fn integrate(f: impl Fn(f64) -> f64, from: &Value, to: &Value) -> Result<Value> {
    if from == to {
        return Ok(Value::default());
    }
    let (a, b) = (from.to_f64(), to.to_f64());
    // x = a + (b-a)·t²(3-2t) flattens endpoint singularities such as 1/√x at 0
    let g = |t: f64| f(a + (b - a) * t * t * (3.0 - 2.0 * t)) * (b - a) * 6.0 * t * (1.0 - t);

    let mut pieces: Vec<Piece> = (0..10)
        .map(|i| piece(&g, i as f64 / 10.0, (i + 1) as f64 / 10.0))
        .collect();
    let total = |pieces: &[Piece], part: fn(&Piece) -> f64| pieces.iter().map(part).sum::<f64>();
    for _ in 0..1500 {
        let error = total(&pieces, |p| p.error);
        let size = total(&pieces, |p| p.size);
        if !size.is_finite() {
            return Err(CalcError::new(
                "The function is not defined everywhere between the limits",
            ));
        }
        if error <= 1e-14 * size {
            break;
        }
        let worst = (0..pieces.len())
            .max_by(|&i, &j| pieces[i].error.total_cmp(&pieces[j].error))
            .expect("there are always pieces");
        let Piece { from, to, .. } = pieces[worst];
        let middle = (from + to) / 2.0;
        if middle <= from || middle >= to {
            break;
        }
        pieces[worst] = piece(&g, from, middle);
        pieces.push(piece(&g, middle, to));
    }

    let sum = total(&pieces, |p| p.sum);
    let size = total(&pieces, |p| p.size);
    let error = total(&pieces, |p| p.error).max(2e-15 * size);
    if error > 1e-6 * size {
        return Err(CalcError::new("The integral does not settle on a value"));
    }
    if sum.abs() <= 10.0 * error {
        return Ok(Value::default());
    }
    let digits = (sum.abs() / error).log10().floor().clamp(1.0, 14.0);
    let value = Value::from_f64(sum, digits as usize);
    // 0.33333333333333 is 1/3, as Casio shows it: a chance match to 13 digits with such
    // small numbers has odds of about one in a hundred million
    let fraction = (digits >= 13.0).then(|| value.nearest_fraction(13)).flatten();
    let small = |x: &RBig| x.numerator().to_f64().value().abs() * x.denominator().to_f64().value() < 1e5;
    Ok(fraction
        .filter(|x| x.as_rational().is_some_and(|x| small(&x)))
        .unwrap_or(value))
}
