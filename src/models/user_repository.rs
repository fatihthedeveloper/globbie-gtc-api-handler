pub struct UserRepoGetResponse {
    pub username: String,
    pub display_name: String,
    pub bio: String,
    pub avatar_url: String,
}

pub struct UserRepoPutRequest {
    pub username: String,
    pub display_name: String,
    pub bio: String,
    pub avatar_url: String,
}