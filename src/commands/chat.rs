use clap::Parser;

use super::args::CommonArgs;

#[derive(Parser, Debug)]
pub struct ChatArgs {
    #[clap(flatten)]
    common: CommonArgs,
    prompt: String,
}

pub async fn handle_chat(args: ChatArgs) -> Result<(), Box<dyn std::error::Error>> {
    let _ = args;
    unimplemented!("Not implemented yet")
}
