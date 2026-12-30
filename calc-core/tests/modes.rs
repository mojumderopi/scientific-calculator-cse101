use calc_core::*;

fn context(angle: AngleMode, complex: bool) -> Context {
    Context {
        angle,
        complex,
        ..Context::default()
    }
}

/// Each case is (input, expected), where expected is the exact form, or the decimal if there is none.
fn check(context: &Context, cases: &[(&str, &str)]) {
    for (input, expected) in cases {
        let value = evaluate(input, context).unwrap_or_else(|e| panic!("{input}: {e}"));
        let got = value.to_exact().unwrap_or_else(|| value.to_decimal());
        assert_eq!(got, *expected, "{input}");
    }
}

fn check_errors(context: &Context, cases: &[(&str, &str)]) {
    for (input, message) in cases {
        let error = evaluate(input, context).expect_err(input);
        assert!(error.message.contains(message), "{input}: {error}");
    }
}

fn values(items: &[&str]) -> Vec<Value> {
    let number = |text: &&str| evaluate_real(text, &Context::default()).unwrap();
    items.iter().map(number).collect()
}

fn value(text: &str) -> Value {
    values(&[text]).remove(0)
}

fn show(items: &[Value]) -> Vec<String> {
    let text = |x: &Value| x.to_exact().unwrap_or_else(|| x.to_decimal());
    items.iter().map(text).collect()
}

fn close(got: &Value, expected: f64) {
    let got: f64 = got.to_decimal().parse().unwrap();
    assert!((got - expected).abs() <= 1e-12 * expected.abs(), "{got} is not {expected}");
}

#[test]
fn extra_functions() {
    check(
        &Context::default(),
        &[
            ("sinh(0)", "0"),
            ("cosh(0)", "1"),
            ("sinh(1)", "1.1752011936438"),
            ("tanh(1)", "0.761594155955765"),
            ("tanh(-5000)", "-1"),
            ("asinh(1)", "0.881373587019543"),
            ("acosh(1)", "0"),
            ("atanh(0.5)", "0.549306144334055"),
            ("log(2, 8)", "3"),
            ("root(3, -8)", "-2"),
            ("abs(-7/2)", "7/2"),
            ("nCr(5, 2)", "10"),
            ("nCr(100, 98)", "4950"),
            ("nPr(5, 2)", "20"),
            ("gcd(12, 18)", "6"),
            ("lcm(4, 6)", "12"),
            ("lcm(0, 6)", "0"),
        ],
    );
    check_errors(
        &Context::default(),
        &[
            ("nCr(2, 5)", "0 ≤ r ≤ n"),
            ("nCr(5)", "written like nCr(5, 2)"),
            ("sin(1, 2)", "written like"),
            ("gcd(1.5, 2)", "whole numbers"),
            ("acosh(0)", "1 or more"),
            ("1,2", "comma"),
            ("x=2", "solve"),
            ("i", "Complex mode"),
            ("sinh(99999)", "too large"),
        ],
    );
}

#[test]
fn complex_numbers() {
    check(
        &context(AngleMode::Deg, true),
        &[
            ("(1+i)(1-i)", "2"),
            ("(3+4i)/(1-2i)", "-1+2i"),
            ("i^2", "-1"),
            ("i^-3", "i"),
            ("(1+i)^8", "16"),
            ("sqrt(-4)", "2i"),
            ("sqrt(3+4i)", "2+i"),
            ("sqrt(3-4i)", "2-i"),
            ("abs(3+4i)", "5"),
            ("arg(1+i)", "45"),
            ("arg(-1-i)", "-135"),
            ("arg(-1)", "180"),
            ("arg(-i)", "-90"),
            ("conj(1/2+i)", "1/2-i"),
            ("2∠60", "1+√3i"),
            ("1∠30", "√3/2+(1/2)i"),
            ("2∠-90", "-2i"),
            ("ln(-1)", "πi"),
            ("(-8)^(1/3)", "-2"),
            ("8", "8"),
        ],
    );
    let rad = context(AngleMode::Rad, true);
    check(&rad, &[("e^(i*pi)", "-1"), ("(-1)^0.5", "i"), ("i^i", "0.207879576350762")]);
    let z = evaluate("1+i", &context(AngleMode::Deg, true)).unwrap();
    assert_eq!(z.to_polar(AngleMode::Deg).unwrap(), "1.4142135623731∠45");
    assert_eq!(z.to_latex().unwrap(), "1+i");
    check_errors(&rad, &[("sin(i)", "real numbers only"), ("1/(0i)", "divide by zero")]);
}

