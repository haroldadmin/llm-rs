use clap::Parser;

use crate::ollama::{GenerateParams, generate_stream};

mod ollama;

#[derive(Parser, Debug)]
#[command(name = "llm")]
#[command(version = "0.1.0")]
#[command(about = "Interact with LLMs in the terminal")]
struct Args {
    prompt: String,
    #[arg(short, long, default_value = "gemma3:4b")]
    model: String,
    #[arg(short, long, default_value = "false")]
    verbose: bool,
    #[arg(short, long, default_value = "http://localhost:11434")]
    url: String,
    #[arg(short, long)]
    format: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let stats = generate_stream(GenerateParams {
        model: args.model,
        prompt: args.prompt,
        format: args.format,
        api_url: args.url,
        verbose: args.verbose,
    })
    .await?;

    if args.verbose {
        println!("{}", stats)
    }

    Ok(())
}
