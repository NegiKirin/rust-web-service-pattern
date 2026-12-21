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

    let source = root.join("src");
    match check_source_layout(&source, &source) {
        Ok(true) => {}
        Ok(false) => return ExitCode::FAILURE,
        Err(error) => {
            eprintln!("Could not check source layout: {error}");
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

const LAYERS: [&str; 8] = [
    "domain",
    "handlers",
    "infrastructure",
    "middleware",
    "repositories",
    "routes",
    "services",
    "utils",
];

fn check_source_layout(source: &Path, directory: &Path) -> io::Result<bool> {
    let mut valid = true;
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        let name = entry.file_name();
        let name = name.to_str().unwrap_or_default();
        let relative = path.strip_prefix(source).unwrap_or(&path);
        let display = Path::new("src").join(relative);

        if !kind.is_dir()
            && relative.starts_with("repositories")
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("sql"))
        {
            eprintln!(
                "{}: SQL files are not allowed in repositories",
                display.display()
            );
            valid = false;
        }

        let module = if kind.is_dir() {
            name.strip_suffix("_tests")
        } else if kind.is_file() {
            name.strip_suffix("_tests.rs")
        } else {
            None
        };
        if let Some(module) = module {
            if !is_regular_file(&directory.join(format!("{module}.rs")))? {
                eprintln!("{}: requires a sibling {module}.rs file", display.display());
                valid = false;
            }
        }
        if kind.is_dir() {
            if let Some(message) = directory_violation(&path, relative, name)? {
                eprintln!("{}: {message}", display.display());
                valid = false;
            }
            valid &= check_source_layout(source, &path)?;
        }
    }
    Ok(valid)
}

fn directory_violation(
    path: &Path,
    relative: &Path,
    name: &str,
) -> io::Result<Option<&'static str>> {
    let depth = relative.components().count();
    let in_infrastructure = relative.starts_with("infrastructure");
    let parent_is_suite = relative
        .parent()
        .and_then(Path::file_name)
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.ends_with("_tests"));

    if parent_is_suite {
        return Ok(Some("place test modules directly in the _tests directory"));
    }
    if name.ends_with("_tests") && (depth <= 2 || (depth == 3 && in_infrastructure)) {
        // The walker checks that the suite has a sibling source module.
        return Ok(None);
    }
    if depth == 1 {
        return Ok((!LAYERS.contains(&name)).then_some("not an approved source layer"));
    }
    if depth == 2 && in_infrastructure {
        return Ok((!is_regular_file(&path.join("mod.rs"))?)
            .then_some("infrastructure adapter directories require mod.rs"));
    }
    Ok(Some(
        "keep source modules flat within their layer or adapter",
    ))
}

fn is_regular_file(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(metadata.is_file()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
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
