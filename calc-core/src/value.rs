//! Numbers: exact where possible, otherwise 50-digit decimals.

use crate::{AngleMode, CalcError};
use dashu::base::{Abs, BitTest, Gcd, Signed, SquareRoot};
use dashu::float::DBig;
use dashu::integer::{IBig, UBig};
use dashu::rational::RBig;
use std::collections::BTreeMap;

type Result<T> = std::result::Result<T, CalcError>;

/// Working precision of approximate values, in decimal digits.
const PRECISION: usize = 50;
/// Digits shown to the user.
const SHOWN_DIGITS: usize = 15;
/// Results beyond 10^±this are reported as out of range.
const MAX_MAGNITUDE: i64 = 10_000;
/// Exact values bigger than these limits become approximate.
const MAX_BITS: usize = 16_384;
const MAX_TERMS: usize = 8;
const MAX_PI_POWER: i32 = 1000;

/// A calculator result.
///
/// `Exact` is a sum of `coefficient · √radicand · π^power` terms keyed by
/// `(radicand, power)`. Radicands are square-free and coefficients non-zero, so equal
/// numbers have equal maps and zero is the empty map.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Exact(BTreeMap<(u64, i32), RBig>),
    Approx(DBig),
}

fn magnitude(x: &DBig) -> i64 {
    x.repr().exponent() as i64 + x.repr().digits() as i64
}

/// 10^-40: approximate results this close (relatively) to an integer or to zero are
/// taken to be it, so `log(1000)` is 3 and `ln(e)-1` is 0.
fn tolerance() -> DBig {
    DBig::from_parts(IBig::ONE, -40)
}

fn approx(x: DBig) -> Value {
    if magnitude(&x) <= 30 {
        let nearest = x.round();
        if (&x - &nearest).abs() <= x.clone().abs() * tolerance() {
            return Value::rational(nearest.to_int().value().into());
        }
    }
    Value::Approx(x)
}

fn ratio(numerator: i64, denominator: u64) -> RBig {
    RBig::from_parts(numerator.into(), denominator.into())
}

fn float(x: &RBig, precision: usize) -> DBig {
    x.to_float(precision).value()
}

impl Default for Value {
    fn default() -> Self {
        Value::Exact(BTreeMap::new())
    }
}

impl Value {
    fn term(coefficient: RBig, radicand: u64, pi_power: i32) -> Value {
        if coefficient.is_zero() {
            return Value::default();
        }
        Value::Exact(BTreeMap::from([((radicand, pi_power), coefficient)]))
    }

    pub fn rational(x: RBig) -> Value {
        Value::term(x, 1, 0)
    }

    pub fn pi() -> Value {
        Value::term(RBig::ONE, 1, 1)
    }

    pub fn e() -> Value {
        Value::Approx(DBig::e(PRECISION))
    }

    fn is_zero(&self) -> bool {
        self == &Value::default()
    }

    /// The single term of an exact value, as (coefficient, radicand, power of π).
    fn single(&self) -> Option<(&RBig, u64, i32)> {
        match self {
            Value::Exact(terms) if terms.len() == 1 => {
                terms.iter().next().map(|(&(n, k), c)| (c, n, k))
            }
            _ => None,
        }
    }

    fn as_rational(&self) -> Option<RBig> {
        match self.single() {
            Some((c, 1, 0)) => Some(c.clone()),
            _ if self.is_zero() => Some(RBig::ZERO),
            _ => None,
        }
    }

    fn to_float(&self) -> DBig {
        let terms = match self {
            Value::Approx(x) => return x.clone(),
            Value::Exact(terms) if terms.is_empty() => return DBig::ZERO,
            Value::Exact(terms) => terms,
        };
        let mut precision = PRECISION * 2;
        loop {
            let mut sum = float(&RBig::ZERO, precision);
            let mut largest = i64::MIN;
            for (&(radicand, pi_power), coefficient) in terms {
                let mut x = float(coefficient, precision);
                if radicand != 1 {
                    x *= float(&radicand.into(), precision).sqrt();
                }
                if pi_power != 0 {
                    x *= DBig::pi(precision).powi(pi_power.into());
                }
                largest = largest.max(magnitude(&x));
                sum += x;
            }
            // Terms can cancel, as in (1-√2)^200. The sum is never 0, so retry with more digits.
            let lost = largest - magnitude(&sum);
            if sum != DBig::ZERO && lost <= (precision - PRECISION) as i64 {
                return sum.with_precision(PRECISION).value();
            }
            precision *= 2;
        }
    }

