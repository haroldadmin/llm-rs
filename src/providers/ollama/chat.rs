use std::str::FromStr;

use serde::{Deserialize, Serialize};

use super::modelfile::ModelParams;

#[derive(Serialize, Deserialize, Clone)]
pub struct Message {
    pub role: String,
    pub content: String,
    pub thinking: Option<String>,
    pub images: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    think: Option<bool>,
    stream: Option<bool>,
    options: Option<ModelParams>,
    format: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct ChatResponse {
    model: String,
    created_at: String,
    message: Message,
    done: bool,
    total_duration: Option<u64>,
    load_duration: Option<u64>,
    prompt_eval_count: Option<u64>,
    prompt_eval_duration: Option<u64>,
    eval_count: Option<u64>,
    eval_duration: Option<u64>,
}

pub struct GenerateResponseParams {
    pub model: String,
    pub prompt: String,
    pub api_url: String,
}

pub async fn generate_response(
    params: GenerateResponseParams,
) -> Result<String, Box<dyn std::error::Error>> {
    let completions_url =
        reqwest::Url::from_str(&params.api_url).and_then(|url| url.join("/api/chat"))?;

    let req_body = serde_json::to_string(&ChatRequest {
        model: params.model,
        messages: vec![Message {
            role: String::from("user"),
            content: params.prompt,
            images: None,
            thinking: None,
        }],
        stream: Some(false),
        format: None,
        options: None,
        think: None,
    })?;

    let res = reqwest::Client::new()
        .post(completions_url)
        .header("content-type", "application/json")
        .body(req_body)
        .send()
        .await?;

    if res.status() != reqwest::StatusCode::OK {
        let err_message = format!(
            "Received non 200 response: {}\n{}",
            res.status(),
            res.text().await?
        );
        return Err(err_message.into());
    }

    let raw_res_body = res.bytes().await?;
    let res_body: ChatResponse = serde_json::from_slice(&raw_res_body)?;

    assert!(res_body.done, "Response is not complete");

    println!("{}", res_body.message.content);

    Ok(res_body.message.content)
}

pub struct StreamResponseParams {
    pub model: String,
    pub prompt: String,
    pub api_url: String,
    pub conversation_history: Vec<Message>,
}

pub async fn stream_response(
    params: StreamResponseParams,
) -> Result<String, Box<dyn std::error::Error>> {
    let completions_url =
        reqwest::Url::from_str(&params.api_url).and_then(|url| url.join("/api/chat"))?;

    let message = Message {
        role: String::from("user"),
        content: params.prompt,
        images: None,
        thinking: None,
    };

    let mut conversation: Vec<Message> = params.conversation_history.clone();
    conversation.push(message);

    let req_body = serde_json::to_string(&ChatRequest {
        model: params.model,
        messages: conversation,
        stream: Some(true),
        format: None,
        options: None,
        think: None,
    })?;

    let mut res = reqwest::Client::new()
        .post(completions_url)
        .header("content-type", "application/json")
        .body(req_body)
        .send()
        .await?;

    if res.status() != reqwest::StatusCode::OK {
        let err_message = format!(
            "Received non 200 response: {}\n{}",
            res.status(),
            res.text().await?
        );
        return Err(err_message.into());
    }

    let mut fragments: Vec<String> = Vec::new();

    while let Some(chunk) = res.chunk().await? {
        let parsed_chunk: ChatResponse = serde_json::from_slice(&chunk)?;
        let fragment = parsed_chunk.message.content;

        print!("{}", fragment);

        fragments.push(fragment);
    }

    println!();

    let response = fragments.join("");
    Ok(response)
}
