use std::collections::HashMap;
use std::env;
use reqwest::Client;
use tracing::{debug, info};
use crate::models::oauth2::{Oauth2TokenRequest, Oauth2TokenResponse, Oauth2UserInfoRequest, Oauth2UserInfoResponse};


#[async_trait::async_trait]
pub trait Oauth2Service {
    async fn get_user_info(&self, request: &Oauth2UserInfoRequest) -> Result<Oauth2UserInfoResponse, String>;
    async fn get_access_token(&self, request: &Oauth2TokenRequest) -> Result<Oauth2TokenResponse, String>;
}

pub struct TwitchOauth2service {
    pub client: Client,
}

const TWITCH_CLIENT_ID: &str = "TWITCH_CLIENT_ID";
const TWITCH_CLIENT_SECRET: &str = "TWITCH_CLIENT_SECRET";
const TWITCH_REDIRECT_URI: &str = "TWITCH_REDIRECT_URI";

#[async_trait::async_trait]
impl Oauth2Service for TwitchOauth2service {
    async fn get_user_info(&self, request: &Oauth2UserInfoRequest) -> Result<Oauth2UserInfoResponse, String> {
        let response = reqwest::Client::new()
            .get("https://id.twitch.tv/oauth2/validate")
            .header("Authorization", format!("OAuth {}", request.access_token))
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
        let client_id = env::var(TWITCH_CLIENT_ID).unwrap_or_else(|_| "NotFound".to_string());
        let client_secret = env::var(TWITCH_CLIENT_SECRET).unwrap_or_else(|_| "NotFound".to_string());
        let redirect_uri = env::var(TWITCH_REDIRECT_URI).unwrap_or_else(|_| "NotFound".to_string());

        let response = self.client
            .post("https://id.twitch.tv/oauth2/token")
            .header("Content-Type", "application/x-www-form-urlencoded")
            .header("Accept", "application/json")
            .form(&[
                ("client_id", client_id.as_str()),
                ("client_secret", client_secret.as_str()),
                ("code", request.code.as_str()),
                ("grant_type", "authorization_code"),
                ("redirect_uri", redirect_uri.as_str()),
            ])
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let v: serde_json::Value = response
            .json()
            .await
            .map_err(|e| e.to_string())?;

        debug!("Response: {:?}", v);

        let token = v["access_token"]
            .as_str()
            .ok_or("access_token not found in response")?;

        info!("Access token: {}", token);

        Ok(Oauth2TokenResponse {
            access_token: token.to_string(),
        })
    }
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

pub struct MultiProviderOauth2service {
    pub providers: HashMap<String, Box<dyn Oauth2Service + Send + Sync>>,
}

#[async_trait::async_trait]
impl Oauth2Service for MultiProviderOauth2service {
    async fn get_user_info(&self, request: &Oauth2UserInfoRequest) -> Result<Oauth2UserInfoResponse, String> {
        let oauth2_service = self.providers
            .get(&request.provider)
            .ok_or("Provider not found")?;

        oauth2_service.get_user_info(request).await
    }

    async fn get_access_token(&self, request: &Oauth2TokenRequest) -> Result<Oauth2TokenResponse, String> {
        let oauth2_service = self.providers
            .get(&request.provider)
            .ok_or("Provider not found")?;

        oauth2_service.get_access_token(request).await
    }
}