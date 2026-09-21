use std::{collections::BTreeMap, time::Duration};

use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::model::state::State;

const SYSTEM_ONE_URL: &str = "https://api.typesafe.ai/v1/systemone";

pub struct JevClient {
    key: String,
    http: Client,
}

impl JevClient {
    pub fn new(key: String) -> Self {
        Self {
            key,
            http: Client::new(),
        }
    }

    pub async fn choice(&self, request: &ChoiceRequest) -> Result<ChoiceResponse> {
        self.http
            .post(SYSTEM_ONE_URL)
            .bearer_auth(&self.key)
            .timeout(Duration::from_secs(60))
            .json(request)
            .send()
            .await
            .context("Failed to send Jev choice request")?
            .error_for_status()
            .context("Jev choice request returned an HTTP error")?
            .json::<ChoiceResponse>()
            .await
            .context("Failed to decode Jev choice response")
    }
}

#[derive(Debug, Serialize)]
pub struct ChoiceRequest {
    pub state: State,
    pub model: String,
    pub questions: BTreeMap<String, ChoiceQuestion>,
}

impl ChoiceRequest {
    pub fn new(state: State, questions: BTreeMap<String, ChoiceQuestion>) -> Self {
        Self {
            state,
            model: "jev-latest".into(),
            questions,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ChoiceQuestion {
    #[serde(rename = "type")]
    question_type: String,

    pub instructions: String,
    pub criteria: BTreeMap<String, String>,
}

impl ChoiceQuestion {
    pub fn new(instructions: String, criteria: BTreeMap<String, String>) -> Self {
        Self {
            question_type: String::from("choice"),
            instructions,
            criteria,
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ChoiceResponse {
    pub model: String,
    pub answers: BTreeMap<String, ChoiceAnswer>,
    pub usage: TokenUsage,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ChoiceAnswer {
    #[serde(rename = "type")]
    pub answer_type: String,

    pub choice: String,
    pub confidence: f64,
    pub probabilities: BTreeMap<String, f64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TokenUsage {
    pub input_tokens: u64,
    pub output_tokens: u64,
}
