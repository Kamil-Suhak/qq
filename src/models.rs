use crate::provider::Provider;

#[derive(Copy, Clone, clap::ValueEnum)]
pub enum Model {
    #[value(name = "flash-lite")]
    FlashLite3_5,
    #[value(name = "helium")]
    Helium,
    #[value(name = "neon")]
    Neon4,
    #[value(name = "carbon")]
    Carbon4, // xd?
}

impl Model {
    pub fn id(&self) -> &'static str {
        match self {
            Self::FlashLite3_5 => "gemini-3.5-flash-lite",
            Self::Helium => "gemini-helium",
            Self::Neon4 => "gemini-4-neon",
            Self::Carbon4 => "gemini-4-carbon",
        }
    }

    pub fn providers(&self) -> &'static [Provider] {
        match self {
            Self::FlashLite3_5 | Self::Helium | Self::Neon4 | Self::Carbon4 => {
                &[Provider::GeminiApi]
            }
        }
    }
}
