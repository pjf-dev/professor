use clap::{Args, Parser, Subcommand};
use professor_core::CardDB;
use std::fs;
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
    Test(TestArgs),
}

#[derive(Args, Debug)]
struct BuildArgs {
    input: PathBuf,
    #[arg(default_value = "cards.bin")]
    output: PathBuf,
    #[arg(short, long)]
    force: bool,
}

#[derive(Args, Debug)]
struct TestArgs {
    raw: PathBuf,
    #[arg(default_value = "cards.bin")]
    compiled: PathBuf,
}

#[derive(Error, Debug)]
enum CliError {
    #[error("Error {0} while reading / writing file {1}")]
    Io(#[source] std::io::Error, PathBuf),
    #[error("No valid json file(s) were found in/at {}", .0.display())]
    NoValidJson(PathBuf),
    #[error("Unable to decode file at {} into card database. Encountered error: {}", .0.display(), .1)]
    InvalidCardBytes(PathBuf, bitcode::Error),
}

fn main() -> Result<(), CliError> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Build(args) => build(args),
        Commands::Test(args) => test(args),
    }
}

fn build(args: BuildArgs) -> Result<(), CliError> {
    let cards = parse_input(args.input)?;
    let bytes = bitcode::encode(&cards);
    drop(cards); // Early drop to free memory

    // test outfile arg
    let out_path = if args.output.is_dir() {
        args.output.join("cards.bin")
    } else {
        args.output.clone()
    };
    println!(
        "Writing card set to {}",
        out_path.display()
    );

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

    fs::write(&out_path, bytes)
        .map_err(|e| CliError::Io(e, out_path))?;

    Ok(())
}

fn test(args: TestArgs) -> Result<(), CliError> {
    // Load compiled output
    let bytes_compiled = fs::read(&args.compiled)
        .map_err(|err| CliError::Io(err, args.compiled.clone()))?;
    let cards_compiled: CardDB = bitcode::decode(&bytes_compiled)
        .map_err(|err| CliError::InvalidCardBytes(args.compiled, err))?;
    // Parse input
    let cards_parsed = parse_input(args.raw)?;
    let bytes_parsed = bitcode::encode(&cards_parsed);

    // Compare equality
    assert_eq!(bytes_compiled, bytes_parsed);
    assert_eq!(cards_parsed, cards_compiled);

    println!("Test passed! Asserted that raw and compiled card sets are equal in memory and on disk.");

    Ok(())
}

fn parse_input(input: PathBuf) -> Result<CardDB, CliError> {
    println!(
        "Parsing card set from {}",
        input.display(),
    );
    // Load files
    let files = if input.is_dir() {
        let dir = input
            .read_dir()
            .map_err(|err| CliError::Io(err, input.clone()))?;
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
        if let Some(ext) = input.extension()
            && ext == "json"
        {
            vec![input.clone()]
        } else {
            vec![]
        }
    };
    // Read JSON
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
    // Parse Cards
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
        for err in &cards.errors {
            eprintln!("{err}");
        }
    }
    Ok(cards.cards)
}