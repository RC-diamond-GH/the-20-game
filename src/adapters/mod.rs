use anyhow::Result;
use async_trait::async_trait;

use crate::config::AskerProviderConfig;
use crate::types::QaTurn;

mod gemini;
mod openai;

pub use gemini::GeminiAskerAdapter;
pub use openai::OpenAiAskerAdapter;

#[async_trait]
pub trait AskerAdapter {
    async fn ask_next_question(&self, history: &[QaTurn], rounds_left: u8, model: &str) -> Result<String>;
}

pub fn build_asker(cfg: &AskerProviderConfig) -> Result<Box<dyn AskerAdapter + Send + Sync>> {
    match cfg {
        AskerProviderConfig::Openai(c) => Ok(Box::new(OpenAiAskerAdapter::new(c.clone())?)),
        AskerProviderConfig::Gemini(c) => Ok(Box::new(GeminiAskerAdapter::new(c.clone())?)),
    }
}
