use sea_orm::{EntityTrait, ModelTrait};

use crate::{
    db::{InboundEntity, OutboundEntity, db},
    types::Link,
};

pub async fn get_outbound(inbound_id: String) -> Result<Option<Link>, String> {
    let db = db().await;

    let inbound = InboundEntity::find_by_id(inbound_id.clone())
        .one(&db)
        .await
        .map_err(|e| format!("DB error finding inbound: {}", e))?
        .ok_or_else(|| format!("Inbound not found: {}", inbound_id))?;

    let outbound = inbound
        .find_related(OutboundEntity)
        .one(&db)
        .await
        .map_err(|e| format!("DB error loading related outbound: {}", e))?;

    match outbound {
        Some(outbound) => {
            let outbound_link = Link {
                peer: outbound.peer,
                route: outbound.remote_id,
            };

            Ok(Some(outbound_link))
        }

        None => Ok(None),
    }
}
