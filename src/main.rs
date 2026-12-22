use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(name = "osekkai", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Lint Markdown files and print findings to stdout
    Lint {
        files: Vec<PathBuf>,
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
        /// Report a document that declares no reader state
        #[arg(long)]
        require_state: bool,
        /// Report every name listed in FILE, one per line, wherever the source holds it
        #[arg(long, value_name = "FILE")]
        private_terms: Option<PathBuf>,
    },
    /// The reader state: its vocabulary, and what a declared state changes
    State {
        #[command(subcommand)]
        command: StateCommand,
    },
    /// The density thresholds the lint enforces, to plan the grouping before drafting
    Limits,
    /// The work records the skill writes in ~/.osekkai/
    Record {
        #[command(subcommand)]
        command: RecordCommand,
    },
    /// The fixed order of steps; with --check, verify a skill text keeps it
    Steps {
        /// A SKILL.md whose <!-- osekkai-step: ... --> anchors must follow the order
        #[arg(long)]
        check: Option<PathBuf>,
    },
}

#[derive(Subcommand)]
enum StateCommand {
    /// Every dimension and its values
    List,
    /// Guidance and lint rules for a declared state, e.g. `unknown=鈴木,APM purpose=inform`
    Show { declaration: Vec<String> },
}

#[derive(Subcommand)]
enum RecordCommand {
    /// Check a record's shape and lint the text it delivered, at hand-over
    Check {
        files: Vec<PathBuf>,
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Text,
    Json,
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Lint {
            files,
            format,
            require_state,
            private_terms,
        } => {
            let private_terms = match private_terms.as_deref().map(read_private_terms) {
                None => Vec::new(),
                Some(Ok(terms)) => terms,
                Some(Err(e)) => {
                    eprintln!("{e}");
                    return ExitCode::from(2);
                }
            };
            let options = osekkai::Options {
                require_state,
                private_terms,
            };
            report(&files, format, |_, src| osekkai::lint_with(src, &options))
        }
        Command::State {
            command: StateCommand::List,
        } => {
            print!("{}", osekkai::state::list());
            ExitCode::SUCCESS
        }
        Command::State {
            command: StateCommand::Show { declaration },
        } => match osekkai::State::parse(&declaration.join(" ")) {
            Ok(state) => {
                print!("{}", state.describe());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{e}");
                ExitCode::from(2)
            }
        },
        Command::Record {
            command: RecordCommand::Check { files, format },
        } => report(&files, format, |path, src| {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            osekkai::record::check(name, src)
        }),
        Command::Limits => {
            print!("{}", osekkai::rules::limits());
            ExitCode::SUCCESS
        }
        Command::Steps { check: None } => {
            print!("{}", osekkai::procedure::describe());
            ExitCode::SUCCESS
        }
        Command::Steps { check: Some(path) } => match std::fs::read_to_string(&path) {
            Ok(text) => match osekkai::procedure::check_anchors(&text) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("{}: {e}", path.display());
                    ExitCode::from(1)
                }
            },
            Err(e) => {
                eprintln!("{}: {e}", path.display());
                ExitCode::from(2)
            }
        },
    }
}

/// The names in a `--private-terms` file. A file that cannot be read or
/// lists nothing stops the run: with no names the check would pass without
/// having looked.
fn read_private_terms(path: &Path) -> Result<Vec<String>, String> {
    let list = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let terms = osekkai::rules::private_terms(&list);
    if terms.is_empty() {
        return Err(format!(
            "{}: --private-terms のファイルに語が 1 つも無い",
            path.display()
        ));
    }
    Ok(terms)
}

#[derive(serde::Serialize)]
struct FileResult<'a> {
    #[serde(rename = "filePath")]
    file_path: &'a str,
    messages: Vec<osekkai::Finding>,
}

/// Run `check` on every file and print its findings; exit 1 when any.
fn report(
    files: &[PathBuf],
    format: Format,
    check: impl Fn(&Path, &str) -> Vec<osekkai::Finding>,
) -> ExitCode {
    let mut results = Vec::new();
    for path in files {
        let src = match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("{}: {e}", path.display());
                return ExitCode::from(2);
            }
        };
        results.push((path.display().to_string(), check(path, &src)));
    }
    let found = results.iter().any(|(_, f)| !f.is_empty());
    match format {
        Format::Text => {
            for (path, findings) in &results {
                for f in findings {
                    println!("{path}:{}:{}: {}: {}", f.line, f.column, f.rule, f.message);
                }
            }
        }
        Format::Json => {
            let out: Vec<FileResult> = results
                .iter()
                .map(|(p, f)| FileResult {
                    file_path: p,
                    messages: f.clone(),
                })
                .collect();
            println!(
                "{}",
                serde_json::to_string(&out).expect("findings serialize")
            );
        }
    }
    if found {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
