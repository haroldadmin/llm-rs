use clap::{CommandFactory, Parser, Subcommand};

use crate::{
    commands::{
        args::CommonArgs,
        messages::MessagesCommands,
        prompt::{PromptArgs, handle_prompt},
    },
    persistence::init::init_db,
};

mod commands;
mod persistence;
mod providers;

#[derive(Parser, Debug)]
#[command(name = "llm")]
#[command(version = "0.1.0")]
#[command(about = "Interact with LLMs in the terminal")]
struct LLMCLI {
    #[command(subcommand)]
    command: Option<Commands>,
    prompt: Option<String>,
    #[clap(flatten)]
    common: CommonArgs,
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

    /// Manage messages stored in the conversation history.
    Messages {
        #[command(subcommand)]
        command: MessagesCommands,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = init_db()?;
    let args = LLMCLI::parse();

    if let Some(command) = args.command {
        match command {
            Commands::Chat { args } => commands::chat::handle_chat(args, &db).await?,
            Commands::Prompt { args } => commands::prompt::handle_prompt(args).await?,
            Commands::Messages { command } => match command {
                MessagesCommands::List => commands::messages::handle_list_messages(&db),
                MessagesCommands::Create { args } => {
                    commands::messages::handle_insert_message(&db, args)?;
                }
                MessagesCommands::Find { id } => {
                    commands::messages::handle_find_message(&db, id)?;
                }
                MessagesCommands::Delete { id } => {
                    commands::messages::handle_delete_message(&db, id)?;
                }
                MessagesCommands::DeleteAll => {
                    commands::messages::handle_delete_all_messages(&db)?;
                }
            },
        }

        std::process::exit(0);
    }

    if let Some(prompt) = args.prompt {
        let args = PromptArgs {
            common: args.common,
            prompt: prompt,
            stream: true,
        };

        handle_prompt(args).await?;
        std::process::exit(0);
    }

    LLMCLI::command().print_help()?;
    std::process::exit(1);
}
