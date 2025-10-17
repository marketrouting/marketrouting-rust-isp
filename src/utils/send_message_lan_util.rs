use crate::types::Message;

use crate::utils::send_ethernet_frame;

pub async fn send_message_lan(
    message: Message,
    interface_name: &str,
    local_address_str: &str,
    remote_address_str: &str,
) -> Result<(), String> {
    let message_json = serde_json::to_string(&message).map_err(|e| {
        let error = format!("Failed to serialize payload: {}", e);
        println!("{}", error);
        error
    })?;

    let payload_bytes = message_json.as_bytes();

    let _ = send_ethernet_frame(
        &interface_name,
        local_address_str,
        remote_address_str,
        &payload_bytes,
    );

    return Ok(());
}
