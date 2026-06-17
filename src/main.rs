use anyhow::Result;
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{read_to_string, write};

#[derive(Clone, Serialize, Deserialize, Default)]
struct Counters {
    counters: HashMap<String, u32>,
}

const COUNTER_FILE: &str = "counter.json";

fn read_counter() -> Counters {
    match read_to_string(COUNTER_FILE) {
        Ok(data) => serde_json::from_str(&data).unwrap_or_default(),
        Err(_) => Counters {
            counters: HashMap::new(),
        },
    }
}

fn write_counter(data: Counters) -> Result<()> {
    let json = serde_json::to_string_pretty(&data).unwrap();
    write(COUNTER_FILE, json).unwrap();
    Ok(())
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Adds by an Amount to the Counter
    #[command(alias = "a")]
    Add {
        name: String,
        #[arg(default_value = "1")]
        amount: u32,
    },
    #[command(alias = "t")]
    Total {
        name: String,
    },
    #[command(alias = "c")]
    Clear {
        name: String,
    },
    Totals,
    ClearAll,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let data = &mut read_counter();

    match &cli.command {
        Commands::Add { name, amount } => {
            *data.counters.entry(name.clone()).or_insert(0) += amount;
            write_counter(data.clone())?;
        }
        Commands::Clear { name } => {
            data.counters.remove(name);
            write_counter(data.clone())?;
        }
        Commands::Total { name } => {
            let total = data.counters.get(&name.clone()).unwrap_or(&0);
            println!("{}: {}", name, total);
        }
        Commands::Totals => {
            for (name, total) in &data.counters {
                println!("{}: {}", name, total);
            }
        }
        Commands::ClearAll => {
            for (name, _) in data.counters.clone() {
                data.counters.remove(&name);
            }
            write_counter(data.clone())?;
        }
    }
    Ok(())
}
