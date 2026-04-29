use std::fs::File;

use clap::Parser;
use parser::Transform;

mod error;

pub use self::error::{Error, Result};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(long = "input", value_name = "input_file")]
    file: String,

    #[arg(long = "input-format", value_name = "format")]
    input: Transform,

    #[arg(long = "output-format", value_name = "format")]
    output: Transform,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let mut input = File::open(args.file)?;
    let mut output = std::io::stdout();

    args.output
        .from_records(args.input.into_records(&mut input)?, &mut output)?;

    Ok(())
}
