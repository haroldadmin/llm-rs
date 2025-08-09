use clap::Parser;

#[derive(Parser, Debug)]
pub struct CommonArgs {
    #[arg(short, long, default_value = "gemma3:4b")]
    pub model: String,
    #[arg(short, long, default_value = "false")]
    pub verbose: bool,
    #[arg(short, long, default_value = "http://localhost:11434")]
    pub url: String,
    #[arg(short, long)]
    pub format: Option<String>,
}
