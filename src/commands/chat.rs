use clap::Parser;

use super::args::CommonArgs;
use crate::providers::ollama::chat::{GenerateResponseParams, generate_response};

#[derive(Parser, Debug)]
pub struct ChatArgs {
    #[clap(flatten)]
    common: CommonArgs,
    prompt: String,
}

pub async fn handle_chat(args: ChatArgs) -> Result<(), Box<dyn std::error::Error>> {
    let generate_params = GenerateResponseParams {
        model: args.common.model,
        api_url: args.common.url,
        prompt: args.prompt,
    };

    generate_response(generate_params).await?;

    Ok(())
}
