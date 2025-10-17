use sea_orm::{ActiveModelTrait, ActiveValue::Set, EntityTrait};
use uuid::Uuid;

use crate::{
    db::{InboundEntity, OutboundEntity, PeerActiveModel, db},
    types::{Message, Route},
    utils::{get_host_id, send_message_to_address},
};

pub async fn add_peer(address: String, notify: bool) -> Result<(), String> {
    let db = db().await;

    let id = Uuid::new_v4().to_string();

    let peer_active_model = PeerActiveModel {
        id: Set(id),
        address: Set(address.clone()),
    };

    peer_active_model.insert(&db).await.map_err(|e| {
        let error = format!("set_peer: Error inserting peer: {}", e);
        println!("{}", error);
        error
    })?;

    if notify {
        send_message_to_address(Message::Peer, address.clone()).await?;
    }

    let inbounds = InboundEntity::find().all(&db).await.map_err(|e| {
        let error = format!("Failed to get inbounds: {}", e);
        println!("{}", error);
        error
    })?;

    for inbound in inbounds {
        let target = match inbound.outbound {
            Some(outbound_id) => {
                let outbound = OutboundEntity::find_by_id(outbound_id)
                    .one(&db)
                    .await
                    .map_err(|e| {
                        let error = format!("Failed to get inbounds: {}", e);
                        println!("{}", error);
                        error
                    })?
                    .ok_or(String::from("Outbound not found".to_string()))?;

                outbound.target
            }

            None => get_host_id()?,
        };

        let route = Route {
            id: inbound.id,
            target,
            time: inbound.time,
            price: inbound.price,
        };

        send_message_to_address(Message::Route { route }, address.clone()).await?;
    }

    Ok(())
}
