use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

use crate::{
    db::{PeerColumn, PeerEntity, db},
    types::Message,
    utils::{add_outbound, add_peer, process_packet},
};

pub async fn process_message(
    message: Message,
    source: String,
    is_broadcast: bool,
) -> Result<(), String> {
    let is_allowed_broadcast_type = match message {
        _ => false,
    };

    let is_forbidden_broadcast = if is_broadcast && !is_allowed_broadcast_type {
        println!("FORBIDDEN BROADCAST");
        true
    } else {
        false
    };

    let is_forbidden = is_forbidden_broadcast;

    if is_forbidden {
        return Ok(());
    }

    match message {
        Message::Peer => add_peer(source, is_broadcast).await,

        Message::Route { route } => {
            let db = db().await;

            let peer = PeerEntity::find()
                .filter(PeerColumn::Address.eq(source.to_string()))
                .one(&db)
                .await
                .map_err(|e| {
                    let error = format!("Failed to get peer: {}", e);
                    println!("{}", error);
                    error
                })?;

            if let Some(peer) = peer {
                add_outbound(route, peer.id).await?;
            }

            Ok(())
        }

        Message::Packet { packet, inbound } => process_packet(packet, inbound).await,
    }
}
