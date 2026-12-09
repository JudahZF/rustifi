//! Fetch the sites, then all devices and clients and the first page of
//! networks in each site. `GetSites` and `GetNetworks` take no paging
//! parameters yet, so each returns one page (the API's default size).
//!
//! Environment:
//! - `UNIFI_URL` (required), for example `https://192.168.1.1`
//! - `UNIFI_API_KEY` (required), a Network Integration API key
//! - `UNIFI_BASE_PATH` (optional), defaults to `/proxy/network/integration/v1`
//! - `UNIFI_INSECURE=1` (optional) accepts self-signed certificates; use it on
//!   trusted networks only

use std::error::Error;

use rustifi::api::networks::GetNetworks;
use rustifi::api::sites::GetSites;
use rustifi::{UnifiClient, NETWORK_API_BASE_PATH};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let url = require_env("UNIFI_URL")?;
    let api_key = require_env("UNIFI_API_KEY")?;
    let base_path =
        std::env::var("UNIFI_BASE_PATH").unwrap_or_else(|_| NETWORK_API_BASE_PATH.to_string());

    let client = if std::env::var("UNIFI_INSECURE").is_ok_and(|v| v == "1") {
        UnifiClient::with_base_path_and_key_insecure(url, base_path, api_key)?
    } else {
        UnifiClient::with_base_path_and_key(url, base_path, api_key)?
    };

    let sites = client.request::<GetSites>().await?.data;
    println!("Found {} site(s)", sites.len());

    for site in &sites {
        println!("\n=== Site: {} ({}) ===", site.display_name(), site.id);

        let devices = client.fetch_all_devices(&site.id).await?;
        println!("\nDevices ({}):", devices.len());
        for device in &devices {
            println!("  {} [{}] {:?}", device.name, device.model, device.state);
        }

        let clients = client.fetch_all_clients(&site.id).await?;
        println!("\nClients ({}):", clients.len());
        for c in &clients {
            let ip = c.ip_address.as_ref().map(ToString::to_string);
            println!(
                "  {} {:?} {}",
                c.name.as_deref().unwrap_or("unnamed"),
                c.client_type,
                ip.as_deref().unwrap_or("-")
            );
        }

        let networks = client.execute(&GetNetworks::new(&site.id)).await?;
        println!(
            "\nNetworks ({} of {}):",
            networks.count, networks.total_count
        );
        for network in &networks.data {
            println!("  {} (VLAN {})", network.name, network.vlan_id);
        }
    }

    Ok(())
}

fn require_env(name: &str) -> Result<String, String> {
    std::env::var(name).map_err(|_| format!("{name} is not set"))
}
