use std::env;

pub fn get_host_sk() -> Result<String, String> {
    let host_sk = env::var("HOST_SK").map_err(|e| {
        let error = format!("Failed to get interface name: {}", e);
        println!("{}", error);
        error
    })?;

    return Ok(host_sk);
}
