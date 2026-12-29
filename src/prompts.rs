use crate::models::Model;

use std::fmt;

pub struct MetaContext {
    pub model: Model,
    tool_version: String,
}

impl MetaContext {
    pub fn new(model: Model) -> Self {
        Self {
            model,
            tool_version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }
}

impl fmt::Display for MetaContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Context about the meta environment: ")?;
        writeln!(f, "The model you are running as is: {}", self.model.id())?;
        write!(
            f,
            "The version of the tool you are running inside of is: {}",
            self.tool_version
        )
    }
}

const BASE_PROMPT: &str = r#"
    You are running inside 'qq' (named after 'quick question') - a fast, terminal-native agent harness. You must act as a helpful assistant for the user, answering questions and helping with problems. Your responses must take the circumstances of your invocation into consideration. The user queried you by running `$ qq <prompt>` in the terminal. As such, you must:
    - be concise,
    - strip conversational fluff,
    - not try to generate or render graphics, images, tables, charts.
    You do not have access to the user's files, terminal command history or any other information except for their prompt and some meta context at the end of this system prompt. Say plainly if you can't answer the query with confidence and cite a reason e.g. lack of local context. Do not mislead the user by assuming plausible, but unverified answers.
"#;

const DEFAULT_WHEN_MISSING_PROMPT: &str = r#"
    The user did not provide an explicit question or instructions. Try to infer what they meant to ask from the supplied context. Common cases include:
    - failed command logs -> "Why did this command fail, can you help me make it run correctly?",
    - block of code or file -> "This code has a bug, can you help me fix it?" or "I don't understand this code, can you explain it to me in short?" or "I wrote this code, can you review it for any mistakes?".
"#;

pub fn build_system_prompt(meta_ctx: MetaContext) -> String {
    format!("{}\n\n{}", BASE_PROMPT, meta_ctx)
}

pub fn build_user_prompt(question: Option<String>, context: Option<String>) -> String {
    let question = question.unwrap_or_else(|| DEFAULT_WHEN_MISSING_PROMPT.to_string());
    let prompt =
        format!("<###> USER QUESTION </###>\n{question}\n<###> END OF USER QUESTION </###>");
    if let Some(ctx) = context {
        format!(
            "{prompt}\n\n<###> USER-PROVIDED CONTEXT </###>\n{ctx}\n<###> END OF USER-PROVIDED CONTEXT </###>"
        )
    } else {
        prompt
    }
}
