use pnet::datalink::{self, Channel, Config};
use pnet::packet::MutablePacket;
use pnet::packet::ethernet::{EtherType, MutableEthernetPacket};
use std::str::FromStr as _;

use crate::constants::ETHERNET_TYPE;

// Ethernet header length
const ETHERNET_HEADER_LEN: usize = 14;

pub fn send_ethernet_frame(
    interface_name: &str,
    local_address_str: &str,
    remote_address_str: &str,
    payload_bytes: &[u8],
) -> Result<(), String> {
    let local_address =
        pnet::util::MacAddr::from_str(local_address_str).expect("Invalid local MAC");

    let remote_address =
        pnet::util::MacAddr::from_str(remote_address_str).expect("Invalid remote MAC");

    let total_length = ETHERNET_HEADER_LEN + payload_bytes.len();

    let mut frame_buffer = vec![0u8; total_length];

    let mut frame =
        MutableEthernetPacket::new(&mut frame_buffer[..]).expect("Invalid frame buffer");

    // Set header fields and payload
    {
        frame.set_source(local_address);

        frame.set_destination(remote_address);

        frame.set_ethertype(EtherType(ETHERNET_TYPE));

        frame.payload_mut().copy_from_slice(payload_bytes);
    }

    // Find all network interface
    let interfaces = datalink::interfaces();

    let interface = interfaces
        .into_iter()
        .find(|iface| iface.name == *interface_name)
        .unwrap();

    // Create a channel (datalink)
    let (mut tx, _) = match datalink::channel(&interface, Config::default()) {
        Ok(Channel::Ethernet(tx, rx)) => (tx, rx),
        Ok(_) => {
            eprintln!("Unhandled channel type (not Ethernet).");
            return Err("Unhandled channel type (not Ethernet).".to_string());
        }
        Err(e) => {
            eprintln!("Error creating datalink channel: {}", e);
            return Err(format!("Error creating datalink channel: {}", e));
        }
    };

    // Send the frame
    match tx.send_to(&frame_buffer, None) {
        Some(Ok(_)) => {}
        Some(Err(e)) => {
            eprintln!("Failed to send: {}", e);
        }
        None => {
            eprintln!("tx.send_to returned None (no underlying channel).");
        }
    }

    return Ok(());
}