    pub fn is_negative(&self) -> bool {
        !self.is_zero() && self.to_float().is_negative()
    }

    /// Applies the size limits. Every operation that can grow a number ends here.
    fn limited(self) -> Result<Value> {
        match self {
            Value::Exact(ref terms) => {
                let too_big = terms.len() > MAX_TERMS
                    || terms.iter().any(|(&(_, k), c)| {
                        k.abs() > MAX_PI_POWER
                            || c.numerator().bit_len().max(c.denominator().bit_len()) > MAX_BITS
                    });
                if too_big {
                    Value::Approx(self.to_float()).limited()
                } else {
                    Ok(self)
                }
            }
            Value::Approx(ref x) if magnitude(x) > MAX_MAGNITUDE => Err(too_large()),
            Value::Approx(ref x) if magnitude(x) < -MAX_MAGNITUDE => Err(too_small()),
            _ => Ok(self),
        }
    }

    pub fn neg(self) -> Value {
        match self {
            Value::Exact(terms) => Value::Exact(terms.into_iter().map(|(k, c)| (k, -c)).collect()),
            Value::Approx(x) => Value::Approx(-x),
        }
    }

    pub fn add(self, other: Value) -> Result<Value> {
        if let (Value::Exact(a), Value::Exact(b)) = (&self, &other) {
            let mut sum = a.clone();
            for (key, c) in b {
                *sum.entry(*key).or_insert(RBig::ZERO) += c;
            }
            sum.retain(|_, c| !c.is_zero());
            return Value::Exact(sum).limited();
        }
        let (a, b) = (self.to_float(), other.to_float());
        let sum = &a + &b;
        if sum.clone().abs() <= a.abs().max(b.abs()) * tolerance() {
            return Ok(Value::default());
        }
        approx(sum).limited()
    }

    pub fn sub(self, other: Value) -> Result<Value> {
        self.add(other.neg())
    }

    pub fn mul(self, other: Value) -> Result<Value> {
        if self.is_zero() || other.is_zero() {
            return Ok(Value::default());
        }
        self.mul_exact(&other)
            .unwrap_or_else(|| approx(self.to_float() * other.to_float()))
            .limited()
    }

    /// `None` if either side is approximate or a radicand no longer fits.
    fn mul_exact(&self, other: &Value) -> Option<Value> {
        let (Value::Exact(a), Value::Exact(b)) = (self, other) else {
            return None;
        };
        let mut product: BTreeMap<_, RBig> = BTreeMap::new();
        for (&(m, j), c) in a {
            for (&(n, k), d) in b {
                // √m·√n = g·√(m/g · n/g), which keeps the radicand square-free
                let g = m.gcd(n);
                let radicand = (m / g).checked_mul(n / g)?;
                *product.entry((radicand, j + k)).or_insert(RBig::ZERO) += c * d * RBig::from(g);
            }
        }
        product.retain(|_, c| !c.is_zero());
        Some(Value::Exact(product))
    }

    pub fn div(self, other: Value) -> Result<Value> {
        self.mul(other.inv()?)
    }

    fn inv(self) -> Result<Value> {
        if self.is_zero() {
            return Err(CalcError::new("Cannot divide by zero"));
        }
        if let Some((c, n, k)) = self.single() {
            return Value::term(RBig::ONE / (c * RBig::from(n)), n, -k).limited();
        }
        // Rationalise a+b as (a-b)/(a²-b²), e.g. 1/(1+√2) = √2-1
        if let Value::Exact(terms) = &self {
            let parts: Vec<_> = terms.iter().collect();
            if let [(&(m, j), c), (&(n, k), d)] = parts[..]
                && j == k
            {
                let a = Value::term(c.clone(), m, j);
                let b = Value::term(d.clone(), n, k);
                let difference = a.clone().sub(b.clone())?;
                let squares = a.clone().mul(a)?.sub(b.clone().mul(b)?)?;
                return difference.mul(squares.inv()?);
            }
        }
        approx(float(&RBig::ONE, PRECISION) / self.to_float()).limited()
    }

