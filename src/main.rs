use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut out = std::io::stdout();
    if let Err(e) = tasks::run(&args, Path::new(".tasks.json"), &mut out) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
