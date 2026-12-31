use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_trans"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn negative_rates_work_as_positionals_and_options() {
    for (args, expected) in [
        (&["6.72", "-0.1", "1.7"][..], "6.8411"),
        (&["6", "-20", "-60", "2"], "1.5000"),
        (&["6", "-20", "-y", "2", "-c", "-60"], "1.5000"),
        (&["6", "0", "--cny", "-75", "--years", "0.5"], "3.0000"),
        (&["6", "-99.999", "-99.999"], "6.0000"),
    ] {
        let output = run(args);
        assert!(output.status.success(), "{args:?}");
        assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), expected);
    }
}

#[test]
fn invalid_inputs_and_overflow_fail_without_numeric_output() {
    for args in [
        &["6", "-100"][..],
        &["6", "1", "-101"],
        &["6", "1", "-c", "-100"],
        &["6", "-inf"],
        &["6", "NaN"],
        &["-6", "1"],
        &["6", "1", "-y", "-1"],
        &["6", "1", "--unknown"],
        &["6", "-99", "-y", "500"],
    ] {
        let output = run(args);
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}
