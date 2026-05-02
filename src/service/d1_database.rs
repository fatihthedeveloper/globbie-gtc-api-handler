use std::env;
use reqwest::{Client, Response};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tracing::{info};
use crate::models::d1_database::D1DatabaseApiResponse;

#[async_trait::async_trait]
pub trait D1Database {
    async fn write(&self, query: &str, params: &Vec<String>) -> Result<(), String>;
    async fn read(&self, query: &str, params: &Vec<String>) -> Result<D1DatabaseApiResponse<Value>, String>;
}

pub struct SimpleD1Database {
    pub client: Client,
}

#[derive(Debug, Serialize, Deserialize)]
struct D1QueryPayload {
    pub sql: String,
    pub params: Vec<String>,
}

const D1_ACCOUNT_ID: &str = "D1_ACCOUNT_ID";
const D1_DATABASE_ID: &str = "D1_DATABASE_ID";
const D1_API_KEY: &str = "D1_API_KEY";

#[async_trait::async_trait]
impl D1Database for SimpleD1Database {
    async fn write(&self, query: &str, params: &Vec<String>) -> Result<(), String> {
        let payload = D1QueryPayload{
            sql: query.to_string(),
            params: params.to_vec(),
        };

        let url = format!("https://api.cloudflare.com/client/v4/accounts/{}/d1/database/{}/query", self.get_account_id().await?, self.get_database_id().await?);

        info!("D1 write url: {:?}", url);
        let response = self.http_call(&payload, url).await?;

        let response_text = response
            .text()
            .await
            .map_err(|e| e.to_string())?;

        info!("D1 write response: {:?}", response_text);

        let parsed_response = serde_json::from_str::<D1DatabaseApiResponse<Value>>(&response_text)
            .map_err(|e| e.to_string())?;

        if parsed_response.success {
            return Ok(());
        }

        Err(parsed_response.errors.join(", "))
    }

    async fn read(&self, query: &str, params: &Vec<String>) -> Result<D1DatabaseApiResponse<Value>, String> {
        let payload = D1QueryPayload{
            sql: query.to_string(),
            params: params.to_vec(),
        };

        let url = format!(
            "https://api.cloudflare.com/client/v4/accounts/{}/d1/database/{}/query",
            self.get_account_id().await?,
            self.get_database_id().await?
        );

        let response = self.http_call(&payload, url).await?;

        let response_text = response
            .text()
            .await
            .map_err(|e| e.to_string())?;

        info!("D1 read response: {}", response_text);

        let parsed_response = serde_json::from_str::<D1DatabaseApiResponse<Value>>(&response_text)
            .map_err(|e| e.to_string())?;

        if parsed_response.success {
            return Ok(parsed_response);
        }

        Err(parsed_response.errors.join(", "))
    }
}

impl SimpleD1Database {
    async fn get_account_id(&self) -> Result<String, String> {
        let account_id = env::var(D1_ACCOUNT_ID).unwrap_or_else(|_| "NotFound".to_string());
        Ok(account_id)
    }

    async fn get_database_id(&self) -> Result<String, String> {
        let db_id = env::var(D1_DATABASE_ID).unwrap_or_else(|_| "NotFound".to_string());
        Ok(db_id)
    }

    async fn get_api_key(&self) -> Result<String, String> {
        let api_key = env::var(D1_API_KEY).unwrap_or_else(|_| "NotFound".to_string());
        Ok(api_key)
    }

    async fn http_call(&self, payload: &D1QueryPayload, url: String) -> Result<Response, String> {
        self.client
            .post(url)
            .header("Authorization", format!("Bearer {}", self.get_api_key().await?))
            .json(&payload)
            .send()
            .await
            .map_err(|e| e.to_string())
    }
}