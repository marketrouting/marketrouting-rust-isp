use hex::FromHex;

use crate::utils::get_host_sk;

pub fn get_host_port() -> Result<u16, String> {
    let id = get_host_sk()?;

    let id_bytes = Vec::from_hex(id).map_err(|e| format!("Invalid secret key: {}", e))?;

    let id_slice: &[u8] = id_bytes.as_slice();

    let id_value = u16::from_be_bytes([id_slice[0], id_slice[1]]);

    let host_port = id_value % 10_000;

    return Ok(host_port);
}
