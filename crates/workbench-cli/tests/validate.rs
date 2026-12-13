use std::path::Path;
use std::process::Command;

#[test]
fn validate_checks_the_selected_file_without_a_compositor_or_an_implicit_fallback() {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/web-development.toml");
    let check = |file: &Path| {
        Command::new(env!("CARGO_BIN_EXE_niri-workbench"))
            .args(["validate", "--config"])
            .arg(file)
            .env_remove("NIRI_SOCKET")
            .output()
            .unwrap()
    };
    let result = check(&example);
    assert!(result.status.success());
    assert!(
        String::from_utf8(result.stdout)
            .unwrap()
            .contains("4 window(s)")
    );
    assert!(
        !check(&example.with_extension("not-present"))
            .status
            .success()
    );
}
