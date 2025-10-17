use std::str::FromStr;

use pnet::datalink::{Channel, Config};
use pnet::packet::Packet;
use pnet::{datalink, packet::ethernet::EthernetPacket};

use crate::types::Message;
use crate::utils::{get_host_address, process_message};
use crate::{constants::ETHERNET_TYPE, utils::get_host_interface};

pub async fn listen_interface() -> Result<(), String> {
    let interface_name = get_host_interface().map_err(|e| {
        let error = format!("Failed to get interface name: {}", e);
        println!("{}", error);
        error
    })?;

    let local_address_str = get_host_address().map_err(|e| {
        let error = format!("Failed to get local address: {}", e);
        println!("{}", error);
        error
    })?;

    let local_address =
        pnet::util::MacAddr::from_str(&local_address_str).expect("Invalid local address");

    // Find all network interface
    let interfaces = datalink::interfaces();

    let interface = interfaces
        .into_iter()
        .find(|iface| iface.name == *interface_name)
        .ok_or_else(|| {
            let error = format!("Could not find interface {}", interface_name);
            println!("{}", error);
            error
        })?;

    // Create a channel (datalink)
    let (_, mut rx) = match datalink::channel(&interface, Config::default()) {
        Ok(Channel::Ethernet(tx, rx)) => (tx, rx),
        Ok(_) => {
            eprintln!("Unhandled channel type (not Ethernet).");
            return Err(format!("Unhandled channel type (not Ethernet)."));
        }
        Err(e) => {
            eprintln!("Error creating datalink channel: {}", e);
            return Err(format!("Error creating datalink channel: {}", e));
        }
    };

    // let mut count = 0;
    loop {
        if let Ok(packet) = rx.next() {
            if let Some(eth_pkt) = EthernetPacket::new(packet) {
                let ethertype = eth_pkt.get_ethertype().0;
                let source = eth_pkt.get_source();
                let destination = eth_pkt.get_destination();

                let payload_bytes = eth_pkt.payload();

                let is_ether_type = ethertype == ETHERNET_TYPE;

                let is_unicast = destination == local_address;
                let is_broadcast = destination.is_broadcast();
                let is_destination = is_unicast || is_broadcast;

                let is_listened = is_ether_type && is_destination;

                if is_listened {
                    // count += 1;

                    let payload_str = String::from_utf8_lossy(payload_bytes);

                    // println!("#{} ({}) -> {:?}", count, eth_pkt.get_source(), payload_str);

                    let message: Message = serde_json::from_str(&payload_str).map_err(|e| {
                        let error = format!("Failed to deserialize message: {}", e);
                        println!("{}", error);
                        error
                    })?;

                    process_message(message, source.to_string(), is_broadcast)
                        .await
                        .map_err(|e| {
                            let error = format!("Failed to process message: {}", e);
                            println!("{}", error);
                            error
                        })?;
                }
            }
        }
    }
}
