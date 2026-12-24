use std::path::Path;
use std::process::Command;
use std::process::Output;

const CODE: &str = "<?php\n\n$total = 0;\nforeach ($items as $item) {\n    $total += $item->price;\n}\n";

fn workspace(duplicates: &str) -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let configuration = format!("[source]\npaths = [\"src\"]\n\n[duplicates]\nmin-tokens = 10\n{duplicates}");
    std::fs::create_dir(directory.path().join("src")).unwrap();
    std::fs::write(directory.path().join("mago.toml"), configuration).unwrap();
    std::fs::write(directory.path().join("src/a.php"), CODE).unwrap();
    std::fs::write(directory.path().join("src/b.php"), format!("{CODE}echo $total;\n")).unwrap();

    directory
}

fn run(workspace: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mago"))
        .args(["--no-version-check", "--colors", "never", "duplicates"])
        .args(arguments)
        .current_dir(workspace)
        .output()
        .unwrap()
}

fn assert_silent(output: &Output) {
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success() && !stdout.contains("duplicate-code"), "{stdout}");
}

#[test]
fn names_every_copy_and_fails() {
    let directory = workspace("min-lines = 3\n");
    let output = run(directory.path(), &[]);
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert_eq!(output.status.code(), Some(1), "{stdout}");
    assert!(stdout.contains("error[duplicate-code]: The same 3 lines of code appear 2 times"), "{stdout}");
    assert!(stdout.contains("src/a.php:3:1") && stdout.contains("The other copies are at src/b.php:3-5."), "{stdout}");
}

#[test]
fn options_override_the_configuration() {
    let directory = workspace("");

    assert_silent(&run(directory.path(), &[]));
    assert!(!run(directory.path(), &["--min-lines", "2"]).status.success());
    assert_silent(&run(directory.path(), &["--min-lines", "2", "--min-tokens", "20"]));

    let renamed = CODE.replace("$total", "$sum");
    std::fs::write(directory.path().join("src/b.php"), renamed).unwrap();
    assert_silent(&run(directory.path(), &["--min-lines", "2"]));
    assert!(!run(directory.path(), &["--min-lines", "2", "--fuzzy"]).status.success());
}

#[test]
fn compares_only_the_given_files() {
    let directory = workspace("min-lines = 2\n");

    assert_silent(&run(directory.path(), &["src/a.php"]));
    assert!(!run(directory.path(), &["src/a.php", "src/b.php"]).status.success());
}

#[test]
fn leaves_out_the_excluded_files() {
    let directory = workspace("min-lines = 2\nexcludes = [\"src/b.php\"]\n");

    assert_silent(&run(directory.path(), &[]));
}

#[test]
fn a_new_copy_is_not_in_the_baseline() {
    let directory = workspace("min-lines = 2\nbaseline = \"duplicates.toml\"\n");

    assert!(run(directory.path(), &["--generate-baseline"]).status.success());
    assert_silent(&run(directory.path(), &[]));

    std::fs::write(directory.path().join("src/c.php"), CODE).unwrap();
    assert!(!run(directory.path(), &[]).status.success());
}
