use clap::Parser;

use super::args::CommonArgs;
use crate::providers::ollama::chat::{
    GenerateResponseParams, StreamResponseParams, generate_response, stream_response,
};

#[derive(Parser, Debug)]
pub struct ChatArgs {
    #[clap(flatten)]
    common: CommonArgs,
    prompt: String,
    #[arg(short, long, default_value_t = true, action = clap::ArgAction::Set)]
    stream: bool,
}

pub async fn handle_chat(args: ChatArgs) -> Result<(), Box<dyn std::error::Error>> {
    if args.stream {
        let stream_params = StreamResponseParams {
            model: args.common.model,
            api_url: args.common.url,
            prompt: args.prompt,
        };

        stream_response(stream_params).await?;
    } else {
        let generate_params = GenerateResponseParams {
            model: args.common.model,
            api_url: args.common.url,
            prompt: args.prompt,
        };
        generate_response(generate_params).await?;
    }

    Ok(())
}