#[test]
fn latex_output() {
    for (input, latex) in [
        ("1/2", r"\frac{1}{2}"),
        ("-sqrt(2)/2", r"-\frac{\sqrt{2}}{2}"),
        ("(1+sqrt(5))/2", r"\frac{1+\sqrt{5}}{2}"),
        ("3pi/4", r"\frac{3\pi }{4}"),
        ("1/pi^2", r"\frac{1}{\pi^{2}}"),
    ] {
        let value = evaluate(input, &Context::default()).unwrap();
        assert_eq!(value.to_latex().unwrap(), latex);
    }
}

#[test]
fn calculus() {
    let rad = context(AngleMode::Rad, false);
    check(
        &rad,
        &[
            ("int(x^2, 0, 3)", "9"),
            ("int(x, 3, 3)", "0"),
            ("int(x^3, -1, 1)", "0"),
            ("int(1/x, 1, e)", "1"),
            ("int(sin(x), 0, pi)", "2"),
            ("int(x, 1, 0)", "-1/2"),
            // singular at an end, a corner inside, a narrow peak
            ("int(1/sqrt(x), 0, 1)", "2"),
            ("int(abs(x-1/3), 0, 1)", "5/18"),
            ("int(x^2, 0, 1)*3", "1"),
            ("int(x^2, 0, 100)/1000", "333.33333333333"),
            ("int(sin(x)/x, 1, 20)", "0.60215863067626"),
            ("int(ln(x), 0, 1)", "-1"),
            ("diff(x^2, 3)", "6"),
            ("diff(x^5, 0)", "0"),
            ("diff(sin(x), 0)", "1"),
            ("diff(e^x, 1)", "2.71828182845905"),
            ("diff(ln(x), 1e10)", "1e-10"),
            ("sum(x, 1, 100)", "5050"),
            ("sum(1/x, 1, 4)", "25/12"),
            ("prod(x, 1, 5)", "120"),
            // the inner x is separate from the outer one
            ("sum(sum(x, 1, x), 1, 4)", "20"),
        ],
    );
    let e2 = evaluate("int(e^(-x^2), -10, 10)", &rad).unwrap();
    close(&e2.re, std::f64::consts::PI.sqrt());
    check_errors(
        &rad,
        &[
            ("int(1/x, -1, 1)", "not"),
            ("int(1/x, 0, 1)", "not"),
            ("int(ln(x), -1, 1)", "not defined"),
            ("diff(abs(x), 0)", "no derivative"),
            ("diff(1/x, 0)", "divide by zero"),
            ("diff(int(x^2, 0, x), 2)", "integral inside"),
            ("sum(x, 1, 2.5)", "whole-number"),
            ("sum(x, 5, 1)", "below"),
        ],
    );
    let preview = Context {
        effort: PREVIEW_EFFORT / 10,
        ..rad
    };
    check_errors(
        &preview,
        &[
            ("sum(sin(x), 1, 10^9)", "too long"),
            ("int(int(int(int(sin(x*x), 0, x), 0, x), 0, x), 0, 9)", "too long"),
        ],
    );
}

#[test]
fn table_rows() {
    let rows = table("1/x", "-1", "1", "0.5", &Context::default()).unwrap();
    let y: Vec<_> = rows
        .iter()
        .map(|(_, y)| y.as_ref().map_or_else(|e| e.message.clone(), Complex::to_decimal))
        .collect();
    assert_eq!(y, ["-1", "-2", "Cannot divide by zero", "2", "1"]);
    assert!(table("x", "1", "0", "1", &Context::default()).is_err());
    assert!(table("x", "0", "1", "0", &Context::default()).is_err());
}

fn roots(equation: &str) -> Vec<String> {
    let rad = context(AngleMode::Rad, false);
    let found = solve(equation, &Value::default(), &rad).unwrap_or_else(|e| panic!("{equation}: {e}"));
    let text = |z: &Complex| z.to_exact().unwrap_or_else(|| z.to_decimal());
    found.roots.iter().map(text).collect()
}

