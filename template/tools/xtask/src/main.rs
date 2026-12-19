use std::{
    fs, io,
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

    match check_test_layout(&root, &root.join("src")) {
        Ok(true) => {}
        Ok(false) => return ExitCode::FAILURE,
        Err(error) => {
            eprintln!("Could not check unit test layout: {error}");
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

fn check_test_layout(root: &Path, directory: &Path) -> io::Result<bool> {
    let mut valid = true;
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        let name = entry.file_name();
        let name = name.to_str().unwrap_or_default();
        let relative = path.strip_prefix(root).unwrap_or(&path);

        if kind.is_file() && relative.ends_with("tests/mod.rs") {
            let suite = relative.ancestors().nth(2).and_then(Path::file_name);
            if suite
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.ends_with("_tests"))
            {
                eprintln!(
                    "{}: place test modules directly in the _tests directory",
                    relative.display()
                );
                valid = false;
            }
        }

        let module = if kind.is_dir() {
            name.strip_suffix("_tests")
        } else if kind.is_file() {
            name.strip_suffix("_tests.rs")
        } else {
            None
        };
        if let Some(module) = module {
            let sibling = directory.join(format!("{module}.rs"));
            let exists = match fs::symlink_metadata(&sibling) {
                Ok(metadata) => metadata.is_file(),
                Err(error) if error.kind() == io::ErrorKind::NotFound => false,
                Err(error) => return Err(error),
            };
            if !exists {
                eprintln!(
                    "{}: requires a sibling {module}.rs file",
                    relative.display()
                );
                valid = false;
            }
        }
        if kind.is_dir() {
            valid &= check_test_layout(root, &path)?;
        }
    }
    Ok(valid)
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
