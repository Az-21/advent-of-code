use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use crate::error::InputError;
use crate::input;

fn unique_temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after unix epoch")
        .as_nanos();
    let dir = env::temp_dir().join(format!("aoc-common-{label}-{}-{nanos}", process::id()));
    fs::create_dir_all(&dir).expect("temporary test directory should be creatable");
    dir
}

#[test]
fn finds_workspace_root_from_nested_directory() {
    let root = unique_temp_dir("workspace-root");
    let nested = root.join("year").join("2026").join("src");
    fs::create_dir_all(&nested).expect("nested directories should be creatable");
    fs::write(root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
        .expect("workspace Cargo.toml should be writable");
    fs::write(
        root.join("year").join("2026").join("Cargo.toml"),
        "[package]\nname = \"year2026\"\n",
    )
    .expect("member Cargo.toml should be writable");

    let discovered = input::find_workspace_root(&nested);
    let _cleanup = fs::remove_dir_all(&root);

    assert_eq!(
        discovered.as_deref(),
        Some(root.as_path()),
        "search from a member crate should skip member manifests and find the workspace root"
    );
}

#[test]
fn reads_existing_input_file_and_reports_missing_file() {
    let root = unique_temp_dir("read-input");
    let existing = root.join("day01.txt");
    fs::write(&existing, "\n10\n   \n\t\n  20\n\n").expect("sample input file should be writable");

    let contents = input::read_input_from(&existing).expect("existing file should be readable");
    let missing = root.join("missing.txt");
    let err = input::read_input_from(&missing).expect_err("missing file must return an error");
    let _cleanup = fs::remove_dir_all(&root);

    assert_eq!(
        contents, "10\n  20",
        "read_input_from should remove empty and whitespace-only lines while preserving indentation on non-blank lines"
    );
    assert!(
        matches!(err, InputError::NotFound { ref path } if path == &missing),
        "missing file should map to InputError::NotFound with the requested path, got: {err}"
    );
}
