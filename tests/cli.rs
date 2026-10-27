use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_neurocore-lab"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn demo_matches_golden_and_repeats_byte_for_byte() {
    let first = run(&["--ticks", "20"]);
    let second = run(&["--ticks", "20"]);
    assert!(first.status.success());
    assert!(first.stderr.is_empty());
    assert_eq!(first.stdout, second.stdout);
    assert_eq!(
        String::from_utf8(first.stdout).unwrap(),
        include_str!("../fixtures/demo-20.jsonl")
    );
}

#[test]
fn invalid_arguments_fail_without_partial_output() {
    for args in [
        vec!["--ticks", "0"],
        vec!["--ticks", "-1"],
        vec!["--ticks", "1000001"],
        vec!["--ticks", "abc"],
        vec!["--ticks"],
        vec!["--unknown"],
    ] {
        let result = run(&args);
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        assert!(!result.stderr.is_empty());
    }
}

#[test]
fn default_help_and_version_work() {
    assert_eq!(run(&[]).stdout, run(&["--ticks", "20"]).stdout);
    assert!(run(&["--help"]).status.success());
    assert_eq!(run(&["--version"]).stdout, b"neurocore-lab 0.1.0\n");
}
