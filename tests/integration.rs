use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("raven_probe")
        .unwrap()
        .assert()
        .success();
}