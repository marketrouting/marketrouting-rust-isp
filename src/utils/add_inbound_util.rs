use sea_orm::{ActiveModelTrait, ActiveValue::Set, EntityTrait};
use uuid::Uuid;

use crate::{
    db::{InboundActiveModel, OutboundEntity, PeerEntity, db},
    types::{Message, Route},
    utils::{get_host_id, send_message_to_address},
};

pub async fn add_inbound(
    time: u32,
    price: u32,
    outbound_id: Option<String>,
    notify: bool,
) -> Result<(), String> {
    let db = db().await;

    let id = Uuid::new_v4().to_string();

    let inbound_active_model = InboundActiveModel {
        id: Set(id.clone()),
        time: Set(time),
        price: Set(price),
        outbound: Set(outbound_id.clone()),
    };

    inbound_active_model.insert(&db).await.map_err(|e| {
        let error = format!("set_peer: Error inserting peer: {}", e);
        println!("{}", error);
        error
    })?;

    if notify {
        let target = match outbound_id {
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
            id,
            time,
            price,
            target,
        };

        let peers = PeerEntity::find()
            .all(&db)
            .await
            .map_err(|e| format!("DB error finding peers: {}", e))?;

        for peer in peers {
            send_message_to_address(
                Message::Route {
                    route: route.clone(),
                },
                peer.address,
            )
            .await?;
        }
    }

    Ok(())
}
