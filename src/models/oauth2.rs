pub struct Oauth2TokenRequest {
    pub code: String,
    pub provider: String,
}

pub struct Oauth2TokenResponse {
    pub access_token: String,
}

pub struct Oauth2UserInfoRequest {
    pub access_token: String,
    pub provider: String,
}

pub struct Oauth2UserInfoResponse {
    pub user_id: String,
}
