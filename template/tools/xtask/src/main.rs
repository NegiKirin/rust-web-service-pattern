use std::{
    path::Path,
    process::{Command, ExitCode},
};

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    match std::env::args().nth(1).as_deref() {
        Some("all") => {
            let result = run(
                Command::new(env!("CARGO"))
                    .args([
                        "clippy",
                        "--locked",
                        "--all-targets",
                        "--",
                        "-D",
                        "warnings",
                    ])
                    .current_dir(&root),
                "Cargo Clippy",
            );
            if result != ExitCode::SUCCESS {
                return result;
            }
        }
        None => {}
        Some(_) => {
            eprintln!("Usage: cargo lint or cargo lint-arch");
            return ExitCode::FAILURE;
        }
    }

    run(
        Command::new("ast-grep")
            .args(["--config", "tools/architecture/sgconfig.yml", "scan", "src"])
            .current_dir(root),
        "ast-grep (install version 0.51.4 and add it to PATH)",
    )
}

fn run(command: &mut Command, name: &str) -> ExitCode {
    match command.status() {
        Ok(status) => ExitCode::from(
            status
                .code()
                .and_then(|code| u8::try_from(code).ok())
                .unwrap_or(1),
        ),
        Err(error) => {
            eprintln!("Could not run {name}: {error}");
            ExitCode::FAILURE
        }
    }
}
