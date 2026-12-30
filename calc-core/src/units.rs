//! Unit conversion with exact factors.

use crate::value::Value;
use crate::{CalcError, Context, evaluate_real};

type Result<T> = std::result::Result<T, CalcError>;

pub struct Unit {
    pub quantity: &'static str,
    pub name: &'static str,
    /// The first is shown; all are accepted when typing.
    pub symbols: &'static [&'static str],
    /// How many of the quantity's base unit this is, as an expression.
    factor: &'static str,
    /// Added after multiplying; only temperatures need it.
    offset: &'static str,
}

const fn unit(
    quantity: &'static str,
    name: &'static str,
    symbols: &'static [&'static str],
    factor: &'static str,
) -> Unit {
    Unit {
        quantity,
        name,
        symbols,
        factor,
        offset: "0",
    }
}

pub static UNITS: &[Unit] = &[
    unit("Length", "metre", &["m", "metre", "metres", "meter", "meters"], "1"),
    unit("Length", "kilometre", &["km", "kilometre", "kilometres", "kilometer", "kilometers"], "1000"),
    unit("Length", "centimetre", &["cm", "centimetre", "centimetres", "centimeter", "centimeters"], "0.01"),
    unit("Length", "millimetre", &["mm", "millimetre", "millimetres", "millimeter", "millimeters"], "0.001"),
    unit("Length", "micrometre", &["µm", "um", "micron", "microns"], "1e-6"),
    unit("Length", "nanometre", &["nm"], "1e-9"),
    unit("Length", "inch", &["in", "inch", "inches"], "0.0254"),
    unit("Length", "foot", &["ft", "foot", "feet"], "0.3048"),
    unit("Length", "yard", &["yd", "yard", "yards"], "0.9144"),
    unit("Length", "mile", &["mi", "mile", "miles"], "1609.344"),
    unit("Length", "nautical mile", &["nmi", "nautical mile", "nautical miles"], "1852"),
    unit("Length", "light-year", &["ly", "light-year", "light-years"], "9460730472580800"),
    unit("Area", "square metre", &["m²", "m2", "m^2"], "1"),
    unit("Area", "square kilometre", &["km²", "km2", "km^2"], "1000000"),
    unit("Area", "square centimetre", &["cm²", "cm2", "cm^2"], "0.0001"),
    unit("Area", "hectare", &["ha", "hectare", "hectares"], "10000"),
    unit("Area", "acre", &["ac", "acre", "acres"], "4046.8564224"),
    unit("Area", "square foot", &["ft²", "ft2", "ft^2", "sq ft"], "0.09290304"),
    unit("Area", "square inch", &["in²", "in2", "in^2", "sq in"], "0.00064516"),
    unit("Area", "square mile", &["mi²", "mi2", "mi^2", "sq mi"], "2589988.110336"),
    unit("Volume", "litre", &["L", "l", "litre", "litres", "liter", "liters"], "1"),
    unit("Volume", "millilitre", &["mL", "ml"], "0.001"),
    unit("Volume", "cubic metre", &["m³", "m3", "m^3"], "1000"),
    unit("Volume", "cubic centimetre", &["cm³", "cm3", "cm^3", "cc"], "0.001"),
    unit("Volume", "US gallon", &["gal", "gallon", "gallons", "US gal"], "3.785411784"),
    unit("Volume", "UK gallon", &["UK gal", "imp gal"], "4.54609"),
    unit("Volume", "US pint", &["pt", "pint", "pints"], "0.473176473"),
    unit("Volume", "US cup", &["cup", "cups"], "0.2365882365"),
    unit("Volume", "US fluid ounce", &["fl oz"], "0.0295735295625"),
    unit("Volume", "cubic foot", &["ft³", "ft3", "ft^3"], "28.316846592"),
    unit("Mass", "kilogram", &["kg", "kilogram", "kilograms"], "1"),
    unit("Mass", "gram", &["g", "gram", "grams"], "0.001"),
    unit("Mass", "milligram", &["mg"], "1e-6"),
    unit("Mass", "tonne", &["t", "tonne", "tonnes"], "1000"),
    unit("Mass", "pound", &["lb", "lbs", "pound", "pounds"], "0.45359237"),
    unit("Mass", "ounce", &["oz", "ounce", "ounces"], "0.028349523125"),
    unit("Mass", "stone", &["st", "stone"], "6.35029318"),
    unit("Mass", "US ton", &["ton", "tons"], "907.18474"),
    unit("Time", "second", &["s", "sec", "second", "seconds"], "1"),
    unit("Time", "millisecond", &["ms"], "0.001"),
    unit("Time", "minute", &["min", "minute", "minutes"], "60"),
    unit("Time", "hour", &["h", "hr", "hour", "hours"], "3600"),
    unit("Time", "day", &["d", "day", "days"], "86400"),
    unit("Time", "week", &["wk", "week", "weeks"], "604800"),
    unit("Time", "year (365.25 days)", &["yr", "year", "years"], "31557600"),
    unit("Speed", "metre per second", &["m/s"], "1"),
    unit("Speed", "kilometre per hour", &["km/h", "kph", "kmh"], "5/18"),
    unit("Speed", "mile per hour", &["mph", "mi/h"], "0.44704"),
    unit("Speed", "knot", &["kn", "knot", "knots"], "1852/3600"),
    unit("Speed", "foot per second", &["ft/s"], "0.3048"),
    Unit {
        quantity: "Temperature",
        name: "Celsius",
        symbols: &["°C", "C", "degC", "celsius"],
        factor: "1",
        offset: "273.15",
    },
    Unit {
        quantity: "Temperature",
        name: "Fahrenheit",
        symbols: &["°F", "F", "degF", "fahrenheit"],
        factor: "5/9",
        offset: "45967/180",
    },
    unit("Temperature", "kelvin", &["K", "kelvin"], "1"),
    unit("Pressure", "pascal", &["Pa"], "1"),
    unit("Pressure", "kilopascal", &["kPa"], "1000"),
    unit("Pressure", "megapascal", &["MPa"], "1000000"),
    unit("Pressure", "bar", &["bar"], "100000"),
    unit("Pressure", "atmosphere", &["atm"], "101325"),
    unit("Pressure", "torr", &["Torr"], "101325/760"),
    unit("Pressure", "millimetre of mercury", &["mmHg"], "133.322387415"),
    unit("Pressure", "pound per square inch", &["psi"], "4.4482216152605/0.00064516"),
    unit("Energy", "joule", &["J", "joule", "joules"], "1"),
    unit("Energy", "kilojoule", &["kJ"], "1000"),
    unit("Energy", "calorie", &["cal"], "4.184"),
    unit("Energy", "kilocalorie", &["kcal", "Cal"], "4184"),
    unit("Energy", "watt-hour", &["Wh"], "3600"),
    unit("Energy", "kilowatt-hour", &["kWh"], "3600000"),
    unit("Energy", "electronvolt", &["eV"], "1.602176634e-19"),
    unit("Energy", "British thermal unit", &["BTU", "Btu"], "1055.05585262"),
    unit("Power", "watt", &["W", "watt", "watts"], "1"),
    unit("Power", "kilowatt", &["kW"], "1000"),
    unit("Power", "megawatt", &["MW"], "1000000"),
    unit("Power", "mechanical horsepower", &["hp", "horsepower"], "550*0.3048*4.4482216152605"),
    unit("Power", "metric horsepower", &["PS"], "75*9.80665"),
    unit("Force", "newton", &["N", "newton", "newtons"], "1"),
    unit("Force", "kilonewton", &["kN"], "1000"),
    unit("Force", "kilogram-force", &["kgf"], "9.80665"),
    unit("Force", "pound-force", &["lbf"], "4.4482216152605"),
    unit("Angle", "degree", &["°", "deg", "degree", "degrees"], "1"),
    unit("Angle", "radian", &["rad", "radian", "radians"], "180/pi"),
    unit("Angle", "gradian", &["grad", "gon"], "0.9"),
    unit("Data", "byte", &["B", "byte", "bytes"], "1"),
    unit("Data", "bit", &["b", "bit", "bits"], "1/8"),
    unit("Data", "kilobyte", &["kB", "KB"], "1000"),
    unit("Data", "megabyte", &["MB"], "1000000"),
    unit("Data", "gigabyte", &["GB"], "1000000000"),
    unit("Data", "terabyte", &["TB"], "1000000000000"),
    unit("Data", "kibibyte", &["KiB"], "1024"),
    unit("Data", "mebibyte", &["MiB"], "1048576"),
    unit("Data", "gibibyte", &["GiB"], "1073741824"),
];

