use sea_orm::{ActiveModelTrait, ActiveValue::Set, ColumnTrait, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::{
    db::{OutboundActiveModel, OutboundColumn, OutboundEntity, db},
    types::Route,
    utils::{add_inbound, get_host_id},
};

pub async fn add_outbound(route: Route, peer_id: String) -> Result<(), String> {
    if route.target == get_host_id()? {
        return Ok(());
    }

    let db = db().await;

    let outbound = OutboundEntity::find()
        .filter(OutboundColumn::Target.eq(route.target.clone()))
        .one(&db)
        .await
        .map_err(|e| format!("DB error finding outbound: {}", e))?;

    let outbound_id = Uuid::new_v4().to_string();

    if outbound.is_none() {
        let outbound_active_model = OutboundActiveModel {
            id: Set(outbound_id.clone()),
            remote_id: Set(route.id.clone()),
            target: Set(route.target),
            time: Set(route.time),
            price: Set(route.price),
            peer: Set(peer_id),
        };

        outbound_active_model.insert(&db).await.map_err(|e| {
            let error = format!("set_outbound: Error inserting outbound: {}", e);
            println!("{}", error);
            error
        })?;

        add_inbound(route.time + 1, route.price + 2, Some(outbound_id), true).await?;
    }

    Ok(())
}
