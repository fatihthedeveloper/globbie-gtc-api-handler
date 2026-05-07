pub mod utilities;
pub mod models;
pub mod service;
pub mod controllers;

use std::collections::HashMap;
use aws_lambda_events::lambda_function_urls::{LambdaFunctionUrlRequest, LambdaFunctionUrlResponse};
use lambda_runtime::{run, service_fn, Error, LambdaEvent};
use reqwest::Client;
use crate::controllers::auth::{AuthProtectedEndpoint, AuthorizeEndpoint, Endpoint};
use crate::controllers::profile::ProfileGetEndpoint;
use crate::service::authentication::{AuthenticationService, SimpleAuthenticationService};
use crate::service::d1_database::{D1Database, SimpleD1Database};
use crate::service::oauth2::{GitHubOauth2service, MultiProviderOauth2service, Oauth2Service, TwitchOauth2service};
use crate::service::token::JwtTokenService;
use crate::service::user_repository::{CloudflareD1UserRepository, UserRepository};

fn create_oauth2_service(client: &Client) -> Box<dyn Oauth2Service + Send + Sync> {
    Box::new(MultiProviderOauth2service {
        providers: HashMap::from([
            (
                "github".to_string(),
                Box::new(GitHubOauth2service {
                    client: client.clone(),
                }) as Box<dyn Oauth2Service + Send + Sync>,
            ),
            (
                "twitch".to_string(),
                Box::new(TwitchOauth2service {
                    client: client.clone(),
                }) as Box<dyn Oauth2Service + Send + Sync>,
            ),
        ]),
    })
}

fn create_d1_database(client: &Client) -> Box<dyn D1Database + Send + Sync> {
    Box::new(SimpleD1Database {
        client: client.clone(),
    })
}

fn create_user_repository(client: &Client) -> Box<dyn UserRepository + Send + Sync> {
    Box::new(CloudflareD1UserRepository {
        d1_database: create_d1_database(client),
    })
}

fn create_authentication_service(client: &Client) -> Box<dyn AuthenticationService + Send + Sync> {
    Box::new(SimpleAuthenticationService {
        oauth2_service: create_oauth2_service(client),
        token_service: Box::new(JwtTokenService {}),
        user_repository: create_user_repository(client),
    })
}

async fn handler(event: LambdaEvent<LambdaFunctionUrlRequest>) -> Result<LambdaFunctionUrlResponse, String> {
    let action = event.payload.headers
        .get("x-api-action")
        .and_then(|v| v.to_str().ok()); // Convert HeaderValue to &str safely

    let client = Client::new();

    let action_name = action
        .unwrap_or_else(|| "action name not found");

    if action_name == "authorize" {
        AuthorizeEndpoint {
            authentication_service: create_authentication_service(&client),
        }.handle(event).await
    } else if action_name == "profile_get" {
        AuthProtectedEndpoint {
            authentication_service: create_authentication_service(&client),
            auth_protected_endpoint: Box::new(ProfileGetEndpoint {
                user_repository: create_user_repository(&client),
            }),
        }.handle(event).await
    } else {
        Err("action name not found".to_string())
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


