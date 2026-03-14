use clap::error::ErrorKind;
use clap::{Args, Error};
use professor_core::types::{Card, CardDB};
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

#[derive(Args, Debug)]
pub struct BuildArgs {
    pub input: Vec<PathBuf>,
    #[arg(default_value = "cards.bin", short = 'o', long)]
    pub output: PathBuf,
    #[arg(short = 'f', long)]
    pub force: bool,
    #[arg(short = 't', long)]
    pub test: bool,
}

#[derive(Args, Debug)]
pub struct TestArgs {
    #[arg(short = 'r', long)]
    pub raw: Vec<PathBuf>,
    #[arg(default_value = "cards.bin", short = 'c', long)]
    pub compiled: PathBuf,
}

pub fn build(args: BuildArgs) -> clap::error::Result<()> {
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
        .truncate(true)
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

        if cards != cards_read {
            eprintln!("Card comparison failed: cards_db != cards_read");
            return Err(Error::new(ErrorKind::ValueValidation));
        }
    }

    println!("Successfully compiled cards file at {}", out_path.display());

    // Todo: Add compression + flag

    Ok(())
}

pub fn test(args: TestArgs) -> clap::error::Result<()> {
    // Load compiled output
    let bytes_compiled = fs::read(&args.compiled)?;
    let cards_compiled: CardDB =
        bitcode::decode(&bytes_compiled).map_err(|_| Error::new(ErrorKind::ValueValidation))?;
    // Parse input
    let cards_parsed = parse_input(args.raw)?;
    // let bytes_parsed = bitcode::encode(&cards_parsed);

    // Compare equality
    if cards_parsed != cards_compiled {
        eprintln!("Card comparison failed: cards_parsed != cards_compiled");
        return Err(Error::new(ErrorKind::ValueValidation));
    }

    println!(
        "Test passed! Asserted that raw and compiled card sets are equal in memory and on disk."
    );

    Ok(())
}

fn parse_input(input: Vec<PathBuf>) -> clap::error::Result<CardDB> {
    // Read JSON
    let mut len: usize = 0;
    let json = input
        .iter()
        .map(|file| {
            println!("Reading file {}", file.display());
            fs::read_to_string(file)
                .map_err(Error::from)
                .and_then(|str| {
                    serde_json::from_str(&str).map_err(|_| Error::new(ErrorKind::ValueValidation))
                })
        })
        .collect::<clap::error::Result<Vec<serde_json::Value>>>()?;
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
        .collect::<clap::error::Result<Vec<Vec<serde_json::Value>>>>()?
        .into_iter()
        .flatten()
        .collect::<Vec<serde_json::Value>>();
    #[cfg(not(feature = "core-parser"))]
    {
        let parse_data = crate::parser::parse_all(&cards_raw);
        if !parse_data.errors.is_empty() {
            eprintln!(
                "{} errors encountered while parsing card json:",
                parse_data.errors.len()
            );
            for err in &parse_data.errors {
                eprintln!("{err}");
            }
        }
        let cards = parse_data.cards;
        Ok(cards)
    }
    #[cfg(feature = "core-parser")]
    {
        let mut cards = Vec::new();
        for raw_card in cards_raw {
            match serde::Deserialize::deserialize(raw_card) {
                Ok(card) => cards.push(card),
                Err(err) => eprintln!("{err}"),
            }
        }
        Ok(CardDB::new(cards))
    }
}