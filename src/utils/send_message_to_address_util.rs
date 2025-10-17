use crate::{
    types::Message,
    utils::{get_host_address, get_host_interface, send_message_lan},
};

pub async fn send_message_to_address(message: Message, address: String) -> Result<(), String> {
    let interface_name = get_host_interface().map_err(|e| {
        let error = format!("Failed to get interface name: {}", e);
        println!("{}", error);
        error
    })?;

    let host_address = get_host_address().map_err(|e| {
        let error = format!("Failed to get host address: {}", e);
        println!("{}", error);
        error
    })?;

    send_message_lan(message, &interface_name, &host_address, &address).await
}
