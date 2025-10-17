use std::env;

pub fn get_host_interface() -> Result<String, String> {
    let interface_name = env::var("INTERFACE").map_err(|e| {
        let error = format!("Failed to get interface name: {}", e);
        println!("{}", error);
        error
    })?;

    return Ok(interface_name);
}
