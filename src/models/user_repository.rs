use serde::{Deserialize, Serialize};
use crate::utilities::json::bool_from_int;

#[derive(Serialize, Deserialize)]
pub struct UserRepoGetResponse {
    #[serde(rename = "username")]
    pub username: String,

    #[serde(rename = "displayName")]
    pub display_name: String,

    #[serde(rename = "bio")]
    pub bio: String,

    #[serde(rename = "avatar")]
    pub avatar_url: String,

    #[serde(rename = "region")]
    pub region: String,

    #[serde(rename = "createdAt")]
    pub created_at: i64,

    #[serde(rename = "lastUpdatedAt")]
    pub last_updated_at: i64,

    #[serde(deserialize_with = "bool_from_int")]
    pub banned: bool,

    #[serde(deserialize_with = "bool_from_int")]
    pub verified: bool,
}

#[derive(Serialize, Deserialize)]
pub struct UserRepoPutRequest {
    #[serde(rename = "username")]
    pub username: String,

    #[serde(rename = "displayName")]
    pub display_name: String,

    #[serde(rename = "bio")]
    pub bio: String,

    #[serde(rename = "avatar")]
    pub avatar_url: String,

    #[serde(rename = "region")]
    pub region: String,

    #[serde(rename = "createdAt")]
    pub created_at: i64,

    #[serde(rename = "lastUpdatedAt")]
    pub last_updated_at: i64,

    #[serde(deserialize_with = "bool_from_int")]
    pub banned: bool,

    #[serde(deserialize_with = "bool_from_int")]
    pub verified: bool,
}