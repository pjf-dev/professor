use clap::error::ErrorKind;
use clap::{Args, Error, Parser, Subcommand, error::Result};
use professor_core::CardDB;
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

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
    #[arg(short, long, default_value_t = true)]
    test: bool,
}

#[derive(Args, Debug)]
struct TestArgs {
    raw: PathBuf,
    #[arg(default_value = "cards.bin")]
    compiled: PathBuf,
}

fn main() {
    let cli = Cli::parse();

    let res = match cli.command {
        Commands::Build(args) => build(args),
        Commands::Test(args) => test(args),
    };

    res.unwrap_or_else(|e| {
        e.exit();
    });
}

fn build(args: BuildArgs) -> Result<()> {
    let cards = parse_input(args.input)?;
    // Safe because we just initialized cards as Some
    let bytes = bitcode::encode(&cards);
    // Drops cards early if we're not testing
    let cards = if args.test { Some(cards) } else { None };

    // test outfile arg
    let out_path = if args.output.is_dir() {
        args.output.join("cards.bin")
    } else {
        args.output.clone()
    };
    println!("Writing card set to {}", out_path.display());

    let mut file = OpenOptions::new()
        .create(true)
        .create_new(!args.force) // Forces AlreadyExists error if args.force is false
        .write(true)
        .open(&out_path)?;
    file.lock()?;
    file.write_all(bytes.as_slice())?;
    file.flush()?;
    file.unlock()?;
    drop(file);

    // Test file
    if let Some(cards) = cards {
        println!("Testing compiled cards file at {}", out_path.display());
        let bytes_read = fs::read(&out_path)?;
        let cards_read: CardDB =
            bitcode::decode(&bytes_read).map_err(|_| Error::new(ErrorKind::ValueValidation))?;

        assert_eq!(bytes, bytes_read);
        assert_eq!(cards, cards_read);
    }

    println!("Successfully compiled cards file at {}", out_path.display());

    Ok(())
}

fn test(args: TestArgs) -> Result<()> {
    // Load compiled output
    let bytes_compiled = fs::read(&args.compiled)?;
    let cards_compiled: CardDB =
        bitcode::decode(&bytes_compiled).map_err(|_| Error::new(ErrorKind::ValueValidation))?;
    // Parse input
    let cards_parsed = parse_input(args.raw)?;
    let bytes_parsed = bitcode::encode(&cards_parsed);

    // Compare equality
    assert_eq!(bytes_compiled, bytes_parsed);
    assert_eq!(cards_parsed, cards_compiled);

    println!(
        "Test passed! Asserted that raw and compiled card sets are equal in memory and on disk."
    );

    Ok(())
}

fn parse_input(input: PathBuf) -> Result<CardDB> {
    println!("Parsing card set from {}", input.display(),);
    // Load files
    let files = if input.is_dir() {
        let dir = input.read_dir()?;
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
    let mut len: usize = 0;
    let json = files
        .iter()
        .map(|file| {
            fs::read_to_string(file)
                .map_err(Error::from)
                .and_then(|str| {
                    serde_json::from_str(&str).map_err(|_| Error::new(ErrorKind::ValueValidation))
                })
        })
        .collect::<Result<Vec<serde_json::Value>>>()?;
    // Parse Cards
    let cards_raw = json
        .into_iter()
        .map(|json| {
            if let serde_json::Value::Array(arr) = json {
                len += arr.len();
                Ok(arr)
            } else {
                Err(Error::new(ErrorKind::ValueValidation))
            }
        })
        .collect::<Result<Vec<Vec<serde_json::Value>>>>()?
        .into_iter()
        .flatten()
        .collect::<Vec<serde_json::Value>>();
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
