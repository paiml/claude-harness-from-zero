//! The proof tool for this repo: `cargo run --manifest-path proof/Cargo.toml --locked -- demos`.

fn main() -> std::process::ExitCode {
    repo_proof::cli::main()
}
