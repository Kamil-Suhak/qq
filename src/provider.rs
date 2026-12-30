use crate::gemini::GeminiApiClient;
use crate::models::Model;
use crate::prompt_builder::Prompt;

use std::time;

pub enum Client {
    Gemini(GeminiApiClient),
    // OpenRouter(OpenAiClient),
    // OpenAi(OpenAiClient),
}

impl Client {
    pub fn for_model(model: Model) -> Result<Self, String> {
        let mut errors = Vec::new();
        for provider in model.providers() {
            let client = match provider {
                Provider::GeminiApi => GeminiApiClient::from_env().map(Client::Gemini),
            };
            match client {
                Ok(client) => return Ok(client),
                Err(e) => errors.push(e),
            }
        }
        Err(errors.join(", "))
    }
}

impl ApiClient for Client {
    fn send_message(
        &self,
        input: SendMessageInput,
        on_chunk: impl FnMut(&str),
    ) -> Result<Response, String> {
        match self {
            Self::Gemini(client) => client.send_message(input, on_chunk),
            // Self::OpenAi(client) => client.send_message(input, on_chunk),
            // Self::OpenRouter(client) => client.send_message(input, on_chunk),
        }
    }
}

#[derive(Copy, Clone)]
pub enum Provider {
    GeminiApi,
    // OpenRouter,
    // OpenAi
}

#[derive(Default)]
pub struct Response {
    pub chain_of_thought: Option<String>,
    pub content: String,
    pub metadata: ResponseMetadata,
}

#[derive(Default)]
pub struct ResponseMetadata {
    pub thinking_token_count: Option<u32>,
    pub token_count: Option<u32>,
    pub time_to_first_token: Option<time::Duration>,
    pub finish_reason: FinishReason,
}

#[derive(Default)]
pub enum FinishReason {
    Stop,
    MaxTokens,
    Safety,        // you sick fuck
    Other(String), // you done goofed up bucko
    #[default]
    Unknown,
}

pub struct SendMessageInput {
    pub system_prompt: Prompt,
    pub user_prompt: Prompt,
    pub model: Model,
    // flags?
}

pub trait ApiClient {
    fn send_message(
        &self,
        input: SendMessageInput,
        on_chunk: impl FnMut(&str),
    ) -> Result<Response, String>;
}