#[test]
fn equations() {
    for (equation, expected) in [
        ("2x+3=7", &["2"][..]),
        ("x^2-5x+6=0", &["2", "3"]),
        ("x^2-5x+6", &["2", "3"]),
        ("x^2=2", &["-√2", "√2"]),
        ("x^2-2x+1=0", &["1"]),
        ("x^2+x+1=0", &["-1/2+(√3/2)i", "-1/2-(√3/2)i"]),
        ("(x-1)(x-2)(x-3)=0", &["1", "2", "3"]),
        ("x^3=2x", &["-√2", "0", "√2"]),
        ("x^3=8", &["2", "-1+√3i", "-1-√3i"]),
        ("(2x-1)^2(3x+2)=0", &["-2/3", "1/2"]),
        ("(x^2-2)^2=0", &["-√2", "√2"]),
        ("x^4=1", &["-1", "1", "i", "-i"]),
        ("x^3-3x+1=0", &["-1.87938524157182", "0.347296355333861", "1.53208888623796"]),
        ("0.1x=0.3", &["3"]),
        // not polynomials: one solution near the start
        ("cos(x)=x", &["0.739085133215161"]),
        ("1/x=4", &["0.25"]),
        ("e^x=5", &["1.6094379124341"]),
        ("ln(x)=2", &["7.38905609893065"]),
        ("2^x=1024", &["10"]),
    ] {
        assert_eq!(roots(equation), expected, "{equation}");
    }
    let error = |equation| solve(equation, &Value::default(), &Context::default()).unwrap_err();
    assert!(error("x=x+1").message.contains("No solution"));
    assert!(error("2x=x+x").message.contains("every x"));
    assert!(error("1=2").message.contains("needs an x"));
    assert!(error("e^x=-1").message.contains("No solution"));
    assert_eq!(error("x+1=2+*3").position, Some(6));
}

#[test]
fn quick_bar() {
    let run = |input: &str| match quick(input, &Context::default()) {
        Ok(Quick::Value(x)) => x.to_decimal(),
        Ok(Quick::Roots(found)) => {
            let list: Vec<_> = found.roots.iter().map(Complex::to_decimal).collect();
            format!("x = {}", list.join(", "))
        }
        Ok(Quick::Converted(x, unit)) => format!("{} {unit}", x.to_decimal()),
        Err(error) => format!("{} @{:?}", error.message, error.position),
    };
    for (input, expected) in [
        ("sin(30)+sqrt(2)", "1.9142135623731"),
        ("2+3=", "5"),
        ("solve x^2-5x+6=0", "x = 2, 3"),
        ("x^2 = 4", "x = -2, 2"),
        ("5 km to mi", "3.10685596118667 mi"),
        ("5km in m", "5000 m"),
        ("100 F to C", "37.7777777777778 °C"),
        ("-40 °C to °F", "-40 °F"),
        ("0 K to C", "-273.15 °C"),
        ("2*3 ft to in", "72 in"),
        ("1 mile to feet", "5280 ft"),
        ("60 mph to km/h", "96.56064 km/h"),
        ("1 MW to hp", "1341.02208959503 hp"),
        ("1 GiB to MB", "1073.741824 MB"),
        ("180 deg to rad", "3.14159265358979 rad"),
        ("5 km to kg", "Cannot convert length to mass @None"),
        ("5 km to blorp", "Unknown unit 'blorp' @None"),
        ("solve x+*2=1", "Expected a number before '*' @Some(8)"),
    ] {
        assert_eq!(run(input), expected, "{input}");
    }
}

#[test]
fn every_unit_converts_and_is_unambiguous() {
    for unit in UNITS {
        for symbol in unit.symbols {
            let one = convert(value("1"), symbol, unit.symbols[0]).unwrap();
            assert_eq!(one, value("1"), "{symbol} means another unit");
        }
    }
}

fn matrix(cells: &[&str], cols: usize) -> Matrix {
    Matrix::new(values(cells), cols).unwrap()
}

