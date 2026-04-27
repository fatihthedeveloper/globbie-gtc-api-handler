use crate::models::user_repository::{UserRepoGetResponse, UserRepoPutRequest};

#[async_trait::async_trait]
pub trait UserRepository {
    async fn get_user(&self, username: &str) -> Result<UserRepoGetResponse, String>;
    async fn put_user(&self, data: &UserRepoPutRequest) -> Result<(), String>;
    async fn delete_user(&self, username: &str) -> Result<(), String>;
}

pub struct MockUserRepository {}

#[async_trait::async_trait]
impl UserRepository for MockUserRepository {
    async fn get_user(&self, username: &str) -> Result<UserRepoGetResponse, String> {
        Ok(UserRepoGetResponse {
            username: username.to_string(),
            display_name: username.to_string(),
            bio: "Hello!".to_string(),
            avatar_url: format!("{}{}", "https://api.dicebear.com/9.x/thumbs/svg?seed=", username.to_string()),
        })
    }

    async fn put_user(&self, data: &UserRepoPutRequest) -> Result<(), String> {
        Ok(())
    }

    async fn delete_user(&self, username: &str) -> Result<(), String> {
        Ok(())
    }
}