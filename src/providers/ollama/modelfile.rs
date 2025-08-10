use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct ModelParams {
    // Sets the size of the context window used to generate the next token.
    // (Default: 4096)
    pub num_ctx: Option<u64>,
    // Sets how far back for the model to look back to prevent repetition.
    // (Default: 64, 0 = disabled, -1 = num_ctx)
    pub repeat_last_n: Option<u64>,
    // Sets how strongly to penalize repetitions. A higher value (e.g., 1.5) will penalize repetitions more strongly, while a lower value (e.g., 0.9) will be more lenient.
    // (Default: 1.1)
    pub repeat_penalty: Option<f32>,
    // The temperature of the model. Increasing the temperature will make the model answer more creatively.
    // (Default: 0.8)
    pub temperature: Option<f32>,
    // Sets the random number seed to use for generation. Setting this to a specific number will make the model generate the same text for the same prompt.
    // (Default: 0)
    pub seed: Option<i64>,
    // Sets the stop sequences to use. When this pattern is encountered the LLM will stop generating text and return.
    pub stop: Option<String>,
    // Maximum number of tokens to predict when generating text.
    // (Default: -1, infinite generation)
    pub num_predict: Option<u64>,
    // Reduces the probability of generating nonsense. A higher value (e.g. 100) will give more diverse answers, while a lower value (e.g. 10) will be more conservative.
    // (Default: 40)
    pub top_k: Option<u64>,
    // Works together with top-k. A higher value (e.g., 0.95) will lead to more diverse text, while a lower value (e.g., 0.5) will generate more focused and conservative text.
    // (Default: 0.9)
    pub top_p: Option<f32>,
    // Alternative to the top_p, and aims to ensure a balance of quality and variety. The parameter p represents the minimum probability for a token to be considered, relative to the probability of the most likely token. For example, with p=0.05 and the most likely token having a probability of 0.9, logits with a value less than 0.045 are filtered out.
    // (Default: 0.0)
    pub min_p: Option<f32>,
}
