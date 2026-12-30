use calc_core::{AngleMode, Context, evaluate};

fn context(angle: AngleMode) -> Context {
    Context {
        angle,
        ..Context::default()
    }
}

/// Each case is (input, exact form or "" when only a decimal is known, decimal form).
fn check(angle: AngleMode, cases: &[(&str, &str, &str)]) {
    for (input, exact, decimal) in cases {
        let value = evaluate(input, &context(angle)).unwrap_or_else(|e| panic!("{input}: {e}"));
        assert_eq!(value.to_exact().unwrap_or_default(), *exact, "exact {input}");
        assert_eq!(value.to_decimal(), *decimal, "decimal {input}");
    }
}

fn check_errors(cases: &[(&str, &str, Option<usize>)]) {
    for (input, message, position) in cases {
        let error = evaluate(input, &Context::default()).expect_err(input);
        assert!(error.message.contains(message), "{input}: {error}");
        assert_eq!(error.position, *position, "{input}");
    }
}

#[test]
fn arithmetic_is_exact() {
    check(
        AngleMode::Deg,
        &[
            ("0.1+0.2", "3/10", "0.3"),
            ("1/3+1/6", "1/2", "0.5"),
            ("2/3", "2/3", "0.666666666666667"),
            ("1-1", "0", "0"),
            ("-7/2", "-7/2", "-3.5"),
            (".5+5.", "11/2", "5.5"),
            ("50%", "1/2", "0.5"),
            ("200*10%", "20", "20"),
            ("5!", "120", "120"),
            ("0!", "1", "1"),
            ("20!", "2432902008176640000", "2.43290200817664e18"),
            ("1.5e3", "1500", "1500"),
            ("2E-3", "1/500", "0.002"),
            ("1/10^7", "1/10000000", "1e-7"),
            ("123456789012345", "123456789012345", "123456789012345"),
            ("2^-2", "1/4", "0.25"),
            ("(2/3)^3", "8/27", "0.296296296296296"),
        ],
    );
}

#[test]
fn precedence_and_implicit_multiplication() {
    check(
        AngleMode::Deg,
        &[
            ("2+3*4", "14", "14"),
            ("-2^2", "-4", "-4"),
            ("2^3^2", "512", "512"),
            ("2*-3", "-6", "-6"),
            ("2(3+4)", "14", "14"),
            ("(1+2)(3+4)", "21", "21"),
            ("3sin(30)", "3/2", "1.5"),
            ("2pi", "2π", "6.28318530717959"),
            // Casio: implicit multiplication binds tighter than division
            ("1/2pi", "1/(2π)", "0.159154943091895"),
            ("6÷2(1+2)", "1", "1"),
            ("6÷2×(1+2)", "9", "9"),
            ("2√9", "6", "6"),
            ("2^3!", "64", "64"),
            ("SIN(30)", "1/2", "0.5"),
            // a closing bracket may be left off at the end
            ("2*(3+4", "14", "14"),
        ],
    );
}

#[test]
fn surds_and_pi() {
    check(
        AngleMode::Deg,
        &[
            ("sqrt(12)", "2√3", "3.46410161513775"),
            ("1/sqrt(2)", "√2/2", "0.707106781186548"),
            ("sqrt(2)*sqrt(2)", "2", "2"),
            ("sqrt(2)*sqrt(6)", "2√3", "3.46410161513775"),
            ("sqrt(1.1)", "√110/10", "1.04880884817015"),
            ("sqrt(4/9)", "2/3", "0.666666666666667"),
            ("1/(1+sqrt(2))", "√2-1", "0.414213562373095"),
            ("sqrt(8)-2sqrt(2)", "0", "0"),
            ("(1+sqrt(2))^2", "3+2√2", "5.82842712474619"),
            ("8^(3/2)", "16√2", "22.6274169979695"),
            ("sqrt(10^200)", &format!("1{}", "0".repeat(100)), "1e100"),
            ("pi/4+pi/2", "3π/4", "2.35619449019234"),
            ("pi/pi", "1", "1"),
            ("sqrt(pi^2)", "π", "3.14159265358979"),
            ("1+1/pi", "(1+π)/π", "1.31830988618379"),
        ],
    );
}

#[test]
fn trigonometry() {
    check(
        AngleMode::Deg,
        &[
            ("sin(180)", "0", "0"),
            ("sin(30)", "1/2", "0.5"),
            ("cos(120)", "-1/2", "-0.5"),
            ("sin(45)", "√2/2", "0.707106781186548"),
            ("sin(15)", "(√6-√2)/4", "0.258819045102521"),
            ("tan(15)", "2-√3", "0.267949192431123"),
            ("tan(-45)", "-1", "-1"),
            ("sin(-30)", "-1/2", "-0.5"),
            ("sin(360*10^50+30)", "1/2", "0.5"),
            ("sin(1)", "", "0.0174524064372835"),
            ("asin(0.5)", "30", "30"),
            ("acos(-1)", "180", "180"),
            ("acos(sqrt(3)/2)", "30", "30"),
            ("atan(1)", "45", "45"),
            ("atan(2-sqrt(3))", "15", "15"),
            ("asin(0.3)", "", "17.4576031237221"),
            ("acos(0.3)", "", "72.5423968762779"),
            ("sin(1)^2+cos(1)^2", "1", "1"),
        ],
    );
    check(
        AngleMode::Rad,
        &[
            ("sin(pi)", "0", "0"),
            ("cos(pi/3)", "1/2", "0.5"),
            ("sin(1)", "", "0.841470984807897"),
            ("cos(1)", "", "0.54030230586814"),
            ("tan(1)", "", "1.5574077246549"),
            ("asin(1)", "π/2", "1.5707963267949"),
            ("atan(-1)", "-π/4", "-0.785398163397448"),
            ("atan(2)", "", "1.10714871779409"),
            // needs correct argument reduction
            ("sin(10^22)", "", "-0.852200849767189"),
        ],
    );
    check(
        AngleMode::Grad,
        &[("sin(100)", "1", "1"), ("atan(1)", "50", "50")],
    );
}

