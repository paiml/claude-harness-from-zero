use std::io::Write;
use tasks::{run, Error, Store};

fn args(s: &str) -> Vec<String> {
    s.split_whitespace().map(String::from).collect()
}

fn go(dir: &tempfile::TempDir, line: &str) -> (Result<(), Error>, String) {
    let mut out = Vec::new();
    let r = run(&args(line), &dir.path().join("t.json"), &mut out);
    (r, String::from_utf8(out).unwrap())
}

#[test]
fn add_list_done_round_trip() {
    let d = tempfile::tempdir().unwrap();
    assert_eq!(go(&d, "add buy milk").1, "added 1\n");
    assert_eq!(go(&d, "add write tests").1, "added 2\n");
    assert_eq!(go(&d, "done 1").1, "done 1\n");
    assert_eq!(go(&d, "list").1, "1 [x] buy milk\n2 [ ] write tests\n");
}

#[test]
fn ids_never_repeat() {
    let mut s = Store::default();
    assert_eq!(s.add("a"), Ok(1));
    assert_eq!(s.add("b"), Ok(2));
    assert_eq!(s.add("  "), Err(Error::EmptyText));
}

#[test]
fn errors_are_reported() {
    let d = tempfile::tempdir().unwrap();
    assert_eq!(go(&d, "done 9").0, Err(Error::NotFound(9)));
    assert_eq!(go(&d, "done x").0, Err(Error::BadId("x".into())));
    assert_eq!(go(&d, "").0, Err(Error::Usage));
    assert_eq!(go(&d, "list now").0, Err(Error::Usage));
}

#[test]
fn error_messages_read_well() {
    let all = [
        Error::EmptyText,
        Error::NotFound(3),
        Error::BadId("q".into()),
        Error::Usage,
        Error::Storage("boom".into()),
    ];
    let text: Vec<String> = all.iter().map(|e| e.to_string()).collect();
    assert!(text[0].contains("empty"));
    assert!(text[1].contains('3'));
    assert!(text[2].contains('q'));
    assert!(text[3].contains("usage"));
    assert!(text[4].contains("boom"));
}

#[test]
fn bad_storage_is_an_error() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("t.json");
    std::fs::write(&p, "not json").unwrap();
    assert!(matches!(Store::load(&p), Err(Error::Storage(_))));
    // a directory cannot be read as a file, nor written as one
    assert!(matches!(Store::load(d.path()), Err(Error::Storage(_))));
    assert!(matches!(
        Store::default().save(d.path()),
        Err(Error::Storage(_))
    ));
}

struct FullDisk;
impl Write for FullDisk {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("full"))
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn output_failures_are_reported() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("t.json");
    for line in ["add x", "done 1"] {
        let r = run(&args(line), &p, &mut FullDisk);
        assert!(matches!(r, Err(Error::Storage(_))));
    }
    let r = run(&args("list"), &p, &mut FullDisk);
    assert!(matches!(r, Err(Error::Storage(_))));
}
