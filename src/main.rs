pub mod utilities;
pub mod models;
pub mod service;
pub mod controllers;

use std::collections::HashMap;
use aws_lambda_events::lambda_function_urls::{LambdaFunctionUrlRequest, LambdaFunctionUrlResponse};
use lambda_runtime::{run, service_fn, Error, LambdaEvent};
use reqwest::Client;
use crate::controllers::auth::{AuthorizeEndpoint, Endpoint};
use crate::service::authentication::SimpleAuthenticationService;
use crate::service::oauth2::{GitHubOauth2service, MultiProviderOauth2service, Oauth2Service, TwitchOauth2service};
use crate::service::token::{JwtTokenService};
use crate::service::user_repository::{CloudflareD1UserRepository};

async fn handler(event: LambdaEvent<LambdaFunctionUrlRequest>) -> Result<LambdaFunctionUrlResponse, String> {
    let action = event.payload.headers
        .get("x-api-action")
        .and_then(|v| v.to_str().ok()); // Convert HeaderValue to &str safely

    let client = Client::new();

    // 2. Use a match directly to handle the logic
    match action {
        Some("authorize") => AuthorizeEndpoint {
            authentication_service: Box::new(SimpleAuthenticationService{
                oauth2_service: Box::new(MultiProviderOauth2service{
                    providers: HashMap::from([
                        ("github".to_string(), Box::new(GitHubOauth2service{
                            client: client.clone()
                        }) as Box<dyn Oauth2Service + Send + Sync>),
                        ("twitch".to_string(), Box::new(TwitchOauth2service{
                            client: client.clone()
                        }) as Box<dyn Oauth2Service + Send + Sync>),
                    ]),
                }),
                token_service: Box::new(JwtTokenService{}),
                user_repository: Box::new(CloudflareD1UserRepository{
                    d1_database: Box::new(service::d1_database::SimpleD1Database{
                        client: client.clone()
                    })
                })
            }),
        }.handle(event).await,
        _ => {
            // Header was missing or invalid UTF-8
            Err("Missing or invalid x-api-action header".to_string())
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_target(false)
        .json()
        .init();

    run(service_fn(handler)).await?;
    Ok(())
}