#[test]
fn logs_and_powers() {
    check(
        AngleMode::Deg,
        &[
            ("log(1000)", "3", "3"),
            ("log(0.001)", "-3", "-3"),
            ("log(2)", "", "0.301029995663981"),
            ("ln(e)", "1", "1"),
            ("ln(e)-1", "0", "0"),
            ("ln(2)", "", "0.693147180559945"),
            ("e", "", "2.71828182845905"),
            ("2e", "", "5.43656365691809"),
            ("8^(1/3)", "2", "2"),
            ("(-8)^(1/3)", "-2", "-2"),
            ("(-8)^(2/3)", "4", "4"),
            ("2^0.3", "", "1.23114441334492"),
            ("2^20000", "", "3.98027684033797e6020"),
        ],
    );
    // Two 77-digit exact terms that cancel almost completely; checked with BigInt arithmetic.
    let tiny = evaluate("(1-sqrt(2))^200", &Context::default()).unwrap();
    assert_eq!(tiny.to_decimal(), "2.78524198037333e-77");
}

#[test]
fn ans_and_variables() {
    let mut context = Context::default();
    context.ans = evaluate("1/3", &context).unwrap();
    context.vars.insert('x', evaluate("sqrt(2)", &context).unwrap());
    context.vars.insert('E', evaluate("7", &context).unwrap());
    let exact = |input: &str| evaluate(input, &context).unwrap().to_exact().unwrap();
    assert_eq!(exact("Ans*3"), "1");
    assert_eq!(exact("3x^2"), "6");
    assert_eq!(exact("2E"), "14");
    assert_eq!(exact("xE"), "7√2");
}

#[test]
fn errors_say_what_is_wrong_and_where() {
    check_errors(&[
        ("", "Nothing", None),
        ("2+", "incomplete", Some(2)),
        ("2+*3", "before '*'", Some(2)),
        ("2 3", "Missing operator", Some(2)),
        ("1.2.3", "two decimal points", Some(3)),
        ("(1+2))", "no matching '('", Some(5)),
        ("()", "before ')'", Some(1)),
        ("sin 30", "needs parentheses", Some(4)),
        ("3+foo", "Unknown name 'foo'", Some(2)),
        ("2$3", "Unexpected character '$'", Some(1)),
        ("x+1", "x has no value", None),
        ("1/0", "divide by zero", None),
        ("1/(sqrt(8)-2sqrt(2))", "divide by zero", None),
        ("0^0", "undefined", None),
        ("0^-1", "divide by zero", None),
        ("tan(90)", "undefined", None),
        ("sqrt(-1)", "negative", None),
        ("(-2)^0.5", "not a real number", None),
        ("ln(0)", "above 0", None),
        ("asin(2)", "from -1 to 1", None),
        ("2.5!", "whole number", None),
        ("(-1)!", "whole number", None),
    ]);
}

/// Live preview evaluates whatever is typed, so hostile input must fail fast, not hang or crash.
#[test]
fn oversized_input_is_rejected() {
    check_errors(&[
        ("9^9^9^9", "too large", None),
        ("9^-9^9", "close to zero", None),
        ("1e999999999", "out of range", Some(1)),
        ("1001!", "limited", None),
    ]);
    // 1 MB is the default WebAssembly stack; unoptimised frames are several times larger
    let megabytes = if cfg!(debug_assertions) { 4 } else { 1 };
    std::thread::Builder::new()
        .stack_size(megabytes << 20)
        .spawn(|| {
            let run = |input: String| evaluate(&input, &Context::default());
            assert!(run("sin(1+".repeat(24) + "1").is_ok());
            assert!(run("(".repeat(499) + "1").is_err());
            assert!(run("-".repeat(499) + "1").is_err());
            assert!(run("√".repeat(499) + "1").is_err());
            assert!(run("1".repeat(501)).is_err());
            assert!(run(format!("{}1{}", "(".repeat(45), ")".repeat(45))).is_ok());
            assert_eq!(run("1+".repeat(249) + "1").unwrap().to_decimal(), "250");
            assert!(run("1".to_string() + &"%".repeat(499)).is_err());
            assert_eq!(run("1".to_string() + &"%".repeat(99)).unwrap().to_decimal(), "1e-198");
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn repeated_ans_squaring_stops_with_an_error() {
    let mut context = Context::default();
    context.ans = evaluate("3", &context).unwrap();
    for _ in 0..100 {
        match evaluate("Ans*Ans", &context) {
            Ok(value) => context.ans = value,
            Err(error) => return assert!(error.message.contains("too large")),
        }
    }
    panic!("never hit the limit");
}
