//! JavaScript bindings. Numbers arrive as text, so every field accepts an expression.

use crate::matrix::Matrix;
use crate::stats;
use crate::{AngleMode, Base, CalcError, Complex, Context, Quick, Value, evaluate_real, vector};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(getter_with_clone)]
#[derive(Clone)]
pub struct Answer {
    pub decimal: String,
    /// These two are `undefined` in JavaScript when only a decimal is known.
    pub exact: Option<String>,
    pub latex: Option<String>,
    /// `r∠θ`, for numbers that are not real.
    pub polar: Option<String>,
    /// For `Calculator.set`.
    pub saved: String,
}

/// What the functions here throw.
#[wasm_bindgen(getter_with_clone)]
pub struct Failure {
    pub message: String,
    /// Index of the character the problem is at.
    pub position: Option<u32>,
}

impl From<CalcError> for Failure {
    fn from(error: CalcError) -> Self {
        Failure {
            message: error.message,
            position: error.position.map(|at| at as u32),
        }
    }
}

type Result<T> = std::result::Result<T, Failure>;

#[wasm_bindgen(getter_with_clone)]
pub struct QuickAnswer {
    /// `value`, `roots` or `unit`
    pub kind: String,
    pub answers: Vec<Answer>,
    pub unit: Option<String>,
    /// False when an equation may have more solutions than the one found.
    pub complete: bool,
}

#[wasm_bindgen(getter_with_clone)]
pub struct Grid {
    pub cells: Vec<Answer>,
    pub cols: usize,
}

#[wasm_bindgen(getter_with_clone)]
pub struct Row {
    pub x: Answer,
    pub y: Option<Answer>,
    pub error: Option<String>,
}

#[wasm_bindgen(getter_with_clone)]
pub struct Named {
    pub name: String,
    pub answer: Answer,
}

#[wasm_bindgen(getter_with_clone)]
pub struct UnitInfo {
    pub quantity: String,
    pub name: String,
    pub symbol: String,
}

#[wasm_bindgen]
#[derive(Default)]
pub struct Calculator {
    context: Context,
}

#[wasm_bindgen]
impl Calculator {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Calculator {
        Calculator::default()
    }

    #[wasm_bindgen(js_name = setMode)]
    pub fn set_mode(&mut self, angle: AngleMode, complex: bool) {
        self.context.angle = angle;
        self.context.complex = complex;
    }

    /// Stores `saved` from an earlier answer in `Ans` or a variable.
    pub fn set(&mut self, name: &str, saved: &str) -> Result<()> {
        let value = Complex::from_saved(saved)?;
        if name == "Ans" {
            self.context.ans = value;
        } else if let Some(name) = name.chars().next() {
            self.context.vars.insert(name, value);
        }
        Ok(())
    }

    pub fn evaluate(&self, input: &str, preview: bool) -> Result<Answer> {
        Ok(self.answer(crate::evaluate(input, &self.effort(preview))?))
    }

    pub fn quick(&self, input: &str, preview: bool) -> Result<QuickAnswer> {
        let context = self.effort(preview);
        let (kind, answers, unit, complete) = match crate::quick(input, &context)? {
            Quick::Value(value) => ("value", vec![value], None, true),
            Quick::Roots(found) => ("roots", found.roots, None, found.complete),
            Quick::Converted(value, unit) => ("unit", vec![value.into()], Some(unit), true),
        };
        Ok(QuickAnswer {
            kind: kind.into(),
            answers: answers.into_iter().map(|x| self.answer(x)).collect(),
            unit: unit.map(String::from),
            complete,
        })
    }

    pub fn solve(&self, equation: &str, guess: &str) -> Result<QuickAnswer> {
        let found = crate::solve(equation, &self.number(guess)?, &self.context)?;
        Ok(QuickAnswer {
            kind: "roots".into(),
            answers: found.roots.into_iter().map(|x| self.answer(x)).collect(),
            unit: None,
            complete: found.complete,
        })
    }

