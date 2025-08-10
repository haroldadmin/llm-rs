use clap::{Parser, Subcommand};

use crate::{commands::messages::InsertMessageArgs, persistence::init::init_db};

mod commands;
mod persistence;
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

    Messages {
        #[command(subcommand)]
        command: MessagesCommands,
    },
}

#[derive(Subcommand, Debug)]
enum MessagesCommands {
    List,
    Create {
        #[clap(flatten)]
        args: InsertMessageArgs,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = init_db()?;
    let args = LLMCLI::parse();

    match args.command {
        Commands::Chat { args } => commands::chat::handle_chat(args, &db).await?,
        Commands::Prompt { args } => commands::prompt::handle_prompt(args).await?,
        Commands::Messages { command } => match command {
            MessagesCommands::List => commands::messages::handle_list_messages(&db),
            MessagesCommands::Create { args } => {
                commands::messages::handle_insert_message(&db, args)?;
                ()
            }
        },
    }

    Ok(())
}
