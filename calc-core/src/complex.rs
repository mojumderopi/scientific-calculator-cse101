//! Complex numbers `re + im·i` over exact or approximate values. Real numbers have `im` = 0.

use crate::value::Value;
use crate::{AngleMode, CalcError};

type Result<T> = std::result::Result<T, CalcError>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Complex {
    pub re: Value,
    pub im: Value,
}

impl From<Value> for Complex {
    fn from(re: Value) -> Self {
        Complex {
            re,
            im: Value::default(),
        }
    }
}

impl Complex {
    pub fn i() -> Complex {
        Complex {
            re: Value::default(),
            im: Value::integer(1),
        }
    }

    pub fn is_real(&self) -> bool {
        self.im.is_zero()
    }

    /// The value, if real; `name` says what needed it to be.
    pub(crate) fn real(self, name: &str) -> Result<Value> {
        if self.is_real() {
            Ok(self.re)
        } else {
            Err(CalcError::new(format!("{name} works with real numbers only")))
        }
    }

    pub fn neg(self) -> Complex {
        Complex {
            re: self.re.neg(),
            im: self.im.neg(),
        }
    }

    pub fn conj(self) -> Complex {
        Complex {
            re: self.re,
            im: self.im.neg(),
        }
    }

    pub fn add(self, other: Complex) -> Result<Complex> {
        Ok(Complex {
            re: self.re.add(other.re)?,
            im: self.im.add(other.im)?,
        })
    }

    pub fn sub(self, other: Complex) -> Result<Complex> {
        self.add(other.neg())
    }

    pub fn mul(self, other: Complex) -> Result<Complex> {
        if self.is_real() && other.is_real() {
            return Ok(self.re.mul(other.re)?.into());
        }
        let (a, b, c, d) = (self.re, self.im, other.re, other.im);
        Ok(Complex {
            re: a.clone().mul(c.clone())?.sub(b.clone().mul(d.clone())?)?,
            im: a.mul(d)?.add(b.mul(c)?)?,
        })
    }

    pub fn div(self, other: Complex) -> Result<Complex> {
        if other.is_real() {
            let inverse = other.re.inv()?;
            return Ok(Complex {
                re: self.re.mul(inverse.clone())?,
                im: self.im.mul(inverse)?,
            });
        }
        let size = other.clone().norm()?;
        self.mul(other.conj())?.div(size.into())
    }

    /// |z|²
    fn norm(self) -> Result<Value> {
        let im = self.im.clone().mul(self.im)?;
        self.re.clone().mul(self.re)?.add(im)
    }

    pub fn abs(self) -> Result<Value> {
        if self.is_real() {
            return Ok(self.re.abs());
        }
        self.norm()?.sqrt()
    }

    /// Angle in (-180°, 180°], in the given unit.
    pub fn arg(self, angle: AngleMode) -> Result<Value> {
        let half_turn = || Value::integer(-1).acos(angle);
        if self.re.is_zero() {
            let sign = match (self.im.is_zero(), self.im.is_negative()) {
                (true, _) => return Err(CalcError::new("0 has no angle")),
                (_, true) => -1,
                _ => 1,
            };
            return half_turn()?.div(Value::integer(2 * sign));
        }
        let base = self.im.clone().div(self.re.clone())?.atan(angle)?;
        match (self.re.is_negative(), self.im.is_negative()) {
            (false, _) => Ok(base),
            (true, false) => base.add(half_turn()?),
            (true, true) => base.sub(half_turn()?),
        }
    }

    pub fn from_polar(size: Value, angle: Value, mode: AngleMode) -> Result<Complex> {
        Ok(Complex {
            re: size.clone().mul(angle.clone().cos(mode)?)?,
            im: size.mul(angle.sin(mode)?)?,
        })
    }

