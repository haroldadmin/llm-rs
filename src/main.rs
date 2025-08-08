use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "llm")]
#[command(version = "0.1.0")]
#[command(about = "Interact with LLMs in the terminal")]
struct Args {
    prompt: String,
}

fn main() {
    let cli = Args::parse();
    println!("Prompt: {}", cli.prompt);
}
