use crate::models::user_repository::{UserRepoGetResponse, UserRepoPutRequest};
use crate::service::d1_database::D1Database;

#[async_trait::async_trait]
pub trait UserRepository {
    async fn get_user(&self, username: &str) -> Result<UserRepoGetResponse, String>;
    async fn put_user(&self, data: &UserRepoPutRequest) -> Result<(), String>;
    async fn delete_user(&self, username: &str) -> Result<(), String>;
}

pub struct CloudflareD1UserRepository {
    pub d1_database: Box<dyn D1Database + Send + Sync>,
}

#[async_trait::async_trait]
impl UserRepository for CloudflareD1UserRepository {
    async fn get_user(&self, username: &str) -> Result<UserRepoGetResponse, String> {
        let response = self.d1_database.read(
            "SELECT * FROM User WHERE username = ?",
            &vec![username.to_string()]
        ).await?;

        let user_value = response
            .result
            .into_iter()
            .flat_map(|result| result.results)
            .next()
            .ok_or_else(|| "User not found".to_string())?;

        let item = serde_json::from_value::<UserRepoGetResponse>(user_value)
            .map_err(|e| e.to_string());

        Ok(item?)
    }

    async fn put_user(&self, data: &UserRepoPutRequest) -> Result<(), String> {
        self.d1_database.write(
            "INSERT INTO User \
            (username, displayName, bio, avatar, \
            region, createdAt, lastUpdatedAt, banned, verified) \
            VALUES (?, ?, ?, ?, \"ID\", ?, ?, FALSE, FALSE) ",
            &vec![
                data.username.to_string(),
                data.display_name.to_string(),
                data.bio.to_string(),
                data.avatar_url.to_string(),
                data.created_at.to_string(),
                data.last_updated_at.to_string(),
            ]).await?;

        Ok(())
    }

    async fn delete_user(&self, username: &str) -> Result<(), String> {
        self.d1_database.write(
            "DELETE FROM User WHERE username = ?",
            &vec![username.to_string()]).await?;

        Ok(())
    }
}