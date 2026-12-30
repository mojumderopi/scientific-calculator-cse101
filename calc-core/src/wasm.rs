//! JavaScript bindings.

use crate::{AngleMode, Context};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(getter_with_clone)]
pub struct Answer {
    pub decimal: String,
    /// `undefined` in JavaScript when only a decimal is known.
    pub exact: Option<String>,
}

/// Throws a JavaScript `Error` with a readable message if the input is invalid.
#[wasm_bindgen]
pub fn evaluate(input: &str, angle: AngleMode) -> Result<Answer, JsError> {
    let context = Context {
        angle,
        ..Context::default()
    };
    let value = crate::evaluate(input, &context)?;
    Ok(Answer {
        decimal: value.to_decimal(),
        exact: value.to_exact(),
    })
}
