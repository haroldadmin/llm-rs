use clap::Parser;
use rusqlite::Connection;

use crate::persistence::chats::{insert_message, load_messages};

pub fn handle_list_messages(db: &Connection) {
    if let Err(err) = load_messages(db) {
        eprintln!("Error loading messages: {}", err);
    };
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
