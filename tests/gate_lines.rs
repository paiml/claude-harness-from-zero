//! The checks for keys and shell files count only while the Makefile and the workflow call them.

use std::fs;

fn holds(text: &str, wanted: &str) -> bool {
    text.lines().any(|line| line.trim_end() == wanted)
}

/// The lines of `make gate`, up to the next empty line.
fn gate(makefile: &str) -> &str {
    let from = makefile
        .find("\ngate: check\n")
        .map_or("", |at| &makefile[at + 1..]);
    from.split("\n\n").next().unwrap()
}

fn makefile_is_right(makefile: &str) -> bool {
    holds(gate(makefile), "\tsh scripts/shell-lint.sh")
}

fn workflow_is_right(workflow: &str) -> bool {
    let lines = [
        "        run: sh scripts/no-secrets.sh",
        "          cargo install --locked bashrs --version 8.1.0",
        "        run: make gate",
    ];
    lines.iter().all(|line| holds(workflow, line))
        && !workflow.contains("continue-on-error")
        && !workflow.contains(" if:")
}

#[test]
fn the_gate_calls_both_checks() {
    let makefile = fs::read_to_string("Makefile").unwrap();
    let workflow = fs::read_to_string(".github/workflows/ci.yml").unwrap();
    assert!(makefile_is_right(&makefile));
    assert!(workflow_is_right(&workflow));
    // Each planted change must turn the test red.
    for (old, new) in [
        ("\tsh scripts/shell-lint.sh\n", ""),
        ("\tsh scripts/shell-lint.sh", "\t-sh scripts/shell-lint.sh"),
        (
            "\tsh scripts/shell-lint.sh",
            "\tsh scripts/shell-lint.sh || true",
        ),
    ] {
        assert!(!makefile_is_right(&makefile.replace(old, new)), "{new:?}");
    }
    for (old, new) in [
        ("run: sh scripts/no-secrets.sh", "run: true"),
        ("run: make gate", "run: make check"),
        ("bashrs --version 8.1.0", "bashrs"),
        ("    steps:\n", "    continue-on-error: true\n    steps:\n"),
        (
            "      - name: make gate\n",
            "      - name: make gate\n        if: false\n",
        ),
    ] {
        assert!(!workflow_is_right(&workflow.replace(old, new)), "{new:?}");
    }
}