#[test]
fn matrices() {
    let a = matrix(&["1", "2", "3", "4"], 2);
    assert_eq!(a.determinant().unwrap(), value("-2"));
    assert_eq!(show(&a.inverse().unwrap().cells), ["-2", "1", "3/2", "-1/2"]);
    assert_eq!(show(&a.mul(&a.inverse().unwrap()).unwrap().cells), ["1", "0", "0", "1"]);
    assert_eq!(show(&a.transpose().cells), ["1", "3", "2", "4"]);
    assert_eq!(show(&a.add(&a).unwrap().cells), ["2", "4", "6", "8"]);
    // needs a row swap
    assert_eq!(matrix(&["0", "1", "1", "0"], 2).determinant().unwrap(), value("-1"));
    let singular = matrix(&["1", "2", "3", "4", "5", "6", "7", "8", "9"], 3);
    assert_eq!(singular.determinant().unwrap(), value("0"));
    assert!(singular.inverse().unwrap_err().message.contains("determinant is 0"));
    assert_eq!(show(&singular.rref().unwrap().cells), ["1", "0", "-1", "0", "1", "2", "0", "0", "0"]);
    // 4×4 Hilbert matrix: badly conditioned, exact here
    let hilbert: Vec<String> = (0..16).map(|i| format!("1/{}", i / 4 + i % 4 + 1)).collect();
    let hilbert = matrix(&hilbert.iter().map(String::as_str).collect::<Vec<_>>(), 4);
    assert_eq!(hilbert.determinant().unwrap(), value("1/6048000"));
    assert!(a.mul(&matrix(&["1", "2", "3"], 3)).is_err());
    assert!(matrix(&["1", "2", "3"], 3).determinant().is_err());
}

#[test]
fn simultaneous_equations() {
    let solve = |cells: &[&str], cols| solve_linear(&matrix(cells, cols));
    assert_eq!(show(&solve(&["2", "1", "5", "1", "-1", "1"], 3).unwrap()), ["2", "1"]);
    assert_eq!(
        show(&solve(&["1", "1", "1", "6", "0", "2", "5", "-4", "2", "5", "-1", "27"], 4).unwrap()),
        ["5", "3", "-2"]
    );
    assert!(solve(&["1", "1", "1", "2", "2", "2"], 3).unwrap_err().message.contains("Infinitely"));
    assert!(solve(&["1", "1", "1", "1", "1", "2"], 3).unwrap_err().message.contains("No solution"));
}

#[test]
fn vectors() {
    let (a, b) = (values(&["1", "2", "3"]), values(&["4", "5", "6"]));
    assert_eq!(vector::dot(&a, &b).unwrap(), value("32"));
    assert_eq!(show(&vector::cross(&a, &b).unwrap()), ["-3", "6", "-3"]);
    assert_eq!(vector::magnitude(&a).unwrap(), value("sqrt(14)"));
    let angle = |a, b| vector::angle_between(&values(a), &values(b), AngleMode::Deg);
    assert_eq!(angle(&["1", "0"], &["1", "1"]).unwrap(), value("45"));
    assert_eq!(angle(&["1", "2"], &["-2", "-4"]).unwrap(), value("180"));
    assert!(angle(&["0", "0"], &["1", "1"]).is_err());
}

#[test]
fn statistics() {
    let results = summary(&values(&["2", "4", "4", "4", "5", "5", "7", "9"])).unwrap();
    let get = |name| show(&[results.iter().find(|r| r.0 == name).unwrap().1.clone()]).remove(0);
    assert_eq!(get("Mean"), "5");
    assert_eq!(get("Population standard deviation"), "2");
    assert_eq!(get("Sample variance"), "32/7");
    assert_eq!(get("Lower quartile"), "4");
    assert_eq!(get("Median"), "9/2");
    assert_eq!(get("Upper quartile"), "6");
    assert_eq!(summary(&values(&["3"])).unwrap().len(), 9);
    assert!(summary(&[]).is_err());

    let xs = values(&["1", "2", "3", "4"]);
    let (line, r2) = regression(&xs, &values(&["2", "4", "5", "4"]), 1).unwrap();
    assert_eq!((show(&line), show(&[r2])), (vec!["2".into(), "7/10".into()], vec!["49/95".into()]));
    let (curve, r2) = regression(&xs, &values(&["1", "4", "9", "16"]), 2).unwrap();
    assert_eq!((show(&curve), r2), (vec!["0".into(), "0".into(), "1".into()], value("1")));
    assert!(regression(&values(&["1", "1"]), &values(&["1", "2"]), 1).is_err());
}

