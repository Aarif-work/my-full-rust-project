use serde::{Deserialize, Serialize};

// JWT Claims (payload)
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String, 
    pub role: String,
    pub exp: usize,  
}

// For signup/signin requests
#[derive(Debug, Deserialize)]
pub struct AuthRequest {
    pub username: String,
    pub password: String,
}

// // Example protected POST payload
// #[derive(Debug, Deserialize)]
// pub struct CreateItem {
//     pub name: String,
//     pub qty: u32,
// }