    /// Coefficients from the highest power down.
    pub fn polynomial(&self, coefficients: Vec<String>) -> Result<Vec<Answer>> {
        let mut poly = self.numbers(coefficients)?;
        if poly[0].is_zero() {
            return Err(CalcError::new("The first coefficient must not be 0").into());
        }
        poly.reverse();
        let roots = crate::polynomial_roots(poly)?;
        Ok(roots.into_iter().map(|x| self.answer(x)).collect())
    }

    /// Each row is the coefficients of one equation, then its right side.
    pub fn linear(&self, cells: Vec<String>, cols: usize) -> Result<Vec<Answer>> {
        let equations = Matrix::new(self.numbers(cells)?, cols)?;
        Ok(self.answers(crate::solve_linear(&equations)?))
    }

    pub fn matrix(
        &self,
        operation: &str,
        a: Vec<String>,
        a_cols: usize,
        b: Vec<String>,
        b_cols: usize,
    ) -> Result<Grid> {
        let a = Matrix::new(self.numbers(a)?, a_cols)?;
        let b = || Matrix::new(self.numbers(b)?, b_cols).map_err(Failure::from);
        let result = match operation {
            "add" => a.add(&b()?)?,
            "subtract" => a.sub(&b()?)?,
            "multiply" => a.mul(&b()?)?,
            "determinant" => Matrix::new(vec![a.determinant()?], 1)?,
            "inverse" => a.inverse()?,
            "transpose" => a.transpose(),
            _ => a.rref()?,
        };
        Ok(Grid {
            cols: result.cols,
            cells: self.answers(result.cells),
        })
    }

    pub fn vector(&self, operation: &str, a: Vec<String>, b: Vec<String>) -> Result<Vec<Answer>> {
        let (a, b) = (self.numbers(a)?, self.numbers(b)?);
        let row = |cells: &[Value]| Matrix::new(cells.to_vec(), cells.len());
        Ok(self.answers(match operation {
            "add" => row(&a)?.add(&row(&b)?)?.cells,
            "subtract" => row(&a)?.sub(&row(&b)?)?.cells,
            "dot" => vec![vector::dot(&a, &b)?],
            "cross" => vector::cross(&a, &b)?,
            "magnitude" => vec![vector::magnitude(&a)?],
            _ => vec![vector::angle_between(&a, &b, self.context.angle)?],
        }))
    }

    pub fn table(&self, f: &str, start: &str, end: &str, step: &str) -> Result<Vec<Row>> {
        let rows = crate::table(f, start, end, step, &self.context)?;
        Ok(rows
            .into_iter()
            .map(|(x, y)| {
                let (y, error) = match y {
                    Ok(y) => (Some(self.answer(y)), None),
                    Err(error) => (None, Some(error.message)),
                };
                Row {
                    x: self.answer(x.into()),
                    y,
                    error,
                }
            })
            .collect())
    }

    pub fn summary(&self, data: Vec<String>) -> Result<Vec<Named>> {
        let results = stats::summary(&self.numbers(data)?)?;
        Ok(results
            .into_iter()
            .map(|(name, value)| Named {
                name: name.into(),
                answer: self.answer(value.into()),
            })
            .collect())
    }

    /// Coefficients from the constant term up, and r² last.
    pub fn regression(&self, x: Vec<String>, y: Vec<String>, degree: usize) -> Result<Vec<Answer>> {
        let (mut fit, r2) = stats::regression(&self.numbers(x)?, &self.numbers(y)?, degree)?;
        fit.push(r2);
        Ok(self.answers(fit))
    }