/// Expected values are from standard tables and SciPy's documentation-level formulas.
#[test]
fn distributions() {
    let (zero, one) = (value("0"), value("1"));
    let between = |a: Option<&str>, b: Option<&str>| {
        normal_between(a.map(value).as_ref(), b.map(value).as_ref(), &zero, &one).unwrap()
    };
    close(&between(None, Some("1.96")), 0.9750021048517795);
    close(&between(Some("-1"), Some("1")), 0.6826894921370859);
    close(&between(Some("6"), None), 9.865876450376946e-10);
    close(&between(None, None), 1.0);
    close(&normal_density(&zero, &zero, &one).unwrap(), 0.3989422804014327);
    close(&inverse_normal(&value("0.975"), &zero, &one).unwrap(), 1.959963984540054);
    close(&inverse_normal(&value("1e-9"), &zero, &one).unwrap(), -5.99780701500768);
    let (exactly, at_most) = binomial(&value("10"), &value("0.5"), &value("3")).unwrap();
    close(&exactly, 0.1171875);
    close(&at_most, 0.171875);
    assert_eq!(binomial(&value("3"), &one, &value("3")).unwrap().0, one);
    assert_eq!(binomial(&value("0"), &value("0.5"), &zero).unwrap().1, one);
    let (exactly, at_most) = poisson(&value("2"), &value("3")).unwrap();
    close(&exactly, 0.1804470443154836);
    close(&at_most, 0.857123460498547);
    assert!(normal_density(&zero, &zero, &zero).is_err());
    assert!(inverse_normal(&one, &zero, &one).is_err());
    assert!(binomial(&value("3"), &value("0.5"), &value("4")).is_err());
}

#[test]
fn whole_number_bases() {
    for (input, base, expected) in [
        ("FF and 0F", Base::Hex, "F"),
        ("1010 xor 0110", Base::Bin, "1100"),
        ("not 0", Base::Hex, "FFFFFFFF"),
        ("FFFFFFFF + 1", Base::Hex, "0"),
        ("7 + 1", Base::Oct, "10"),
        ("2+3*4", Base::Dec, "14"),
        ("-2147483648", Base::Dec, "-2147483648"),
        ("(2+3)*4", Base::Dec, "20"),
        ("1 << 4 or 1", Base::Dec, "17"),
        ("-7 / 2", Base::Dec, "-3"),
        ("7 mod 4", Base::Dec, "3"),
        ("ADD", Base::Hex, "ADD"),
    ] {
        let got = base_n(input, base).unwrap_or_else(|e| panic!("{input}: {e}"));
        assert_eq!(in_base(got, base), expected, "{input}");
    }
    assert_eq!(in_base(-1, Base::Bin), "1".repeat(32));
    for (input, base, message) in [
        ("2147483647 + 1", Base::Dec, "Out of range"),
        ("102", Base::Bin, "not a base 2 number"),
        ("1/0", Base::Dec, "divide by zero"),
        ("1 +", Base::Dec, "incomplete"),
        ("1 1", Base::Dec, "Unexpected"),
        ("-(0-2147483647-1)", Base::Dec, "Out of range"),
        ("99999999999999999999", Base::Dec, "Out of range"),
    ] {
        let error = base_n(input, base).expect_err(input);
        assert!(error.message.contains(message), "{input}: {error}");
    }
    assert!(base_n(&"(".repeat(500), Base::Dec).is_err());
}

#[test]
fn saved_values_come_back_the_same() {
    let context = context(AngleMode::Rad, true);
    for input in ["2/3", "(sqrt(6)-sqrt(2))/4", "1/(2pi)", "ln(2)", "-e", "1/2-sqrt(3)i", "e^9000", "1000!"] {
        let value = evaluate(input, &context).unwrap();
        let back = Complex::from_saved(&value.to_saved()).unwrap();
        assert_eq!(back.to_decimal(), value.to_decimal(), "{input}");
        if input != "1000!" {
            assert_eq!(back, value, "{input}");
        }
    }
}

#[test]
fn long_fractions_are_shown_as_decimals_but_kept_exact() {
    let value = evaluate("6.62607015e-34*3", &Context::default()).unwrap();
    assert_eq!(value.to_exact(), None);
    assert_eq!(value.to_latex(), None);
    assert_eq!(value.to_decimal(), "1.987821045e-33");

    let back = Complex::from_saved(&value.to_saved()).unwrap();
    let ratio = Context { ans: back, ..Context::default() };
    let ratio = evaluate("Ans/6.62607015e-34", &ratio).unwrap();
    assert_eq!(ratio.to_exact().as_deref(), Some("3"));

    let short = evaluate("1/999999999999999", &Context::default()).unwrap();
    assert_eq!(short.to_exact().as_deref(), Some("1/999999999999999"));
}
