use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct Peer {
    pub id: String,
    pub address: String,
}
