use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Route {
    pub id: String,
    pub target: String,
    pub time: u32,
    pub price: u32,
}
