use std::fs::File;

use clap::Parser;
use parser::Transform;

mod error;

pub use self::error::{Error, Result};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(long = "file1", value_name = "file1")]
    left: String,

    #[arg(long = "format1", value_name = "format1")]
    left_format: Transform,

    #[arg(long = "file2", value_name = "file2")]
    right: String,

    #[arg(long = "format2", value_name = "format2")]
    right_format: Transform,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let mut left = File::open(&args.left)?;
    let mut right = File::open(&args.right)?;

    let mut lrecs = args.left_format.into_records(&mut left)?;
    let mut rrecs = args.right_format.into_records(&mut right)?;

    lrecs.sort();
    rrecs.sort();

    let mut the_same = true;
    for (i, _) in lrecs
        .iter()
        .zip(rrecs.iter())
        .enumerate()
        .filter(|(_, (l, r))| *l != *r)
    {
        the_same = false;
        println!("Transactions at position: `{}` are different.", i + 1);
    }

    if the_same {
        println!(
            "The transaction records in '{}' and '{}' are identical.",
            args.left, args.right
        );
    }

    Ok(())
}
