use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct D1DatabaseApiResponse<T> {
    pub result: Vec<D1DatabaseResult<T>>,
    pub errors: Vec<String>,
    pub messages: Vec<String>,
    pub success: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct D1DatabaseResult<T> {
    pub results: Vec<T>,
    pub success: bool,
}
