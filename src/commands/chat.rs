use clap::Parser;
use rusqlite::Connection;

use super::args::CommonArgs;
use crate::{
    persistence::messages::{fetch_messages, insert_message},
    providers::ollama::chat::{
        GenerateResponseParams, Message, StreamResponseParams, generate_response, stream_response,
    },
};

#[derive(Parser, Debug)]
pub struct ChatArgs {
    #[clap(flatten)]
    common: CommonArgs,
    prompt: String,
    #[arg(short, long, default_value_t = true, action = clap::ArgAction::Set)]
    stream: bool,
}

pub async fn handle_chat(
    args: ChatArgs,
    db: &Connection,
) -> Result<(), Box<dyn std::error::Error>> {
    let prev_messages = fetch_messages(db)?;

    if args.stream {
        let stream_params = StreamResponseParams {
            model: args.common.model,
            api_url: args.common.url,
            prompt: args.prompt,
            conversation_history: prev_messages
                .iter()
                .map(|msg| Message {
                    role: msg.role.clone(),
                    content: msg.content.clone(),
                    images: None,
                    thinking: None,
                })
                .collect(),
        };

        let response = stream_response(stream_params).await?;
        insert_message(db, "assistant", &response)?;
    } else {
        let generate_params = GenerateResponseParams {
            model: args.common.model,
            api_url: args.common.url,
            prompt: args.prompt,
        };
        let response = generate_response(generate_params).await?;
        insert_message(db, "assistant", &response)?;
    }

    Ok(())
}
