use crate::{
    types::Message,
    utils::{get_peer, send_message_to_address},
};

pub async fn send_message(message: Message, peer_id: String) -> Result<(), String> {
    let peer = get_peer(peer_id).await.map_err(|e| {
        let error = format!("Failed to get peer: {}", e);
        println!("{}", error);
        error
    })?;

    send_message_to_address(message, peer.address).await
}
