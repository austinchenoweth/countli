use std::fs;

use anyhow::Result;
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, Default)]
struct CounterData {
    total: u32,
    name: Option<String>,
}

const COUNTER_FILE: &str = "counter.json";

fn read_counter() -> CounterData {
    match fs::read_to_string(COUNTER_FILE) {
        Ok(data) => serde_json::from_str(&data).unwrap_or_default(),
        Err(_) => CounterData {
            total: 0,
            name: None,
        },
    }
}

fn write_counter(data: CounterData) -> Result<()> {
    let json = serde_json::to_string_pretty(&data).unwrap();
    fs::write(COUNTER_FILE, json).unwrap();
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
    #[command(alias = "n")]
    Name {
        #[arg()]
        name: String,
    },
    #[command(alias = "a")]
    Add {
        #[arg(default_value = "1")]
        amount: u32,
    },
    #[command(alias = "t")]
    Total,
    #[command(alias = "c")]
    Clear,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let counter = &mut read_counter();

    match &cli.command {
        Commands::Name { name } => {
            counter.name = Some(name.clone());
            write_counter(counter.clone())?;
        }
        Commands::Add { amount } => {
            counter.total += amount;
            write_counter(counter.clone())?;
        }
        Commands::Clear => {
            counter.total = 0;
            write_counter(counter.clone())?;
        }
        Commands::Total => {
            let name: String;
            if let Some(n) = counter.name.clone() {
                name = n;
            } else {
                name = "Counter".to_string();
            }
            println!("{} Total: {}", name, counter.total);
        }
    }
    Ok(())
}
