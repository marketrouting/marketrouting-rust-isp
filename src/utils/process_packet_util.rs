use crate::{
    types::Packet,
    utils::{get_outbound, send_packet},
};

pub async fn process_packet(packet: Packet, inbound_id: String) -> Result<(), String> {
    println!("Processing packet from {}", inbound_id);

    let outbound = get_outbound(inbound_id).await.map_err(|e| {
        let error = format!("Failed to get outbound: {}", e);
        println!("{}", error);
        error
    })?;

    match outbound {
        Some(outbound) => send_packet(packet, outbound).await.map_err(|e| {
            let error = format!("Failed to send packet: {}", e);
            println!("{}", error);
            error
        }),

        None => {
            println!("Got packet: {:?}", packet.payload);
            return Ok(());
        }
    }
}
