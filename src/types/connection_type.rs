use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type")]
pub enum Connection {
    #[serde(rename = "lan")]
    LAN {
        interface_name: String,
        local_mac_str: String,
        remote_mac_str: String,
    },
}

impl ToString for Connection {
    fn to_string(&self) -> String {
        match self {
            Connection::LAN {
                interface_name,
                remote_mac_str,
                local_mac_str,
            } => format!(
                "lan://{}-{}@{}",
                remote_mac_str, local_mac_str, interface_name
            ),
        }
    }
}
