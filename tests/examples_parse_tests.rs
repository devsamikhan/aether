// Regression guard: every legacy `.aether` example must parse with the
// current grammar. They previously all failed (legacy intent/schema/qubit
// DSL and literal `\n` at EOF) while sitting in the repo as examples.
use std::path::PathBuf;

fn collect_aether_examples(dir: &PathBuf, out: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(dir).expect("examples dir should exist");
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_aether_examples(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "aether") {
            out.push(path);
        }
    }
}

#[test]
fn test_all_aether_examples_parse() {
    let mut files = Vec::new();
    collect_aether_examples(&PathBuf::from("examples"), &mut files);
    files.sort();
    assert!(
        files.len() >= 40,
        "expected at least 40 .aether examples, found {}",
        files.len()
    );
    let mut failures = Vec::new();
    for file in &files {
        let src = std::fs::read_to_string(file).expect("example should be readable");
        if let Err((err, span)) = aether::syntax::parse(&src) {
            failures.push(format!(
                "{}:{}:{}: {}",
                file.display(),
                span.line,
                span.col,
                err
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "examples that no longer parse:\n{}",
        failures.join("\n")
    );
}