    pub fn pow(self, exponent: Value) -> Result<Value> {
        if self.is_zero() {
            return if exponent.is_zero() {
                Err(CalcError::new("0^0 is undefined"))
            } else if exponent.is_negative() {
                Err(CalcError::new("Cannot divide by zero"))
            } else {
                Ok(self)
            };
        }

        let rational = exponent.as_rational();
        if let Some(e) = &rational
            && let Ok(n) = i32::try_from(e.numerator().clone())
        {
            if e.is_int() && self.power_stays_small(n) {
                let power = self.pow_int(n.unsigned_abs())?;
                return if n < 0 { power.inv() } else { Ok(power) };
            }
            if e.denominator() == &UBig::from(2u8) && !self.is_negative() {
                return self.sqrt()?.pow(Value::rational(n.into()));
            }
        }

        // A negative base has a real power only for p/q with q odd: (-8)^(1/3) = -2
        let negative = self.is_negative();
        let odd = |x: &UBig| x.bit(0);
        if negative && !rational.as_ref().is_some_and(|e| odd(e.denominator())) {
            return Err(CalcError::new(
                "A negative number to this power is not a real number",
            ));
        }
        let log = self.to_float().abs().ln() * exponent.to_float();
        // ln(10^10000) ≈ 23026; checked first because exp of a huge number never finishes
        if log.clone().abs() > DBig::from(23_026) {
            return Err(if log.is_negative() { too_small() } else { too_large() });
        }
        let power = approx(log.exp());
        let flip = negative && rational.is_some_and(|e| e.numerator().bit(0));
        Ok(if flip { power.neg() } else { power })
    }

    fn power_stays_small(&self, n: i32) -> bool {
        let Value::Exact(terms) = self else {
            return false;
        };
        let bits = terms
            .values()
            .map(|c| c.numerator().bit_len().max(c.denominator().bit_len()))
            .max();
        bits.unwrap_or(0).saturating_mul(n.unsigned_abs() as usize) <= MAX_BITS
    }

    fn pow_int(self, mut n: u32) -> Result<Value> {
        let mut result = Value::rational(RBig::ONE);
        let mut square = self;
        while n > 0 {
            if n & 1 == 1 {
                result = result.mul(square.clone())?;
            }
            n >>= 1;
            if n > 0 {
                square = square.clone().mul(square)?;
            }
        }
        Ok(result)
    }

    pub fn sqrt(self) -> Result<Value> {
        if self.is_zero() {
            return Ok(self);
        }
        if self.is_negative() {
            return Err(CalcError::new(
                "Square root of a negative number is not a real number",
            ));
        }
        if let Some((c, 1, k)) = self.single()
            && k % 2 == 0
            && let Some((c, n)) = sqrt_rational(c)
        {
            return Ok(Value::term(c, n, k / 2));
        }
        Ok(approx(self.to_float().sqrt()))
    }

    pub fn factorial(self) -> Result<Value> {
        let n = self
            .as_rational()
            .filter(RBig::is_int)
            .filter(|n| !n.is_negative())
            .ok_or_else(|| CalcError::new("Factorial needs a whole number, 0 or more"))?;
        match u32::try_from(n.numerator().clone()) {
            Ok(n) if n <= 1000 => {
                let product = (1..=n).fold(IBig::ONE, |product, i| product * i);
                Ok(Value::rational(product.into()))
            }
            _ => Err(CalcError::new("Factorial is limited to 1000!")),
        }
    }

    pub fn ln(self) -> Result<Value> {
        self.require_positive("ln")?;
        Ok(approx(self.to_float().ln()))
    }

    pub fn log10(self) -> Result<Value> {
        self.require_positive("log")?;
        Ok(approx(self.to_float().log10()))
    }

    fn require_positive(&self, name: &str) -> Result<()> {
        if self.is_zero() || self.is_negative() {
            return Err(CalcError::new(format!("{name} needs a number above 0")));
        }
        Ok(())
    }

    pub fn sin(self, mode: AngleMode) -> Result<Value> {
        self.sine(mode, false)
    }

    pub fn cos(self, mode: AngleMode) -> Result<Value> {
        self.sine(mode, true)
    }

