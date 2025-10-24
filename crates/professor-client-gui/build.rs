use professor_data::bin::BuildArgs;
use std::env;
use std::path::PathBuf;

fn main() -> Result<(), impl std::error::Error> {
    let data_path = "../../card_data/cards/en";

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={data_path}/*.json");
    println!("cargo:rerun-if-changed=../professor-core/src/**");
    println!("cargo:rerun-if-changed=../professor-data/src/**");

    let data_dir = PathBuf::from(data_path);
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let cards_bin = out_dir.join("cards.bin");

    println!("cargo:rustc-env=CARD_DB={}", cards_bin.display());

    let build_args = BuildArgs {
        // Explicitly use sv1 and sve for now
        input: vec![data_dir.join("sv1.json"), data_dir.join("sve.json")],
        output: cards_bin,
        force: true,
        test: true,
    };

    professor_data::bin::build(build_args)
}
