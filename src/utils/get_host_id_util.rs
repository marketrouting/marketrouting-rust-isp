use crate::utils::{get_host_sk, sk_to_pk};

pub fn get_host_id() -> Result<String, String> {
    let host_sk = get_host_sk()?;

    let host_id = sk_to_pk(&host_sk).map_err(|e| {
        let error = format!("Failed to convert host SK to PK: {}", e);
        println!("{}", error);
        error
    })?;

    return Ok(host_id);
}
