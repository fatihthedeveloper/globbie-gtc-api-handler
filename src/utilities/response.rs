use std::collections::HashMap;
use aws_lambda_events::lambda_function_urls::LambdaFunctionUrlResponse;
use reqwest::header::HeaderValue;
use serde::Serialize;

pub fn build_ok_response<T: Serialize>(status_code: i64, content: &T) -> LambdaFunctionUrlResponse {
    let body_string = serde_json::to_string(content).unwrap_or_default();
    let mut response = LambdaFunctionUrlResponse::default();
    response.status_code = status_code;
    response.body = Some(body_string);
    response.headers.append("Content-Type", HeaderValue::from_static("application/json"));
    response
}

pub fn build_error_response(error: String) -> LambdaFunctionUrlResponse {
    let mut response = LambdaFunctionUrlResponse::default();
    response.status_code = 500;
    let mut payload = HashMap::new();
    payload.insert("reason".to_string(), error);
    response.body = Some(serde_json::to_string(&payload).unwrap());
    response.headers.append("Content-Type", HeaderValue::from_static("application/json"));
    response
}
