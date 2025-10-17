use crate::types::{Packet, Route};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type")]
pub enum Message {
    #[serde(rename = "peer")]
    Peer,

    #[serde(rename = "route")]
    Route { route: Route },

    #[serde(rename = "packet")]
    Packet { packet: Packet, inbound: String },
}