    /// The probability between two limits; a blank limit is infinity.
    #[wasm_bindgen(js_name = normalBetween)]
    pub fn normal_between(&self, lower: &str, upper: &str, mean: &str, sd: &str) -> Result<Answer> {
        let limit = |text: &str| match text.trim() {
            "" => Ok(None),
            text => self.number(text).map(Some),
        };
        let (lower, upper) = (limit(lower)?, limit(upper)?);
        let (mean, sd) = (self.number(mean)?, self.number(sd)?);
        let p = stats::normal_between(lower.as_ref(), upper.as_ref(), &mean, &sd)?;
        Ok(self.answer(p.into()))
    }

    #[wasm_bindgen(js_name = normalDensity)]
    pub fn normal_density(&self, x: &str, mean: &str, sd: &str) -> Result<Answer> {
        let (x, mean, sd) = (self.number(x)?, self.number(mean)?, self.number(sd)?);
        Ok(self.answer(stats::normal_density(&x, &mean, &sd)?.into()))
    }

    #[wasm_bindgen(js_name = inverseNormal)]
    pub fn inverse_normal(&self, p: &str, mean: &str, sd: &str) -> Result<Answer> {
        let (p, mean, sd) = (self.number(p)?, self.number(mean)?, self.number(sd)?);
        Ok(self.answer(stats::inverse_normal(&p, &mean, &sd)?.into()))
    }

    /// P(X = k) and P(X ≤ k)
    pub fn binomial(&self, trials: &str, p: &str, k: &str) -> Result<Vec<Answer>> {
        let (n, p, k) = (self.number(trials)?, self.number(p)?, self.number(k)?);
        let (exactly, at_most) = stats::binomial(&n, &p, &k)?;
        Ok(self.answers(vec![exactly, at_most]))
    }

    /// P(X = k) and P(X ≤ k)
    pub fn poisson(&self, mean: &str, k: &str) -> Result<Vec<Answer>> {
        let (exactly, at_most) = stats::poisson(&self.number(mean)?, &self.number(k)?)?;
        Ok(self.answers(vec![exactly, at_most]))
    }

    pub fn convert(&self, value: &str, from: &str, to: &str) -> Result<Answer> {
        Ok(self.answer(crate::convert(self.number(value)?, from, to)?.into()))
    }
}

impl Calculator {
    fn effort(&self, preview: bool) -> Context {
        let mut context = self.context.clone();
        if preview {
            context.effort = crate::PREVIEW_EFFORT;
        }
        context
    }

    /// A blank field counts as 0.
    fn number(&self, text: &str) -> Result<Value> {
        if text.trim().is_empty() {
            return Ok(Value::default());
        }
        evaluate_real(text, &self.context).map_err(|error| Failure {
            message: format!("In '{}': {}", text.trim(), error.message),
            position: None,
        })
    }

    fn numbers(&self, texts: Vec<String>) -> Result<Vec<Value>> {
        texts.iter().map(|text| self.number(text)).collect()
    }

    fn answer(&self, value: Complex) -> Answer {
        Answer {
            decimal: value.to_decimal(),
            exact: value.to_exact(),
            latex: value.to_latex(),
            polar: (!value.is_real())
                .then(|| value.to_polar(self.context.angle).ok())
                .flatten(),
            saved: value.to_saved(),
        }
    }

    fn answers(&self, values: Vec<Value>) -> Vec<Answer> {
        values.into_iter().map(|x| self.answer(x.into())).collect()
    }
}

/// The result in base 2, 8, 10 and 16.
#[wasm_bindgen(js_name = baseN)]
pub fn base_n(input: &str, base: Base) -> Result<Vec<String>> {
    let value = crate::base_n(input, base)?;
    Ok([Base::Bin, Base::Oct, Base::Dec, Base::Hex]
        .map(|base| crate::in_base(value, base))
        .into())
}

#[wasm_bindgen]
pub fn units() -> Vec<UnitInfo> {
    let info = |unit: &crate::Unit| UnitInfo {
        quantity: unit.quantity.into(),
        name: unit.name.into(),
        symbol: unit.symbols[0].into(),
    };
    crate::UNITS.iter().map(info).collect()
}
