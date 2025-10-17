mod types;

mod constants;

mod utils;

mod db;

use crate::utils::{
    ensure_main_inbound, get_host_address, get_host_id, get_host_port, listen_api,
    listen_interface, prepare_db,
};

#[tokio::main]
async fn main() -> Result<(), String> {
    let host_id = get_host_id()?;
    let host_address = get_host_address()?;
    let host_port = get_host_port()?;

    println!("ID  : {}", host_id);
    println!("MAC : {}", host_address);
    println!("Port: {}", host_port);

    // prepare the database
    prepare_db().await?;

    // ensure the main inbound route is set
    ensure_main_inbound().await?;

    // listen for incoming messages
    tokio::spawn(listen_interface());

    // listen for user commands
    let _ = listen_api().await;

    Ok(())
}
