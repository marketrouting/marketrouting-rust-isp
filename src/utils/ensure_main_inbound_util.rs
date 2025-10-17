use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

use crate::{
    db::{InboundColumn, InboundEntity, db},
    utils::add_inbound,
};

pub async fn ensure_main_inbound() -> Result<(), String> {
    let db = db().await;

    let inbound = InboundEntity::find()
        .filter(InboundColumn::Outbound.is_null())
        .one(&db)
        .await
        .map_err(|e| format!("DB error finding inbound: {}", e))?;

    if inbound.is_none() {
        add_inbound(1, 0, None, false).await?;
    }

    Ok(())
}
