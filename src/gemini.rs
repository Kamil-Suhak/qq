use serde::{Deserialize, Serialize};
use std::io::BufRead;

use crate::models::Model;
use crate::prompt_builder::Prompt;
use crate::provider::{ApiClient, FinishReason, Response, ResponseMetadata, SendMessageInput};

const BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta/models";

#[derive(Serialize)]
struct RequestBody {
    system_instruction: Content,
    contents: Vec<Content>,
}

impl RequestBody {
    fn new(system_prompt: Prompt, user_prompt: Prompt) -> RequestBody {
        RequestBody {
            system_instruction: Content {
                parts: vec![Part {
                    text: Some(system_prompt.to_string()),
                }],
            },
            contents: vec![Content {
                parts: vec![Part {
                    text: Some(user_prompt.to_string()),
                }],
            }],
        }
    }
}

#[derive(Deserialize)]
struct ResponseBody {
    #[serde(default)]
    candidates: Vec<Candidate>,
}

#[derive(Deserialize, Default)]
struct Candidate {
    #[serde(default)]
    content: Content,
}

#[derive(Serialize, Deserialize, Default)]
struct Content {
    #[serde(default)]
    parts: Vec<Part>,
}

#[derive(Serialize, Deserialize)]
struct Part {
    text: Option<String>,
}

pub struct GeminiApiClient {
    api_key: String,
}

impl GeminiApiClient {
    pub fn from_env() -> Result<Self, String> {
        let api_key = std::env::var("GEMINI_API_KEY")
            .map_err(|_| "GEMINI_API_KEY is not set.".to_string())?;

        if api_key.trim().is_empty() {
            return Err("GEMINI_API_KEY is empty or whitespace.".to_string());
        }

        Ok(Self { api_key })
    }

    fn build_url(model: Model) -> String {
        format!("{}/{}:streamGenerateContent?alt=sse", BASE_URL, model.id())
    }
}

impl ApiClient for GeminiApiClient {
    fn send_message(
        &self,
        input: SendMessageInput,
        mut on_chunk: impl FnMut(&str),
    ) -> Result<Response, String> {
        let url = GeminiApiClient::build_url(input.model);
        let req_body = RequestBody::new(input.system_prompt, input.user_prompt);

        let mut response = ureq::post(&url)
            .header("x-goog-api-key", &self.api_key)
            .send_json(&req_body)
            .map_err(|e| e.to_string())?;

        let mut full_response = String::new();
        let buffer = std::io::BufReader::new(response.body_mut().as_reader());

        for line in buffer.lines() {
            let line = line.map_err(|e| e.to_string())?;
            let Some(l) = line.strip_prefix("data: ") else {
                continue;
            };

            let response_chunk: ResponseBody =
                serde_json::from_str(l).map_err(|e| e.to_string())?;

            let Some(candidate) = response_chunk.candidates.first() else {
                continue;
            };

            for part in &candidate.content.parts {
                let Some(t) = &part.text else {
                    continue;
                };
                on_chunk(t);
                full_response.push_str(t);
            }
        }

        if !full_response.is_empty() {
            Ok(Response {
                content: full_response,
                metadata: ResponseMetadata {
                    finish_reason: FinishReason::Stop,
                    ..Default::default()
                },
                ..Default::default()
            })
        } else {
            Err("No response from Gemini API.".to_string())
        }
    }
}
