#[path = "../src/cli.rs"]
mod cli;

use cli::{parse_args, Options, DEFAULT_CHUNK};

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

#[test]
fn default_chunk_is_64k() {
    let options = parse_args(&args(&["notes.txt"])).expect("parse");
    assert_eq!(
        options,
        Options {
            path: "notes.txt".to_string(),
            chunk: DEFAULT_CHUNK,
        }
    );
}

#[test]
fn accepts_separate_chunk_value() {
    let options = parse_args(&args(&["notes.txt", "--chunk", "1024"])).expect("parse");
    assert_eq!(options.chunk, 1024);
}

#[test]
fn accepts_equals_form() {
    let options = parse_args(&args(&["--chunk=512", "notes.txt"])).expect("parse");
    assert_eq!(options.path, "notes.txt");
    assert_eq!(options.chunk, 512);
}

#[test]
fn rejects_zero_chunk() {
    let error = parse_args(&args(&["notes.txt", "--chunk", "0"])).unwrap_err();
    assert!(error.contains("greater than zero"));
}

#[test]
fn rejects_unknown_option() {
    assert!(parse_args(&args(&["notes.txt", "--fast"])).is_err());
}

#[test]
fn rejects_second_path() {
    assert!(parse_args(&args(&["a.txt", "b.txt"])).is_err());
}