    pub fn tan(self, mode: AngleMode) -> Result<Value> {
        let cos = self.clone().cos(mode)?;
        if cos.is_zero() {
            return Err(CalcError::new("tan is undefined at this angle"));
        }
        self.sin(mode)?.div(cos)
    }

    /// sin, or cos when `quarter_turn` is set.
    fn sine(self, mode: AngleMode, quarter_turn: bool) -> Result<Value> {
        if let Some(mut turns) = self.exact_turns(mode) {
            if quarter_turn {
                turns += ratio(1, 4);
            }
            let turns = &turns - RBig::from(turns.floor());
            let steps = &turns * RBig::from(24);
            if steps.is_int() {
                return sin_of_step(i64::try_from(steps.numerator().clone()).unwrap());
            }
            return Ok(approx(float(&turns, PRECISION).sin_unit(1)));
        }
        let x = self.to_float();
        if magnitude(&x) > 30 {
            return Err(CalcError::new("Angle is too large"));
        }
        Ok(approx(match (mode.per_turn(), quarter_turn) {
            (Some(unit), false) => x.sin_unit(unit),
            (Some(unit), true) => x.cos_unit(unit),
            (None, false) => x.sin(),
            (None, true) => x.cos(),
        }))
    }

    /// This angle in full turns, if that is an exact fraction.
    fn exact_turns(&self, mode: AngleMode) -> Option<RBig> {
        match mode.per_turn() {
            Some(unit) => Some(self.as_rational()? / RBig::from(unit)),
            None if self.is_zero() => Some(RBig::ZERO),
            None => match self.single() {
                Some((c, 1, 1)) => Some(c / RBig::from(2)),
                _ => None,
            },
        }
    }

    pub fn asin(self, mode: AngleMode) -> Result<Value> {
        for step in -6..=6 {
            if sin_of_step(step)? == self {
                return Ok(from_steps(step, mode));
            }
        }
        let x = self.require_unit_range("asin")?;
        Ok(approx(match mode.per_turn() {
            Some(unit) => x.asin_unit(unit),
            None => x.asin(),
        }))
    }

    pub fn acos(self, mode: AngleMode) -> Result<Value> {
        for step in 0..=12 {
            if sin_of_step(step + 6)? == self {
                return Ok(from_steps(step, mode));
            }
        }
        let x = self.require_unit_range("acos")?;
        Ok(approx(match mode.per_turn() {
            Some(unit) => x.acos_unit(unit),
            None => x.acos(),
        }))
    }

    pub fn atan(self, mode: AngleMode) -> Result<Value> {
        for step in -5..=5 {
            if sin_of_step(step)?.div(sin_of_step(step + 6)?)? == self {
                return Ok(from_steps(step, mode));
            }
        }
        let x = self.to_float();
        Ok(approx(match mode.per_turn() {
            Some(unit) => x.atan_unit(unit),
            None => x.atan(),
        }))
    }

    fn require_unit_range(&self, name: &str) -> Result<DBig> {
        let x = self.to_float();
        if x.clone().abs() > DBig::ONE {
            return Err(CalcError::new(format!(
                "{name} needs a number from -1 to 1"
            )));
        }
        Ok(x)
    }

    /// Decimal form, rounded to 15 significant digits: `0.3`, `-12.5`, `6.02e23`.
    pub fn to_decimal(&self) -> String {
        if self.is_zero() {
            return "0".into();
        }
        let x = self.to_float().with_precision(SHOWN_DIGITS).value();
        let sign = if x.is_negative() { "-" } else { "" };
        let all_digits = x.repr().significand().clone().abs().to_string();
        let exponent = x.repr().exponent() as i64 + all_digits.len() as i64 - 1;
        let digits = all_digits.trim_end_matches('0');
        let point = exponent + 1;
        if !(-5..=SHOWN_DIGITS as i64).contains(&point) {
            let (first, rest) = digits.split_at(1);
            let dot = if rest.is_empty() { "" } else { "." };
            format!("{sign}{first}{dot}{rest}e{exponent}")
        } else if point <= 0 {
            format!("{sign}0.{}{digits}", "0".repeat(-point as usize))
        } else if digits.len() <= point as usize {
            let zeros = "0".repeat(point as usize - digits.len());
            format!("{sign}{digits}{zeros}")
        } else {
            let (whole, fraction) = digits.split_at(point as usize);
            format!("{sign}{whole}.{fraction}")
        }
    }

