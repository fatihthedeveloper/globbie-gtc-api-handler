use std::env;
use reqwest::Client;
use tracing::{debug, info};
use crate::models::oauth2::{Oauth2TokenRequest, Oauth2TokenResponse, Oauth2UserInfoRequest, Oauth2UserInfoResponse};


#[async_trait::async_trait]
pub trait Oauth2Service {
    async fn get_user_info(&self, request: &Oauth2UserInfoRequest) -> Result<Oauth2UserInfoResponse, String>;
    async fn get_access_token(&self, request: &Oauth2TokenRequest) -> Result<Oauth2TokenResponse, String>;
}

pub struct GitHubOauth2service {
    pub client: Client,
}


const GITHUB_CLIENT_ID: &str = "GITHUB_CLIENT_ID";
const GITHUB_CLIENT_SECRET: &str = "GITHUB_CLIENT_SECRET";

#[async_trait::async_trait]
impl Oauth2Service for GitHubOauth2service {
    async fn get_user_info(&self, request: &Oauth2UserInfoRequest) -> Result<Oauth2UserInfoResponse, String> {
        let response = self.client
            .get("https://api.github.com/user")
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2026-03-10")
            .header("Authorization", format!("Bearer {}", request.access_token))
            .header("User-Agent", "GTC-API-Handler")
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let body = response
            .text()
            .await
            .map_err(|e| e.to_string())?;

        debug!("Response: {:?}", body);

        let v: serde_json::Value = serde_json::from_str(&body)
            .map_err(|e| e.to_string())?;

        let username = v["login"]
            .as_str()
            .ok_or_else(|| "Error".to_string())?;

        Ok(Oauth2UserInfoResponse {
            user_id: username.to_string(),
        })
    }

    async fn get_access_token(&self, request: &Oauth2TokenRequest) -> Result<Oauth2TokenResponse, String> {
        let client_id = env::var(GITHUB_CLIENT_ID).unwrap_or_else(|_| "NotFound".to_string());
        let client_secret = env::var(GITHUB_CLIENT_SECRET).unwrap_or_else(|_| "NotFound".to_string());

        let response = self.client
            .post("https://github.com/login/oauth/access_token")
            .header("Content-Type", "application/x-www-form-urlencoded")
            .header("Accept", "application/json")
            .form(&[
                ("client_id", client_id.as_str()),
                ("client_secret", client_secret.as_str()),
                ("code", request.code.as_str()),
            ])
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let v: serde_json::Value = response
            .json()
            .await
            .map_err(|e| e.to_string())?;

        let token = v["access_token"]
            .as_str()
            .ok_or("access_token not found in response")?;

        info!("Access token: {}", token);

        Ok(Oauth2TokenResponse {
            access_token: token.to_string(),
        })
    }
}