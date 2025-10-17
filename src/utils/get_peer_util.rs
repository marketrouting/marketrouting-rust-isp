use sea_orm::EntityTrait;

use crate::{
    db::{PeerEntity, db},
    types::Peer,
};

pub async fn get_peer(peer_id: String) -> Result<Peer, String> {
    let db = db().await;

    let peer = PeerEntity::find_by_id(peer_id.clone())
        .one(&db)
        .await
        .map_err(|e| format!("DB error finding peer: {}", e))?
        .ok_or_else(|| format!("Peer not found: {}", peer_id))?;

    return Ok(Peer {
        id: peer_id,
        address: peer.address,
    });
}
