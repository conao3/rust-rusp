use rusp::core::{default_env, rep};
use rusp::reader::Reader;
use rusp::types::{RuspAtom, RuspErr, RuspExp};

#[test]
fn reader_handles_whitespace_comments_and_dots() {
    let mut reader = Reader::new("; first line\n(1\t.5\u{2003}.tag ; inside\n 2)\r\n(a . b)");
    assert_eq!(
        reader.read_next().unwrap().unwrap().to_string(),
        "(1 0.5 .tag 2)"
    );
    assert_eq!(reader.read_next().unwrap().unwrap().to_string(), "(a . b)");
    assert_eq!(reader.read_next().unwrap(), None);

    let mut reader = Reader::new("\"a;b\" ; last comment without newline");
    assert_eq!(
        reader.read().unwrap(),
        RuspExp::Atom(RuspAtom::String("a;b".into()))
    );
    assert_eq!(reader.read_next().unwrap(), None);
}

#[test]
fn reader_distinguishes_eof_from_incomplete_or_malformed_forms() {
    assert_eq!(Reader::new("; comment").read_next().unwrap(), None);
    for input in ["(1 ; missing close", "(a . b", "' ; missing form"] {
        let err = Reader::new(input).read_next().unwrap_err();
        assert_eq!(
            err.downcast_ref::<RuspErr>(),
            Some(&RuspErr::ReaderEofError)
        );
    }

    for input in [")", "(. a)", "(a .)", "(a . b c)", "(a . .)"] {
        assert!(
            Reader::new(input).read_next().is_err(),
            "accepted invalid form: {input}"
        );
    }
}

#[test]
fn integer_math_stays_exact_or_returns_an_error() {
    let mut env = default_env();
    for (input, expected) in [
        ("9007199254740993", "9007199254740993"),
        ("(- 9007199254740993 1)", "9007199254740992"),
        ("(/ 9007199254740995 1)", "9007199254740995"),
        ("(- -9223372036854775808)", "-9223372036854775808"),
        ("(/ 7 2)", "3"),
        ("(+ 1 .5)", "1.5"),
        ("(/ 1 2.0)", "0.5"),
        ("(- 9)", "9"),
        ("(/ 9)", "9"),
        ("(+)", "0"),
        ("(*)", "1"),
    ] {
        assert_eq!(rep(input, &mut env).unwrap(), expected, "{input}");
    }

    for input in [
        "(+ 9223372036854775807 1)",
        "(- -9223372036854775808 1)",
        "(* 9223372036854775807 2)",
        "(/ -9223372036854775808 -1)",
    ] {
        assert!(rep(input, &mut env)
            .unwrap_err()
            .to_string()
            .contains("Integer arithmetic"));
    }
    assert_eq!(
        rep("(/ 1 0)", &mut env).unwrap_err().to_string(),
        "Integer division by zero"
    );
    for input in ["9223372036854775808", "-9223372036854775809"] {
        assert!(rep(input, &mut env)
            .unwrap_err()
            .to_string()
            .contains("outside the i64 range"));
    }
    assert_eq!(rep("(+ 2 3)", &mut env).unwrap(), "5");
}

#[test]
fn improper_list_iterator_reports_the_tail_once() {
    let pair = Reader::new("(1 . 2)").read().unwrap();
    let mut iter = (&pair).into_iter();
    assert_eq!(iter.next().unwrap().unwrap().to_string(), "1");
    assert!(iter.next().unwrap().is_err());
    assert!(iter.next().is_none());
    assert!(iter.next().is_none());
}

#[test]
fn single_form_api_keeps_its_existing_contract() {
    let mut env = default_env();
    assert_eq!(rep("  (+ 2 3) (+ 4 5)", &mut env).unwrap(), "5");
    let err = rep(" ; no form", &mut env).unwrap_err();
    assert_eq!(
        err.downcast_ref::<RuspErr>(),
        Some(&RuspErr::ReplEmptyError)
    );
    assert_eq!(rep("((lambda (x) (* x x)) 5)", &mut env).unwrap(), "25");
}
