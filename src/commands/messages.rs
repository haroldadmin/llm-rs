use clap::{Parser, Subcommand};
use rusqlite::Connection;

use crate::persistence::messages::{
    delete_all_messages, delete_message, fetch_messages, find_message, insert_message,
};

#[derive(Subcommand, Debug)]
pub enum MessagesCommands {
    List,
    Create {
        #[clap(flatten)]
        args: InsertMessageArgs,
    },
    Find {
        id: i64,
    },
    Delete {
        id: i64,
    },
    DeleteAll,
}

pub fn handle_list_messages(db: &Connection) {
    let messages = fetch_messages(db);
    match messages {
        Ok(messages) => {
            for message in messages {
                println!("{}/{}: {}", message.id, message.role, message.content);
            }
        }
        Err(err) => {
            eprintln!("Error loading messages: {}", err);
        }
    }
}

pub fn handle_find_message(db: &Connection, id: i64) -> Result<(), rusqlite::Error> {
    let message = find_message(&db, id)?;
    if let Some(message) = message {
        println!("{}: {}", message.role, message.content);
    } else {
        println!("Message not found");
    }
    Ok(())
}

pub fn handle_delete_message(db: &Connection, id: i64) -> Result<(), rusqlite::Error> {
    delete_message(&db, id)?;
    Ok(())
}

pub fn handle_delete_all_messages(db: &Connection) -> Result<(), rusqlite::Error> {
    delete_all_messages(&db)?;
    Ok(())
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
