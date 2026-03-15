use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use professor_data::{build, test, BuildArgs, TestArgs};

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

fn main() {
    // Basically copying Cli::parse
    let mut matches = Cli::command().get_matches_from(wild::args());
    let res =
        Cli::from_arg_matches_mut(&mut matches).map_err(|err| err.format(&mut Cli::command()));
    let cli = res.unwrap_or_else(|e| e.exit());

    let res = match cli.command {
        Commands::Build(args) => build(args),
        Commands::Test(args) => test(args),
    };

    res.unwrap_or_else(|e| {
        e.exit();
    });
}
