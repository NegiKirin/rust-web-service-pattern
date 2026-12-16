use std::{
    fs, io,
    path::Path,
    process::{Command, ExitCode},
};

const MAX_RUST_FILE_LINES: usize = 800;

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    match std::env::args().nth(1).as_deref() {
        Some("all") => {
            let mut within_limit = true;
            for directory in ["src", "tests"] {
                match check_file_lengths(&root, &root.join(directory)) {
                    Ok(valid) => within_limit &= valid,
                    Err(error) => {
                        eprintln!("Could not check Rust file lengths: {error}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            if !within_limit {
                return ExitCode::FAILURE;
            }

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

fn check_file_lengths(root: &Path, directory: &Path) -> io::Result<bool> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error)
            if error.kind() == io::ErrorKind::NotFound && directory == root.join("tests") =>
        {
            return Ok(true);
        }
        Err(error) => return Err(path_error(directory, error)),
    };
    let mut within_limit = true;
    for entry in entries {
        let entry = entry.map_err(|error| path_error(directory, error))?;
        let path = entry.path();
        let kind = entry
            .file_type()
            .map_err(|error| path_error(&path, error))?;
        if kind.is_dir() {
            within_limit &= check_file_lengths(root, &path)?;
        } else if kind.is_file() && path.extension().is_some_and(|ext| ext == "rs") {
            let source = fs::read_to_string(&path).map_err(|error| path_error(&path, error))?;
            let lines = source.lines().count();
            if lines > MAX_RUST_FILE_LINES {
                let relative = path.strip_prefix(root).unwrap_or(&path);
                eprintln!(
                    "{}: {lines} lines (limit: {MAX_RUST_FILE_LINES})",
                    relative.display()
                );
                within_limit = false;
            }
        }
    }
    Ok(within_limit)
}

fn path_error(path: &Path, error: io::Error) -> io::Error {
    io::Error::new(error.kind(), format!("{}: {error}", path.display()))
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