    /// Exact form for the S⇔D toggle: `3/10`, `√2/2`, `3π/4`. `None` if only a decimal is known.
    pub fn to_exact(&self) -> Option<String> {
        let Value::Exact(terms) = self else {
            return None;
        };
        if terms.is_empty() {
            return Some("0".into());
        }
        // One common denominator: L·π^m
        let denominator = terms.values().fold(UBig::ONE, |lcm, c| {
            &lcm / (&lcm).gcd(c.denominator()) * c.denominator()
        });
        let lowest = terms.keys().map(|&(_, k)| k).min().unwrap_or(0).min(0);

        let mut parts: Vec<_> = terms.iter().collect();
        parts.sort_by_key(|(_, c)| c.is_negative());
        let mut top = String::new();
        for &(&(radicand, pi_power), c) in &parts {
            let scaled = c * RBig::from(denominator.clone());
            let symbols = match radicand {
                1 => pi_text(pi_power - lowest),
                n => format!("√{n}{}", pi_text(pi_power - lowest)),
            };
            if c.is_negative() {
                top.push('-');
            } else if !top.is_empty() {
                top.push('+');
            }
            let size = scaled.numerator().clone().abs();
            if symbols.is_empty() || size != IBig::ONE {
                top += &size.to_string();
            }
            top += &symbols;
        }

        let bottom = match (denominator == UBig::ONE, lowest) {
            (true, 0) => return Some(top),
            (true, _) => pi_text(-lowest),
            (false, 0) => denominator.to_string(),
            (false, _) => format!("({denominator}{})", pi_text(-lowest)),
        };
        Some(if parts.len() > 1 {
            format!("({top})/{bottom}")
        } else {
            format!("{top}/{bottom}")
        })
    }
}

fn pi_text(power: i32) -> String {
    match power {
        0 => String::new(),
        1 => "π".into(),
        k => format!("π^{k}"),
    }
}

fn too_large() -> CalcError {
    CalcError::new("Result is too large")
}

fn too_small() -> CalcError {
    CalcError::new("Result is too close to zero")
}

/// √x as (coefficient, square-free radicand), or `None` if that is too hard to find.
fn sqrt_rational(x: &RBig) -> Option<(RBig, u64)> {
    // √(p/q) = √(p·q)/q
    let (p, q) = x.clone().into_parts();
    let product = UBig::try_from(p).ok()? * &q;
    let over_q = |root: UBig| RBig::from_parts(root.into(), q.clone());

    let root = product.sqrt();
    if &root * &root == product {
        return Some((over_q(root), 1));
    }
    let mut rest = u128::try_from(product).ok()?;
    let mut outside = 1u128;
    let mut d = 2;
    while d * d <= rest {
        // shortcut: gives a decimal when a radicand stays above 10^8, raise if that matters
        if d > 10_000 {
            return None;
        }
        while rest % (d * d) == 0 {
            rest /= d * d;
            outside *= d;
        }
        d += 1;
    }
    Some((over_q(outside.into()), rest as u64))
}

/// sin of `step`·15°, where the exact values are.
fn sin_of_step(step: i64) -> Result<Value> {
    let half_root = |n| Value::term(ratio(1, 2), n, 0);
    let quarter_root = |n| Value::term(ratio(1, 4), n, 0);
    match step.rem_euclid(24) {
        s @ 13.. => Ok(sin_of_step(s - 12)?.neg()),
        s @ 7.. => sin_of_step(12 - s),
        0 => Ok(Value::default()),
        1 => quarter_root(6).sub(quarter_root(2)),
        2 => Ok(half_root(1)),
        3 => Ok(half_root(2)),
        4 => Ok(half_root(3)),
        5 => quarter_root(6).add(quarter_root(2)),
        _ => Ok(Value::rational(RBig::ONE)),
    }
}

/// `step`·15° in the current angle unit.
fn from_steps(step: i64, mode: AngleMode) -> Value {
    match mode.per_turn() {
        Some(unit) => Value::rational(ratio(step * unit as i64, 24)),
        None => Value::term(ratio(step, 12), 1, 1),
    }
}
