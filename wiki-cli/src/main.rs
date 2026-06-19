use clap::{Parser, Subcommand};
use wiki::{Config, WikiClient};

#[derive(Debug, Parser)]
#[command(name = "wiki")]
#[command(about = "Agent-friendly Wikipedia CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    Search {
        query: String,
        #[arg(long, default_value_t = 10)]
        limit: u32,
    },
    Resolve {
        title: String,
    },
    Page {
        title: String,
    },
    Extract {
        #[command(subcommand)]
        command: ExtractCommands,
    },
}

#[derive(Debug, Subcommand)]
enum ExtractCommands {
    Tables { title: String },
    Series { title: String },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let client = WikiClient::new(Config::default()).await?;

    match cli.command {
        Commands::Search { query, limit } => {
            let output = client.search(&query, limit).await?;
            println!("{}", serde_json::to_string(&output)?);
        }
        Commands::Resolve { title } => {
            let output = client.resolve(&title).await?;
            println!("{}", serde_json::to_string(&output)?);
        }
        Commands::Page { title } => {
            let output = client.page(&title).await?;
            println!("{}", serde_json::to_string(&output)?);
        }
        Commands::Extract { command } => match command {
            ExtractCommands::Tables { title } => {
                let output = client.extract_tables(&title).await?;
                println!("{}", serde_json::to_string(&output)?);
            }
            ExtractCommands::Series { title } => {
                let output = client.extract_series(&title).await?;
                println!("{}", serde_json::to_string(&output)?);
            }
        },
    }

    Ok(())
}
