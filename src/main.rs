mod gemini;
mod prompts;

use clap::Parser;

#[derive(Parser)]
struct Cli {
    #[arg(required = true)]
    user_prompt: Vec<String>,
    // #[arg(default = "gemini-3.5-flash-lite")]
    // model_id: String
}

fn run() -> Result<(), String> {
    let cli = Cli::parse();
    let gemini_client = gemini::GeminiClient::from_env()?;
    let response = gemini_client.send_message(gemini::PromptInput {
        model_id: "gemini-3.5-flash-lite".to_string(),
        system_prompt: prompts::BASE_PROMPT.to_string(),
        user_prompt: cli.user_prompt.join(" "),
    })?;
    println!("{}", response);
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
