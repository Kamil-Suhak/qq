use std::fmt;

use crate::models::Model;
use crate::prompts;

pub struct Prompt {
    blocks: Vec<PromptBlock>,
}

impl fmt::Display for Prompt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for block in self.blocks.iter().filter(|b| !b.content.trim().is_empty()) {
            writeln!(f, "{block}")?;
        }
        Ok(())
    }
}

struct PromptBlock {
    tag: String,
    content: String,
}

impl fmt::Display for PromptBlock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.content.trim().is_empty() {
            return Ok(());
        }
        writeln!(
            f,
            "<{tag}>\n{content}\n</{tag}>",
            tag = self.tag,
            content = self.content
        )?;
        Ok(())
    }
}

pub struct MetaContext {
    pub model: Model,
    tool_version: String,
    operating_system: String,
    shell: Option<String>,
}

impl MetaContext {
    pub fn new(model: Model) -> Self {
        let shell = std::env::var("SHELL").ok();
        Self {
            model,
            tool_version: env!("CARGO_PKG_VERSION").to_string(),
            operating_system: std::env::consts::OS.to_string(),
            shell,
        }
    }
}

impl fmt::Display for MetaContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "current_model: {}", self.model.id())?;
        writeln!(f, "tool: qq v{}", self.tool_version)?;
        writeln!(f, "operating_system: {}", self.operating_system)?;
        if let Some(shell) = &self.shell {
            writeln!(f, "shell: {}", shell)?;
        }

        Ok(())
    }
}

pub fn build_system_prompt(meta_ctx: MetaContext) -> Prompt {
    Prompt {
        blocks: vec![
            PromptBlock {
                tag: "rules".to_string(),
                content: prompts::BASE_PROMPT.to_string(),
            },
            PromptBlock {
                tag: "meta".to_string(),
                content: format!("{meta_ctx}"),
            },
        ],
    }
}

pub fn build_user_prompt(question: Option<String>, context: Option<String>) -> Prompt {
    Prompt {
        blocks: vec![
            PromptBlock {
                tag: "stdin".to_string(),
                content: context.unwrap_or_default(),
            },
            PromptBlock {
                tag: "question".to_string(),
                content: question
                    .unwrap_or_else(|| prompts::DEFAULT_WHEN_MISSING_PROMPT.to_string()),
            },
        ],
    }
}
