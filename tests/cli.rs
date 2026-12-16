use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

fn run(case: &str, args: &[&str]) -> Output {
    // Keep batch tests independent of the user's history and config.
    let config = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("test-xdg-{}-{case}", std::process::id()));
    assert!(!config.exists(), "test config path is already in use");
    let output = Command::new(env!("CARGO_BIN_EXE_rusp"))
        .args(args)
        .env("XDG_CONFIG_HOME", &config)
        .env("HOME", &config)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!config.exists(), "batch mode touched the REPL's config");
    output
}

#[test]
fn evaluates_multiple_flags_with_one_environment_and_no_history() {
    let result = run(
        "repeated-eval",
        &[
            "-e",
            "(setq n 10) ; comment\n(* n 2)",
            "--eval",
            "(+ n\t.5)",
        ],
    );
    assert!(result.status.success(), "{:?}", result);
    assert_eq!(String::from_utf8_lossy(&result.stdout), "10\n20\n10.5\n");
    assert!(result.stderr.is_empty());
}

#[test]
fn reports_the_failing_form_and_does_not_evaluate_later_forms() {
    let result = run(
        "eval-error",
        &["--eval", "(+ 1 2) (/ 1 0) (+ 20 30)", "-e", "(+ 2 3)"],
    );
    assert!(!result.status.success());
    assert_eq!(String::from_utf8_lossy(&result.stdout), "3\n");
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.contains("--eval argument 1, form 2"), "{stderr}");
    assert!(stderr.contains("division by zero"), "{stderr}");
}

#[test]
fn malformed_input_and_unknown_options_are_errors_not_panics() {
    let result = run("read-error", &["-e", "(", "-e", "(+ 2 3)"]);
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("ReaderEofError"));

    let result = run("unknown-option", &["--no-such-option"]);
    assert!(!result.status.success());
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.contains("no-such-option"), "{stderr}");
    assert!(!stderr.contains("panicked"), "{stderr}");
}

#[test]
fn help_and_comment_only_batch_input_do_not_start_the_repl() {
    let result = run("help", &["--help"]);
    assert!(result.status.success());
    assert!(String::from_utf8_lossy(&result.stdout).contains("--eval"));

    let result = run("empty", &["--eval", "; no form"]);
    assert!(result.status.success());
    assert!(result.stdout.is_empty());
    assert!(result.stderr.is_empty());
}
