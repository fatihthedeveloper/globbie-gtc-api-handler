use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::{error, info};
use crate::models::oauth2::{Oauth2TokenRequest, Oauth2UserInfoRequest};
use crate::models::user_repository::{UserRepoGetResponse, UserRepoPutRequest};
use crate::service::oauth2::Oauth2Service;
use crate::service::token::TokenService;
use crate::service::user_repository::UserRepository;

#[async_trait::async_trait]
pub trait AuthenticationService {
    async fn authenticate(&self, code: &str, provider: &str) -> Result<String, String>;
    async fn get_user_by_token(&self, token: &str) -> Result<UserRepoGetResponse, String>;
}

pub struct SimpleAuthenticationService {
    pub oauth2_service: Box<dyn Oauth2Service + Send + Sync>,
    pub user_repository: Box<dyn UserRepository + Send + Sync>,
    pub token_service: Box<dyn TokenService + Send + Sync>,
}

#[async_trait::async_trait]
impl AuthenticationService for SimpleAuthenticationService {
    async fn authenticate(&self, code: &str, provider: &str) -> Result<String, String> {
        info!("Starting authentication process");
        let response = self.oauth2_service
            .get_access_token(&Oauth2TokenRequest {
                code: code.to_string(),
                provider: provider.to_string(),
            }).await;

        if let Err(e) = response {
            error!("Failed to get access token: {}", e);
            return Err(e);
        }

        info!("Access token received successfully");
        let user_data_response = self.oauth2_service
            .get_user_info(&Oauth2UserInfoRequest {
                access_token: response?.access_token,
                provider: provider.to_string(),
            }).await;

        if let Err(e) = user_data_response {
            error!("Failed to get user info: {}", e);
            return Err(e);
        }

        let username = user_data_response?.user_id;
        info!("User info received for user: {}", username);

        let final_username = format!("{}@{}", username, provider);

        let get_response = self.user_repository.get_user(&final_username).await;
        if let Err(e) = get_response {
            info!("User {} not found, creating new record. Error: {}", username, e);
            let current_millis = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_millis() as i64;
            let avatar_url = format!("https://api.dicebear.com/9.x/thumbs/svg?seed={}", username);

            let put_response = self.user_repository.put_user(&UserRepoPutRequest {
                username: final_username.to_string(),
                display_name: username.to_string(),
                bio: "Hi!".to_string(),
                avatar_url,
                region: "ID".to_string(),
                created_at: current_millis,
                last_updated_at: current_millis,
                banned: false,
                verified: false,
            }).await;

            if let Err(e) = put_response {
                error!("Failed to create user record: {}", e);
                return Err(e);
            }
            info!("User record created successfully");
        }

        let mut claims = HashMap::new();
        claims.insert("sub".to_string(), username.to_string());
        claims.insert("pvd".to_string(), provider.to_string());
        let token_response = self.token_service.generate_token(&claims);

        if let Err(e) = token_response {
            error!("Failed to generate internal token: {}", e);
            return Err(e);
        }

        info!("Internal token generated successfully");
        Ok(token_response?.to_string())
    }

    async fn get_user_by_token(&self, token: &str) -> Result<UserRepoGetResponse, String> {
        info!("Starting authorization process");

        let result = self.token_service.verify_token(token);
        if let Err(e) = result {
            error!("Failed to verify token: {}", e);
            return Err(e);
        }

        let claims = result?;

        let sub = claims.get("sub")
            .ok_or_else(|| "Missing sub claim".to_string())?;

        let pvd = claims.get("pvd")
            .ok_or_else(|| "Missing sub claim".to_string())?;

        let final_username = format!("{}@{}", sub, pvd);

        let user_data = self.user_repository
            .get_user(final_username.as_str())
            .await
            .map_err(|e| e.to_string())?;

        info!("Token verified successfully");

        Ok(user_data)
    }
}