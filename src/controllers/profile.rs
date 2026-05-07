use aws_lambda_events::lambda_function_urls::{LambdaFunctionUrlRequest, LambdaFunctionUrlResponse};
use lambda_runtime::LambdaEvent;
use tracing::{error, info};
use crate::controllers::auth::Endpoint;
use crate::service::user_repository::UserRepository;
use crate::utilities;
use crate::utilities::response::build_ok_response;

pub struct ProfileGetEndpoint {
    pub user_repository: Box<dyn UserRepository + Send + Sync>,
}

#[async_trait::async_trait]
impl Endpoint for ProfileGetEndpoint {
    async fn handle(&self, event: LambdaEvent<LambdaFunctionUrlRequest>) -> Result<LambdaFunctionUrlResponse, String> {
        info!("Handling profileGet request");
        let username_header = match event.payload.headers.get("username") {
            Some(c) => c,
            None => {
                error!("Missing 'username' query parameter");
                return Ok(utilities::response::build_error_response("Missing username parameter".to_string()));
            }
        };

        let username = username_header
            .to_str()
            .map_err(|e| e.to_string())?;

        let user_data = self.user_repository
            .get_user(username)
            .await
            .map_err(|e| e.to_string())?;

        info!("User data retrieved successfully");

        Ok(build_ok_response(200, &user_data))
    }
}