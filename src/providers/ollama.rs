use serde::{Deserialize, Serialize};

pub struct GenerateParams {
    pub model: String,
    pub prompt: String,
    pub format: Option<String>,
    pub api_url: String,
    pub verbose: bool,
}

#[derive(Serialize, Deserialize)]
struct ModelParams {
    // Sets the size of the context window used to generate the next token.
    // (Default: 4096)
    num_ctx: Option<u64>,
    // Sets how far back for the model to look back to prevent repetition.
    // (Default: 64, 0 = disabled, -1 = num_ctx)
    repeat_last_n: Option<u64>,
    // Sets how strongly to penalize repetitions. A higher value (e.g., 1.5) will penalize repetitions more strongly, while a lower value (e.g., 0.9) will be more lenient.
    // (Default: 1.1)
    repeat_penalty: Option<f32>,
    // The temperature of the model. Increasing the temperature will make the model answer more creatively.
    // (Default: 0.8)
    temperature: Option<f32>,
    // Sets the random number seed to use for generation. Setting this to a specific number will make the model generate the same text for the same prompt.
    // (Default: 0)
    seed: Option<i64>,
    // Sets the stop sequences to use. When this pattern is encountered the LLM will stop generating text and return.
    stop: Option<String>,
    // Maximum number of tokens to predict when generating text.
    // (Default: -1, infinite generation)
    num_predict: Option<u64>,
    // Reduces the probability of generating nonsense. A higher value (e.g. 100) will give more diverse answers, while a lower value (e.g. 10) will be more conservative.
    // (Default: 40)
    top_k: Option<u64>,
    // Works together with top-k. A higher value (e.g., 0.95) will lead to more diverse text, while a lower value (e.g., 0.5) will generate more focused and conservative text.
    // (Default: 0.9)
    top_p: Option<u64>,
    // Alternative to the top_p, and aims to ensure a balance of quality and variety. The parameter p represents the minimum probability for a token to be considered, relative to the probability of the most likely token. For example, with p=0.05 and the most likely token having a probability of 0.9, logits with a value less than 0.045 are filtered out.
    // (Default: 0.0)
    min_p: Option<u64>,
}

#[derive(Serialize, Deserialize)]
struct GenerateRequest {
    // the model name
    model: String,
    // the prompt to generate a response for
    prompt: String,
    // the text after the model response
    suffix: Option<String>,
    // a list of base64-encoded images (for multimodal models)
    images: Option<Vec<String>>,
    // (for thinking models) should the model think before responding?
    think: Option<bool>,
    // the format to return a response in. Format can be json or a JSON schema
    format: Option<String>,
    // additional model parameters listed in the documentation for the Modelfile such as temperature
    options: Option<ModelParams>,
    // system prompt
    system: Option<String>,
    // the prompt template to use
    template: Option<String>,
    // if false the response will be returned as a single response object, rather than a stream of objects
    stream: Option<bool>,
    // if true no formatting will be applied to the prompt. You may choose to use the raw parameter if you are specifying a full templated prompt in your request to the API
    raw: Option<String>,
    // controls how long the model will stay loaded into memory following the request
    // (default: 5m)
    keep_alive: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct GenerateResponse {
    model: String,
    created_at: String,
    response: String,
    done: bool,
    done_reason: Option<String>,
    context: Option<Vec<i32>>,
    total_duration: Option<u64>,
    load_duration: Option<u64>,
    prompt_eval_count: Option<u64>,
    prompt_eval_duration: Option<u64>,
    eval_count: Option<u64>,
    eval_duration: Option<u64>,
}

pub async fn generate_stream(
    params: GenerateParams,
) -> Result<InferenceStats, Box<dyn std::error::Error>> {
    let generate_url =
        reqwest::Url::parse(&params.api_url).and_then(|url| url.join("/api/generate"))?;

    let req = GenerateRequest {
        model: params.model,
        prompt: params.prompt,
        format: params.format,
        stream: Some(true),
        suffix: None,
        images: None,
        keep_alive: None,
        options: None,
        raw: None,
        system: None,
        template: None,
        think: None,
    };

    let req_body = serde_json::to_string(&req)?;
    if params.verbose {
        println!("POST /api/generate | model: {}", req.model);
    }

    let mut res = reqwest::Client::new()
        .post(generate_url)
        .header("content-type", "application/json")
        .body(req_body)
        .send()
        .await?;

    if res.status() != reqwest::StatusCode::OK {
        let err_msg = format!("Received status code: {}", res.status());
        return Err(err_msg.into());
    }

    return stream_response(&mut res).await;
}

pub async fn generate_repsonse(
    params: GenerateParams,
) -> Result<InferenceStats, Box<dyn std::error::Error>> {
    let generate_url =
        reqwest::Url::parse(&params.api_url).and_then(|url| url.join("/api/generate"))?;

    let req = GenerateRequest {
        model: params.model,
        prompt: params.prompt,
        format: params.format,
        stream: Some(false),
        suffix: None,
        images: None,
        keep_alive: None,
        options: None,
        raw: None,
        system: None,
        template: None,
        think: None,
    };

    let req_body = serde_json::to_string(&req)?;
    if params.verbose {
        println!("POST /api/generate | model: {}", req.model);
    }

    let res = reqwest::Client::new()
        .post(generate_url)
        .header("content-type", "application/json")
        .body(req_body)
        .send()
        .await?;

    if res.status() != reqwest::StatusCode::OK {
        let err_msg = format!("Received status code: {}", res.status());
        return Err(err_msg.into());
    }

    let raw_res_body = res.bytes().await?;
    let res_body: GenerateResponse = serde_json::from_slice(&raw_res_body)?;

    println!("{}", res_body.response);

    return parse_inference_stats(&res_body);
}

async fn stream_response(
    res: &mut reqwest::Response,
) -> Result<InferenceStats, Box<dyn std::error::Error>> {
    while let Some(bytes) = res.chunk().await? {
        let res: GenerateResponse = serde_json::from_slice(&bytes)?;
        if !res.done {
            print!("{}", res.response);
            continue;
        }

        println!("");
        return parse_inference_stats(&res);
    }

    Err("Stream ended without a final response".into())
}

pub struct InferenceStats {
    total_duration: std::time::Duration,
    tokens_per_second: f64,
}

impl std::fmt::Display for InferenceStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:.2}s ({:.2} tok/s)",
            self.total_duration.as_secs(),
            self.tokens_per_second
        )
    }
}

fn parse_inference_stats(
    r: &GenerateResponse,
) -> Result<InferenceStats, Box<dyn std::error::Error>> {
    if !r.done {
        return Err("Can't calculate stats from non-final response".into());
    }

    let duration_nanos = r.total_duration.unwrap_or_default();
    let total_duration = std::time::Duration::from_nanos(duration_nanos);

    let eval_count = r.eval_count.unwrap_or_default();
    let eval_duration_nanos = r.eval_duration.unwrap_or_default();
    let tokens_per_second = ((eval_count as f64) * 1_000_000_000_f64) / eval_duration_nanos as f64;

    return Ok(InferenceStats {
        total_duration,
        tokens_per_second,
    });
}
