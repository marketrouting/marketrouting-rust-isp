use axum::{Json, Router, extract::Path, routing::any};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde::{Deserialize, Serialize};
use tower_http::cors::{Any, CorsLayer};

use crate::db::{OutboundColumn, OutboundEntity, db};
use crate::types::{Link, Message, Packet, Route};

use crate::utils::send_packet_util::send_packet;
use crate::utils::{add_outbound, add_peer, get_host_port, send_message_to_address};

pub async fn listen_api() -> Result<(), String> {
    let host_ip = "0.0.0.0";

    let host_port = get_host_port()?;

    let host = format!("{host_ip}:{host_port}");

    let router: Router = Router::new()
        .route("/add-peer", any(add_peer_handler))
        .route("/add-outbound", any(add_outbound_handler))
        .route("/send-message/{peer_id}", any(send_message_handler))
        .route("/send-packet/{target}", any(send_packet_handler));

    let app = router.layer(
        CorsLayer::new()
            .allow_origin(Any)
            .allow_headers(Any)
            .allow_methods(Any),
    );

    let tcp_listener = tokio::net::TcpListener::bind(host)
        .await
        .expect("Failed to create tcp listener");

    axum::serve(tcp_listener, app).await.unwrap();

    Ok(())
}

#[derive(Debug, Deserialize, Serialize)]
struct AddPeerInput {
    address: String,
}

async fn add_peer_handler(Json(input): Json<AddPeerInput>) -> Result<(), String> {
    add_peer(input.address, true).await?;
    Ok(())
}

#[derive(Debug, Deserialize, Serialize)]
struct AddOutboundInput {
    route: Route,
    peer_id: String,
}

async fn add_outbound_handler(Json(input): Json<AddOutboundInput>) -> Result<(), String> {
    let peer_id = input.peer_id;
    let route = input.route;

    add_outbound(route, peer_id).await?;
    Ok(())
}

#[derive(Debug, Deserialize, Serialize)]
struct AddInboundInput {
    id: String,
    time: u32,
    price: u32,
    outbound_id: String,
}

async fn send_message_handler(
    Path(address): Path<String>,
    Json(message): Json<Message>,
) -> Result<(), String> {
    send_message_to_address(message, address).await?;
    Ok(())
}

async fn send_packet_handler(
    Path(target): Path<String>,
    Json(packet): Json<Packet>,
) -> Result<(), String> {
    let db = db().await;

    let outbound = OutboundEntity::find()
        .filter(OutboundColumn::Target.eq(target))
        .one(&db)
        .await
        .map_err(|e| format!("DB error finding outbound: {}", e))?
        .ok_or(String::from("Outbound not found"))?;

    let link = Link {
        peer: outbound.peer,
        route: outbound.remote_id,
    };

    send_packet(packet, link).await?;

    Ok(())
}
