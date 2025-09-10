use clap::{Args, Parser, Subcommand};
use std::fs::File;
use std::io::{Read, Write};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Build(BuildArgs),
}

#[derive(Args, Debug)]
struct BuildArgs {
    input: PathBuf,
    #[arg(default_value = "cards.bin")]
    output: PathBuf,
    #[arg(short, long)]
    force: bool,
}

#[derive(Error, Debug)]
enum CliError {
    #[error("Error {0} while reading / writing file {1}")]
    Io(#[source] std::io::Error, PathBuf),
    #[error("No valid json file(s) were found in/at {}", .0.display())]
    NoValidJson(PathBuf),
    #[error(transparent)]
    Serialization(#[from] rkyv::rancor::Error)
}

fn main() -> Result<(), CliError> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Build(args) => {
            println!(
                "Building card set from {} to {}",
                args.input.display(),
                args.output.display()
            );
            let files = if args.input.is_dir() {
                let dir = args
                    .input
                    .read_dir()
                    .map_err(|err| CliError::Io(err, args.input.clone()))?;
                dir.filter_map(|f| {
                    f.ok().and_then(|f| {
                        if let Some(ext) = f.path().extension()
                            && ext == "json"
                        {
                            Some(f.path())
                        } else {
                            None
                        }
                    })
                })
                .collect::<Vec<PathBuf>>()
            } else {
                if let Some(ext) = args.input.extension()
                    && ext == "json"
                {
                    vec![args.input.clone()]
                } else {
                    vec![]
                }
            };

            let json = files
                .iter()
                .filter_map(|f| {
                    let res = File::open(f)
                        .map(|mut f| {
                            let mut buf = String::new();
                            f.read_to_string(&mut buf).unwrap();
                            buf
                        })
                        .map_err(|err| CliError::Io(err, f.clone()));
                    match res {
                        Ok(str) => match serde_json::from_str(&str) {
                            Ok(json) => Some(json),
                            Err(err) => {
                                eprintln!("Error parsing json file {}: {err}", f.display());
                                None
                            }
                        },
                        Err(err) => {
                            eprintln!("{err}");
                            None
                        }
                    }
                })
                .collect::<Vec<serde_json::Value>>();
            if !json.is_empty() {
                let mut cards_raw = Vec::new();
                for mut j in json {
                    let obj = j.as_array_mut();
                    if let Some(obj) = obj {
                        cards_raw.append(obj)
                    } else {
                        // do something
                    }
                }
                let cards = professor_data::parser::parse(&cards_raw);
                if !cards.errors.is_empty() {
                    eprintln!(
                        "{} errors encountered while parsing card json:",
                        cards.errors.len()
                    );
                    for err in cards.errors {
                        eprintln!("{err}");
                    }
                }
                let cards = cards.cards;
                
                let bytes = rkyv::to_bytes(&cards).map_err(CliError::Serialization)?;

                // test outfile arg
                let out_path = if args.output.is_dir() {
                    args.output.join("cards.bin")
                } else {
                    args.output.clone()
                };

                if out_path.exists() {
                    if args.force {
                        std::fs::remove_file(&out_path).unwrap();
                    } else {
                        return Err(CliError::Io(
                            std::io::Error::new(
                                std::io::ErrorKind::AlreadyExists,
                                "File already exists",
                            ),
                            out_path.clone(),
                        ));
                    }
                }
                let mut out_file = File::create(out_path.clone())
                    .map_err(|err| CliError::Io(err, out_path.clone()))?;

                out_file.write_all(&bytes)
                    .map_err(|err| CliError::Io(err, out_path.clone()))?;

                Ok(())
            } else {
                return Err(CliError::NoValidJson(args.input));
            }
        }
    }
}
