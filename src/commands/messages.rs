use clap::{Parser, Subcommand};
use rusqlite::Connection;

use crate::persistence::messages::{fetch_messages, insert_message};

#[derive(Subcommand, Debug)]
pub enum MessagesCommands {
    List,
    Create {
        #[clap(flatten)]
        args: InsertMessageArgs,
    },
}

pub fn handle_list_messages(db: &Connection) {
    let messages = fetch_messages(db);
    match messages {
        Ok(messages) => {
            for message in messages {
                println!("{}: {}", message.role, message.content);
            }
        }
        Err(err) => {
            eprintln!("Error loading messages: {}", err);
        }
    }
}

#[derive(Parser, Debug)]
pub struct InsertMessageArgs {
    #[arg(short, long, required = true)]
    role: String,
    #[arg(short, long, required = true)]
    content: String,
}

pub fn handle_insert_message(
    db: &Connection,
    args: InsertMessageArgs,
) -> Result<i64, rusqlite::Error> {
    insert_message(db, &args.role, &args.content)
}
