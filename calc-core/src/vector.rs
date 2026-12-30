//! Vectors of two or three (or more) exact components.

use crate::value::Value;
use crate::{AngleMode, CalcError};

type Result<T> = std::result::Result<T, CalcError>;

pub fn dot(a: &[Value], b: &[Value]) -> Result<Value> {
    if a.len() != b.len() {
        return Err(CalcError::new("Both vectors must have the same length"));
    }
    a.iter()
        .zip(b)
        .try_fold(Value::default(), |sum, (x, y)| sum.add(x.clone().mul(y.clone())?))
}

pub fn cross(a: &[Value], b: &[Value]) -> Result<Vec<Value>> {
    let (3, 3) = (a.len(), b.len()) else {
        return Err(CalcError::new("The cross product needs three components"));
    };
    (0..3)
        .map(|i| {
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            let left = a[j].clone().mul(b[k].clone())?;
            left.sub(a[k].clone().mul(b[j].clone())?)
        })
        .collect()
}

pub fn magnitude(a: &[Value]) -> Result<Value> {
    dot(a, a)?.sqrt()
}

pub fn angle_between(a: &[Value], b: &[Value], mode: AngleMode) -> Result<Value> {
    let sizes = magnitude(a)?.mul(magnitude(b)?)?;
    if sizes.is_zero() {
        return Err(CalcError::new("A zero vector has no direction"));
    }
    dot(a, b)?.div(sizes)?.acos(mode)
}
