use clap::error::ErrorKind;
use clap::{Args, Error};
use professor_core::types::{CardDB};
use serde_json::Value;
use std::fs;
use std::fs::{File, OpenOptions};
use std::io::{BufReader, Write};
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
    pub a: PathBuf,
    pub b: PathBuf,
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
    let a_bytes = fs::read(&args.a)?;
    let b_bytes = fs::read(&args.b)?;
    let a_cards: CardDB = bitcode::decode(&a_bytes)
        .map_err(|_| Error::new(ErrorKind::ValueValidation))?;
    let b_cards: CardDB = bitcode::decode(&b_bytes)
        .map_err(|_| Error::new(ErrorKind::ValueValidation))?;

    // Compare equality
    a_cards.compare(&b_cards)
        .map_err(|err| {
            eprintln!("Card comparison failed: \n\t{}", err);
            Error::new(ErrorKind::ValueValidation)
        })?;

    println!(
        "Test passed! Asserted that both card database files load correctly and contain the same cards."
    );

    Ok(())
}

fn parse_input(input: Vec<PathBuf>) -> clap::error::Result<CardDB> {
    // Read JSON and parse cards
    // First opens files and short-circuits if any error
    // Next maps each file into Vec<Value> using serde_json
    // Next maps each Vec<Value> into Vec<Card> using serde::Deserialize
    // Finally, flattens the Iter<Vec<Card>> into a Vec<Card>
    let files = input.into_iter()
        .map(File::open)
        .collect::<Result<Vec<_>, _>>()?;
    let json = files.into_iter()
        .map(|f| serde_json::from_reader::<_, Vec<Value>>(BufReader::new(f)).map_err(|e| Error::raw(ErrorKind::ValueValidation, e)))
        .collect::<Result<Vec<_>, _>>()?;
    let cards = json.into_iter()
        .flat_map(|v| {
            v.into_iter()
                .map(serde::Deserialize::deserialize)
                .fold(Vec::new(), |mut acc, r| {
                    match r {
                        Ok(c) => acc.push(c),
                        Err(e) => eprintln!("{e}"),
                    }
                    acc
                })
        }).collect();
    Ok(CardDB::new(cards))
}