use aws_lambda_events::lambda_function_urls::{LambdaFunctionUrlRequest, LambdaFunctionUrlResponse};
use lambda_runtime::LambdaEvent;
use tracing::{error, info};
use crate::models::dto_auth::AuthResponse;
use crate::service::authentication::AuthenticationService;
use crate::utilities;
use crate::utilities::response::build_ok_response;

#[async_trait::async_trait]
pub trait Endpoint {
    async fn handle(&self, event: LambdaEvent<LambdaFunctionUrlRequest>) -> Result<LambdaFunctionUrlResponse, String>;
}

pub struct AuthorizeEndpoint {
    pub authentication_service: Box<dyn AuthenticationService + Send + Sync>,
}

#[async_trait::async_trait]
impl Endpoint for AuthorizeEndpoint {
    async fn handle(&self, event: LambdaEvent<LambdaFunctionUrlRequest>) -> Result<LambdaFunctionUrlResponse, String> {
        info!("Handling authorize request");
        let code = match event.payload.query_string_parameters.get("code") {
            Some(c) => c,
            None => {
                error!("Missing 'code' query parameter");
                return Ok(utilities::response::build_error_response("Missing code parameter".to_string()));
            }
        };

        let provider = match event.payload.query_string_parameters.get("provider") {
            Some(c) => c,
            None => {
                error!("Missing 'provider' query parameter");
                return Ok(utilities::response::build_error_response("Missing provider parameter".to_string()));
            }
        };

        let response = self.authentication_service
            .authenticate(code, provider)
            .await;
        if let Err(e) = response {
            error!("Authentication Failed: {}", e);
            return Ok(utilities::response::build_error_response("Authentication Failed".to_string()));
        }

        info!("Authentication successful");
        Ok(build_ok_response(200, &AuthResponse {
            access_token: response?.to_string(),
        }))
    }
}