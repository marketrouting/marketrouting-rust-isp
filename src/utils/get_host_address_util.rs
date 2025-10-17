use hex::FromHex;

use crate::utils::get_host_sk;

pub fn get_host_address() -> Result<String, String> {
    let id = get_host_sk()?;

    let id_bytes = Vec::from_hex(id).map_err(|e| format!("Invalid secret key: {}", e))?;

    let address = pnet::util::MacAddr::new(
        id_bytes[0],
        id_bytes[1],
        id_bytes[2],
        id_bytes[3],
        id_bytes[4],
        id_bytes[5],
    );

    let address_str = address.to_string();

    return Ok(address_str);
}