    pub fn sqrt(self) -> Result<Complex> {
        if self.is_real() {
            return if self.re.is_negative() {
                Ok(Complex {
                    re: Value::default(),
                    im: self.re.neg().sqrt()?,
                })
            } else {
                Ok(self.re.sqrt()?.into())
            };
        }
        let size = self.clone().abs()?;
        let half = |x: Value| x.div(Value::integer(2))?.sqrt();
        let im = half(size.clone().sub(self.re.clone())?)?;
        Ok(Complex {
            re: half(size.add(self.re)?)?,
            im: if self.im.is_negative() { im.neg() } else { im },
        })
    }

    pub fn ln(self) -> Result<Complex> {
        if self.is_real() && !self.re.is_negative() {
            return Ok(self.re.ln()?.into());
        }
        Ok(Complex {
            re: self.clone().abs()?.ln()?,
            im: self.arg(AngleMode::Rad)?,
        })
    }

    /// With `real_only`, a power that is not a real number is an error.
    pub fn pow(self, exponent: Complex, real_only: bool) -> Result<Complex> {
        if self.is_real() && exponent.is_real() {
            let result = self.re.clone().pow(exponent.re.clone());
            if result.is_ok() || real_only || !self.re.is_negative() {
                return Ok(result?.into());
            }
        }
        if self == Complex::default() {
            return Err(CalcError::new("0 to a complex power is undefined"));
        }
        let whole = exponent.re.to_integer().filter(|_| exponent.is_real());
        if let Some(n) = whole.and_then(|n| i32::try_from(n).ok())
            && n.unsigned_abs() <= 1000
        {
            let mut result = Complex::from(Value::integer(1));
            for _ in 0..n.unsigned_abs() {
                result = result.mul(self.clone())?;
            }
            return if n < 0 {
                Complex::from(Value::integer(1)).div(result)
            } else {
                Ok(result)
            };
        }
        let log = self.ln()?.mul(exponent)?;
        Complex::from_polar(log.re.exp()?, log.im, AngleMode::Rad)
    }

    /// Joins the two parts; `wrap` brackets an imaginary part that is more than one number.
    fn join(&self, form: impl Fn(&Value) -> Option<String>, wrap: (&str, &str)) -> Option<String> {
        if self.is_real() {
            return form(&self.re);
        }
        let im = form(&self.im)?;
        let im = match im.as_str() {
            "1" => "i".to_string(),
            "-1" => "-i".to_string(),
            _ => {
                let (sign, size) = match im.strip_prefix('-') {
                    Some(size) if !size.contains(['+', '-']) => ("-", size),
                    _ => ("", im.as_str()),
                };
                if size.contains(['/', '+', '-']) {
                    format!("{sign}{}{size}{}i", wrap.0, wrap.1)
                } else {
                    im + "i"
                }
            }
        };
        if self.re.is_zero() {
            return Some(im);
        }
        let plus = if im.starts_with('-') { "" } else { "+" };
        Some(format!("{}{plus}{im}", form(&self.re)?))
    }

    pub fn to_decimal(&self) -> String {
        self.join(|x| Some(x.to_decimal()), ("(", ")"))
            .expect("decimals always exist")
    }

    pub fn to_exact(&self) -> Option<String> {
        self.join(Value::to_exact, ("(", ")"))
    }

    pub fn to_latex(&self) -> Option<String> {
        self.join(Value::to_latex, ("\\left(", "\\right)"))
    }

    /// Text that `from_saved` turns back into the same number.
    pub fn to_saved(&self) -> String {
        format!("{};{}", self.re.to_saved(), self.im.to_saved())
    }

    pub fn from_saved(text: &str) -> Result<Complex> {
        let parse = |text: &str| crate::evaluate_real(text, &crate::Context::default());
        let (re, im) = text.split_once(';').unwrap_or((text, "0"));
        Ok(Complex {
            re: Value::from_saved(re, parse)?,
            im: Value::from_saved(im, parse)?,
        })
    }

    /// `r∠θ` in decimals, for a number that is not real.
    pub fn to_polar(&self, angle: AngleMode) -> Result<String> {
        let size = self.clone().abs()?.to_decimal();
        Ok(format!("{size}∠{}", self.clone().arg(angle)?.to_decimal()))
    }
}
