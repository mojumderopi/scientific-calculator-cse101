//! Statistics on exact data, and probability distributions.

use crate::CalcError;
use crate::matrix::{Matrix, solve_linear};
use crate::value::Value;
use std::f64::consts::SQRT_2;

type Result<T> = std::result::Result<T, CalcError>;

fn sum(values: impl Iterator<Item = Result<Value>>) -> Result<Value> {
    values.fold(Ok(Value::default()), |total, x| total?.add(x?))
}

fn square(x: &Value) -> Result<Value> {
    x.clone().mul(x.clone())
}

fn count(n: usize) -> Value {
    Value::integer(n as i64)
}

fn median(sorted: &[Value]) -> Result<Value> {
    let half = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        return Ok(sorted[half].clone());
    }
    sorted[half - 1].clone().add(sorted[half].clone())?.div(count(2))
}

/// Named results for one variable. Quartiles are medians of each half, as on Casio.
pub fn summary(data: &[Value]) -> Result<Vec<(&'static str, Value)>> {
    if data.is_empty() {
        return Err(CalcError::new("Enter at least one value"));
    }
    let n = data.len();
    let total = sum(data.iter().cloned().map(Ok))?;
    let squares = sum(data.iter().map(square))?;
    let mean = total.clone().div(count(n))?;
    let spread = squares.clone().sub(total.clone().mul(mean.clone())?)?;
    let mut sorted = data.to_vec();
    sorted.sort_by(|a, b| a.to_f64().total_cmp(&b.to_f64()));

    let variance = spread.clone().div(count(n))?;
    let mut results = vec![
        ("n", count(n)),
        ("Mean", mean),
        ("Sum", total),
        ("Sum of squares", squares),
        ("Population variance", variance.clone()),
        ("Population standard deviation", variance.sqrt()?),
    ];
    if n > 1 {
        let variance = spread.div(count(n - 1))?;
        results.push(("Sample variance", variance.clone()));
        results.push(("Sample standard deviation", variance.sqrt()?));
    }
    results.push(("Minimum", sorted[0].clone()));
    if n > 1 {
        results.push(("Lower quartile", median(&sorted[..n / 2])?));
    }
    results.push(("Median", median(&sorted)?));
    if n > 1 {
        results.push(("Upper quartile", median(&sorted[n.div_ceil(2)..])?));
    }
    results.push(("Maximum", sorted[n - 1].clone()));
    Ok(results)
}

/// Least-squares coefficients, constant term first, and r².
pub fn regression(xs: &[Value], ys: &[Value], degree: usize) -> Result<(Vec<Value>, Value)> {
    if xs.len() != ys.len() {
        return Err(CalcError::new("x and y need the same number of values"));
    }
    if xs.len() <= degree {
        return Err(CalcError::new(format!("Enter at least {} points", degree + 1)));
    }
    let power = |x: &Value, n: usize| (0..n).try_fold(count(1), |p, _| p.mul(x.clone()));
    let mut cells = Vec::new();
    for row in 0..=degree {
        for col in 0..=degree {
            cells.push(sum(xs.iter().map(|x| power(x, row + col)))?);
        }
        cells.push(sum(xs
            .iter()
            .zip(ys)
            .map(|(x, y)| power(x, row)?.mul(y.clone())))?);
    }
    let fit = solve_linear(&Matrix::new(cells, degree + 2)?)
        .map_err(|_| CalcError::new("The x values are too alike to fit a curve"))?;

    let mean = sum(ys.iter().cloned().map(Ok))?.div(count(ys.len()))?;
    let total = sum(ys.iter().map(|y| square(&y.clone().sub(mean.clone())?)))?;
    let left_over = sum(xs.iter().zip(ys).map(|(x, y)| {
        let fitted = sum(fit
            .iter()
            .enumerate()
            .map(|(n, c)| c.clone().mul(power(x, n)?)))?;
        square(&y.clone().sub(fitted)?)
    }))?;
    let r2 = if total.is_zero() {
        count(1)
    } else {
        count(1).sub(left_over.div(total)?)?
    };
    Ok((fit, r2))
}

fn z_score(x: &Value, mean: &Value, deviation: &Value) -> Result<Value> {
    if deviation.is_zero() || deviation.is_negative() {
        return Err(CalcError::new("The standard deviation must be above 0"));
    }
    x.clone().sub(mean.clone())?.div(deviation.clone())
}

