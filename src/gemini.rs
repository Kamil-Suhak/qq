use std::io::BufRead;

use serde::{Deserialize, Serialize};

use crate::models::Model;

const BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta/models";

pub struct PromptInput {
    pub model: Model,
    pub system_prompt: String,
    pub user_prompt: String,
}

//TODO: send message returns PromptOuput with model response, token count etc. for now just String

#[derive(Serialize)]
struct RequestBody {
    system_instruction: Content,
    contents: Vec<Content>,
}

#[derive(Deserialize)]
struct ResponseBody {
    #[serde(default)]
    candidates: Vec<Candidate>,
    // TODO: usageMetadata has some cool metrics - can use to compute real api costs
    // TODO: modelVersion to check if the request got rerouted internally maybe?
}

impl From<PromptInput> for RequestBody {
    fn from(input: PromptInput) -> RequestBody {
        RequestBody {
            system_instruction: Content {
                parts: vec![Part {
                    text: Some(input.system_prompt),
                }],
            },
            contents: vec![Content {
                parts: vec![Part {
                    text: Some(input.user_prompt),
                }],
            }],
        }
    }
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

pub struct GeminiClient {
    api_key: String,
}

impl GeminiClient {
    pub fn from_env() -> Result<Self, String> {
        let api_key = std::env::var("GEMINI_API_KEY")
            .map_err(|_| "GEMINI_API_KEY is not set.".to_string())?;

        if api_key.trim().is_empty() {
            return Err("GEMINI_API_KEY is empty or whitespace.".to_string());
        }

        Ok(Self { api_key })
    }

    pub fn send_message(
        &self,
        input: PromptInput,
        mut on_chunk: impl FnMut(&str),
    ) -> Result<String, String> {
        let url = Self::build_url(&input.model);
        let req_body = RequestBody::from(input);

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
            Ok(full_response)
        } else {
            Err("No response from Gemini API.".to_string())
        }
    }

    fn build_url(model: &Model) -> String {
        format!("{}/{}:streamGenerateContent?alt=sse", BASE_URL, model.id())
    }
}