fn find(symbol: &str) -> Option<&'static Unit> {
    // mW and MW differ, so only fall back to ignoring case when that is not ambiguous
    let exact = UNITS.iter().find(|unit| unit.symbols.contains(&symbol));
    exact.or_else(|| {
        let mut matches = UNITS
            .iter()
            .filter(|unit| unit.symbols.iter().any(|s| s.to_lowercase() == symbol.to_lowercase()));
        matches.next().filter(|_| matches.next().is_none())
    })
}

/// Converts between units given by any of their symbols.
pub fn convert(value: Value, from: &str, to: &str) -> Result<Value> {
    let lookup = |symbol: &str| {
        find(symbol).ok_or_else(|| CalcError::new(format!("Unknown unit '{symbol}'")))
    };
    let (from, to) = (lookup(from)?, lookup(to)?);
    if from.quantity != to.quantity {
        return Err(CalcError::new(format!(
            "Cannot convert {} to {}",
            from.quantity.to_lowercase(),
            to.quantity.to_lowercase()
        )));
    }
    let number = |text| evaluate_real(text, &Context::default());
    value
        .mul(number(from.factor)?)?
        .add(number(from.offset)?)?
        .sub(number(to.offset)?)?
        .div(number(to.factor)?)
}

/// `5 km to mi`: the result and its unit, or `None` if the text is not a conversion.
pub fn convert_text(input: &str, context: &Context) -> Option<Result<(Value, &'static str)>> {
    let (source, target) = [" to ", " in ", "→"]
        .iter()
        .find_map(|word| input.rsplit_once(word))?;
    let (source, target) = (source.trim(), target.trim());
    let to = find(target);
    // The unit is the longest symbol that `source` ends with, after a number
    let (amount, from) = source
        .char_indices()
        .map(|(at, _)| source.split_at(at))
        .find(|(amount, symbol)| {
            find(symbol).is_some() && !amount.ends_with(|c: char| c.is_alphabetic())
        })?;
    let Some(to) = to else {
        return Some(Err(CalcError::new(format!("Unknown unit '{target}'"))));
    };
    let amount = if amount.trim().is_empty() { "1" } else { amount };
    Some(
        evaluate_real(amount, context)
            .and_then(|value| convert(value, from, to.symbols[0]))
            .map(|value| (value, to.symbols[0])),
    )
}
