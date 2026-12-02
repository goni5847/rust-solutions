use anyhow::Result;
use clap::Parser;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

use crate::Flag::{Blank, Empty, Number};

#[derive(Debug, Parser)]
#[command(author, version, about)]
/// Rust version of `cat`
struct Args {
    /// Input file(s)
    #[arg(value_name = "FILE", default_value = "-")]
    files: Vec<String>,

    /// Number lines
    #[arg(short('n'), long("number"), conflicts_with("number_nonblank_lines"))]
    number_lines: bool,

    /// Number non-blank lines
    #[arg(short('b'), long("number-nonblank"))]
    number_nonblank_lines: bool,
}

enum Flag {
    Empty,
    Number,
    Blank,
}

fn open(filename: &str) -> Result<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}

fn read_file(caixa: Box<dyn BufRead>, flag: Flag) {
    let mut count = 1;

    for line in caixa.lines() {
        match line {
            Err(err) => eprintln!("Failed to read line: {err}"),
            Ok(string) => match flag {
                Empty => println!("{string}"),
                Number => {
                    println!("{count:>6}\t{string}");
                    count += 1;
                }
                Blank => {
                    if !string.is_empty() {
                        println!("{count:>6}\t{string}");
                        count += 1;
                    } else {
                        println!();
                    }
                }
            },
        }
    }
}

fn run(args: Args) -> Result<()> {
    for filename in args.files {
        match open(&filename) {
            Err(err) => eprintln!("Failed to open {filename}: {err}"),
            Ok(caixa) => {
                if args.number_lines {
                    read_file(caixa, Flag::Number);
                } else if args.number_nonblank_lines {
                    read_file(caixa, Flag::Blank);
                } else {
                    read_file(caixa, Flag::Empty);
                }
            }
        }
    }

    Ok(())
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
