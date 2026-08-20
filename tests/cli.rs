use std::io::Write;
use std::process::{Command, Stdio};

fn unique_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join("aaa2png-cli-test").join(format!(
        "{}-{}",
        tag,
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_aaa2png"))
}

fn run(args: &[&str], stdin: Option<&str>) -> std::process::Output {
    let mut cmd = bin();
    cmd.args(args);
    if let Some(input) = stdin {
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn aaa2png");
        child
            .stdin
            .as_mut()
            .expect("stdin")
            .write_all(input.as_bytes())
            .expect("write stdin");
        child.wait_with_output().expect("wait")
    } else {
        cmd.output().expect("run aaa2png")
    }
}

#[test]
fn version_reports_0_1_0() {
    let out = run(&["--version"], None);
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("aaa2png 0.1.0"), "{stdout}");
}

#[test]
fn version_reports_0_1_0_short_flag() {
    let out = run(&["-V"], None);
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("0.1.0"), "{stdout}");
}

#[test]
fn help_describes_purpose_author_and_license() {
    let out = run(&["--help"], None);
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        stdout.contains("ASCII diagrams") && stdout.contains("RGBA PNG"),
        "about missing: {stdout}"
    );
    assert!(
        stdout.to_lowercase().contains("antonio ognio"),
        "author missing: {stdout}"
    );
    assert!(stdout.contains("License: MIT"), "license missing: {stdout}");
}

#[test]
fn help_short_flag_works() {
    let out = run(&["-h"], None);
    assert!(out.status.success());
    assert!(!out.stdout.is_empty());
}

#[test]
fn renders_svg_to_file() {
    let dir = unique_dir("svg");
    let src = dir.join("in.aaa");
    let out = dir.join("out.svg");
    std::fs::write(&src, "Agent\n↓\nParser").unwrap();

    let result = run(&[src.to_str().unwrap(), "-o", out.to_str().unwrap()], None);
    assert!(result.status.success(), "{:?}", result.stderr);
    let svg = std::fs::read_to_string(&out).unwrap();
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("Agent"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn renders_png_to_file() {
    let dir = unique_dir("png_render");
    let src = dir.join("in.aaa");
    let out = dir.join("out.png");
    std::fs::write(&src, "Agent\n↓\nParser").unwrap();

    let result = run(&[src.to_str().unwrap(), "-o", out.to_str().unwrap()], None);
    assert!(result.status.success(), "{:?}", result.stderr);
    let bytes = std::fs::read(&out).unwrap();
    assert_eq!(
        &bytes[..8],
        &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn force_format_overrides_extension() {
    let dir = unique_dir("force_fmt");
    let src = dir.join("in.aaa");
    let out = dir.join("out.png");
    std::fs::write(&src, "Agent\n↓\nParser").unwrap();

    let result = run(
        &[
            src.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
            "--format",
            "svg",
        ],
        None,
    );
    assert!(result.status.success(), "{:?}", result.stderr);
    let bytes = std::fs::read(&out).unwrap();
    let text = String::from_utf8(bytes).unwrap();
    assert!(text.starts_with("<svg"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn reads_source_from_stdin() {
    let out = run(&["-", "-o", "-"], Some("Agent\n↓\nParser"));
    assert!(out.status.success(), "{:?}", out.stderr);
    let svg = String::from_utf8(out.stdout).unwrap();
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("Agent"));
}

#[test]
fn png_without_output_errors() {
    let out = run(&["-", "--format", "png"], Some("Agent\n↓\nParser"));
    assert!(!out.status.success());
    assert!(!out.stderr.is_empty());
}

#[test]
fn check_reports_ok_on_valid_input() {
    let out = run(&["check", "-"], Some("Agent\n↓\nParser"));
    assert!(out.status.success(), "{:?}", out.stderr);
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.starts_with("OK:"), "{stdout}");
}

#[test]
fn check_fails_on_invalid_input() {
    let out = run(&["check", "-"], Some("Agent\n↓"));
    assert!(!out.status.success());
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(!stderr.is_empty());
}

#[test]
fn check_fails_on_missing_file() {
    let out = run(&["check", "/definitely/not/a/file.aaa"], None);
    assert!(!out.status.success());
}

#[test]
fn render_fails_on_missing_file() {
    let out = run(&["/definitely/not/a/file.aaa"], None);
    assert!(!out.status.success());
    assert!(!out.stderr.is_empty());
}

#[test]
fn renders_mime_styled_document() {
    let source = "Content-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: text/x-aaa\n\nAgent {#agent}\n↓\nParser\n\n--b\nContent-Type: text/x-aaa-style\n\n@#agent { fill: rebeccapurple; }\n\n--b--";
    let out = run(&["-", "-o", "-"], Some(source));
    assert!(out.status.success(), "{:?}", out.stderr);
    let svg = String::from_utf8(out.stdout).unwrap();
    assert!(svg.contains("#663399"));
    assert!(!svg.contains("{#agent}"));
}
