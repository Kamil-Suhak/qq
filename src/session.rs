use crate::prompt_builder::Prompt;
use crate::provider::Response;

use std::time::{self, UNIX_EPOCH};

pub struct Session {
    pub turns: Vec<Turn>,
    creation_time: time::Duration,
}

impl Session {
    pub fn new() -> Session {
        Session {
            turns: vec![],
            creation_time: time::SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default(),
        }
    }

    pub fn add_turn(&mut self, turn: Turn) {
        self.turns.push(turn);
    }

    pub fn get_last_turn_timestamp(&self) -> Result<time::Duration, String> {
        if let Some(t) = self.turns.last() {
            Ok(t.creation_time)
        } else {
            Err("Session has no turns".to_string())
        }
    }
}

pub struct Turn {
    pub prompt: Prompt,
    pub response: Response,
    creation_time: time::Duration,
}
