use crate::{
    types::{Link, Message, Packet},
    utils::send_message,
};

pub async fn send_packet(packet: Packet, link: Link) -> Result<(), String> {
    println!("Sending packet to {:?}", link);

    let peer_id = link.peer;
    let route_id = link.route;

    let message = Message::Packet {
        packet,
        inbound: route_id,
    };

    send_message(message, peer_id).await
}
