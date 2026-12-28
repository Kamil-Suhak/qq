use serde::{Serialize, Deserialize};

const BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta/models";

pub struct GeminiClient {
    api_key: String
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

    pub fn send_message(&self, input: PromptInput) -> Result<String, String> {
        let req_body = RequestBody {
            system_instruction: Content {
                parts: vec![
                    Part {
                        text: input.system_prompt,
                    },
                ],
            },
            contents: vec![
                Content {
                    parts: vec![
                        Part {
                            text: input.user_prompt,
                        }
                    ]
                },
            ],
        };
        let url = Self::build_url(&input.model_id);

        let response_json: ResponseBody = ureq::post(&url)
            .header("x-goog-api-key", &self.api_key)
            .send_json(&req_body).map_err(|e| e.to_string())?
            .body_mut()
            .read_json().map_err(|e| e.to_string())?;

        let response: &str = &response_json
                .candidates.first()
                .ok_or("Gemini API returned no response candidates".to_string())?
                .content.parts.first()
                .ok_or("Gemini API returned no response candidate parts".to_string())?
                .text;

        Ok(response.to_string())
    }

    fn build_url(model_id: &str) -> String {
        format!("{}/{}:generateContent", BASE_URL, model_id)
    }
}

pub struct PromptInput {
    pub model_id: String,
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

#[derive(Deserialize)]
struct Candidate {
    content: Content
}

#[derive(Serialize, Deserialize)]
struct Content {
    parts: Vec<Part>,
}

#[derive(Serialize, Deserialize)]
struct Part {
    text: String,
}