/// Height of the normal curve at x.
pub fn normal_density(x: &Value, mean: &Value, deviation: &Value) -> Result<Value> {
    let z = z_score(x, mean, deviation)?;
    let top = square(&z)?.div(count(2))?.neg().exp()?;
    top.div(count(2).mul(Value::pi())?.sqrt()?.mul(deviation.clone())?)
}

/// P(Z > z)
fn upper_tail(z: f64) -> f64 {
    libm::erfc(z / SQRT_2) / 2.0
}

/// Probability between two limits; `None` is infinity.
pub fn normal_between(
    lower: Option<&Value>,
    upper: Option<&Value>,
    mean: &Value,
    deviation: &Value,
) -> Result<Value> {
    let z = |x: Option<&Value>, infinity: f64| match x {
        Some(x) => Ok(z_score(x, mean, deviation)?.to_f64()),
        None => z_score(mean, mean, deviation).map(|_| infinity),
    };
    let (a, b) = (z(lower, f64::NEG_INFINITY)?, z(upper, f64::INFINITY)?);
    if a > b {
        return Err(CalcError::new("The lower limit is above the upper limit"));
    }
    // Subtract the small tails, not numbers close to 1
    let p = if a > 0.0 {
        upper_tail(a) - upper_tail(b)
    } else if b < 0.0 {
        upper_tail(-b) - upper_tail(-a)
    } else {
        1.0 - upper_tail(b) - upper_tail(-a)
    };
    Ok(Value::from_f64(p, 13))
}

/// The x with probability `p` below it.
pub fn inverse_normal(p: &Value, mean: &Value, deviation: &Value) -> Result<Value> {
    z_score(mean, mean, deviation)?;
    let below = p.to_f64();
    let above = count(1).sub(p.clone())?.to_f64();
    if below <= 0.0 || above <= 0.0 {
        return Err(CalcError::new("The probability must be between 0 and 1"));
    }
    // Search in the smaller tail, where the numbers are most precise
    let tail = below.min(above);
    let (mut low, mut high) = (0.0, 40.0);
    for _ in 0..200 {
        let middle = (low + high) / 2.0;
        if upper_tail(middle) > tail {
            low = middle;
        } else {
            high = middle;
        }
    }
    let z = if below < above { -low } else { low };
    Value::from_f64(z, 13).mul(deviation.clone())?.add(mean.clone())
}

fn whole(x: &Value, name: &str) -> Result<i64> {
    x.to_integer()
        .and_then(|n| i64::try_from(n).ok())
        .filter(|n| (0..=5000).contains(n))
        .ok_or_else(|| CalcError::new(format!("{name} must be a whole number from 0 to 5000")))
}

/// Adds up terms where each is the one before times `ratio(k)`: gives P(X = k) and P(X ≤ k).
fn chances(first: Value, last: i64, ratio: impl Fn(i64) -> Result<Value>) -> Result<(Value, Value)> {
    let (mut term, mut total) = (first.clone(), first);
    for k in 1..=last {
        term = term.mul(ratio(k)?)?;
        total = total.add(term.clone())?;
    }
    Ok((term, total))
}

pub fn binomial(trials: &Value, p: &Value, k: &Value) -> Result<(Value, Value)> {
    let n = whole(trials, "Trials")?;
    let k = whole(k, "Successes")?;
    let fail = count(1).sub(p.clone())?;
    if p.is_negative() || fail.is_negative() {
        return Err(CalcError::new("The probability must be from 0 to 1"));
    }
    if k > n {
        return Err(CalcError::new("Successes cannot be more than trials"));
    }
    if fail.is_zero() {
        let sure = Value::integer((k == n) as i64);
        return Ok((sure.clone(), sure));
    }
    let start = if n == 0 {
        count(1)
    } else {
        fail.clone().approximate().pow(Value::integer(n))?
    };
    let odds = p.clone().div(fail)?.approximate();
    chances(start, k, |i| {
        Value::integer(n - i + 1).div(Value::integer(i))?.mul(odds.clone())
    })
}

pub fn poisson(mean: &Value, k: &Value) -> Result<(Value, Value)> {
    if mean.is_zero() || mean.is_negative() {
        return Err(CalcError::new("The mean must be above 0"));
    }
    let k = whole(k, "Events")?;
    let mean = mean.clone().approximate();
    chances(mean.clone().neg().exp()?, k, |i| {
        mean.clone().div(Value::integer(i))
    })
}
