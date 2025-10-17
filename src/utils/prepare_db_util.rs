use sea_orm::{ConnectionTrait, Schema};

use crate::db::{InboundEntity, OutboundEntity, PeerEntity, db};

pub async fn prepare_db() -> Result<(), String> {
    let db = db().await;

    let db_backend = db.get_database_backend();

    let schema = Schema::new(db_backend);

    let create_peer_table_query = schema
        .create_table_from_entity(PeerEntity)
        .if_not_exists()
        .take();

    let create_outbound_table_query = schema
        .create_table_from_entity(OutboundEntity)
        .if_not_exists()
        .take();

    let create_inbound_table_query = schema
        .create_table_from_entity(InboundEntity)
        .if_not_exists()
        .take();

    let statements = &[
        create_peer_table_query,
        create_outbound_table_query,
        create_inbound_table_query,
    ];

    for statement in statements {
        db.execute(db_backend.build(statement)).await.unwrap();
    }

    Ok(())
}
