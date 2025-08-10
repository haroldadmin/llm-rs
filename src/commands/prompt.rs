use clap::Parser;

use crate::providers::ollama::generate::{GenerateParams, generate_response, generate_stream};

use super::args::CommonArgs;

#[derive(Parser, Debug)]
pub struct PromptArgs {
    #[clap(flatten)]
    pub common: CommonArgs,
    #[arg(short, long, default_value_t = true, action = clap::ArgAction::Set)]
    pub stream: bool,
    pub prompt: String,
}

pub async fn handle_prompt(args: PromptArgs) -> Result<(), Box<dyn std::error::Error>> {
    let generate_params = GenerateParams {
        prompt: args.prompt,
        model: args.common.model,
        api_url: args.common.url,
        format: args.common.format,
        verbose: args.common.verbose,
    };

    let stats = if args.stream {
        generate_stream(generate_params).await?
    } else {
        generate_response(generate_params).await?
    };

    if args.common.verbose {
        println!("{}", stats)
    }

    Ok(())
}
