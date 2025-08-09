use clap::{Parser, Subcommand};

mod commands;
mod providers;

#[derive(Parser, Debug)]
#[command(name = "llm")]
#[command(version = "0.1.0")]
#[command(about = "Interact with LLMs in the terminal")]
struct LLMCLI {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Generate a response for a prompt without preserving conversation history.
    Prompt {
        #[clap(flatten)]
        args: commands::prompt::PromptArgs,
    },

    /// Generate a response for a prompt in an ongoing conversation.
    Chat {
        #[clap(flatten)]
        args: commands::chat::ChatArgs,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = LLMCLI::parse();

    match args.command {
        Commands::Chat { args } => commands::chat::handle_chat(args).await?,
        Commands::Prompt { args } => commands::prompt::handle_prompt(args).await?,
    }

    Ok(())
}
