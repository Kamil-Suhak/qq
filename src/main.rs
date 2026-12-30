mod gemini;
mod models;
mod prompt_builder;
mod prompts;
mod provider;
// mod session;

use clap::Parser;
use models::Model;
use std::io::{IsTerminal, Read, Write};

use crate::provider::{ApiClient, Client, SendMessageInput};

fn gather_stdin_if_present() -> Result<Option<String>, String> {
    let mut stdin = std::io::stdin();
    if stdin.is_terminal() {
        Ok(None)
    } else {
        let mut buf = String::new();
        stdin
            .read_to_string(&mut buf)
            .map_err(|e| format!("Failed to read from stdin: {e}."))?;
        if !buf.trim().is_empty() {
            Ok(Some(buf))
        } else {
            Ok(None)
        }
    }
}

#[derive(Parser)]
struct Cli {
    user_prompt: Vec<String>,

    #[arg(short = 'm', long = "model", value_enum, default_value_t = Model::FlashLite3_5)]
    model: Model,

    // accept both literal strings and numbers, where 1 is least effort
    #[arg(short = 'e', long = "effort", default_value = "medium")]
    effort: String,

    #[arg(short = 'r', long = "reply")]
    reply: bool,
}

fn run() -> Result<(), String> {
    let cli = Cli::parse();
    let client = Client::for_model(cli.model)?;

    let user_input = cli.user_prompt.join(" ");
    let question = (!user_input.trim().is_empty()).then_some(user_input);
    let context = gather_stdin_if_present()?;

    if question.is_none() && context.is_none() {
        return Err("No question or context supplied.".to_string());
    }

    let _response = client.send_message(
        SendMessageInput {
            model: cli.model,
            system_prompt: prompt_builder::build_system_prompt(prompt_builder::MetaContext::new(
                cli.model,
            )),
            user_prompt: prompt_builder::build_user_prompt(question, context),
        },
        |chunk| {
            print!("{chunk}");
            let _ = std::io::stdout().flush();
        },
    )?;
    println!();
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
