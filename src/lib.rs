//! Rust client for Ubiquiti's UniFi integration APIs.
//!
//! Authenticate with an API key to list sites, manage network resources, or
//! work with Protect devices and event streams.
//!
//! # Features
//!
//! - `unifi` (default) enables the UniFi Network API.
//! - `protect` enables the UniFi Protect API and WebSocket subscriptions.
//!
//! # List Network sites
//!
//! ```no_run
//! # #[cfg(feature = "unifi")]
//! # async fn list_sites() -> rustifi::Result<()> {
//! use rustifi::{api::sites::GetSites, UnifiClient};
//!
//! let client = UnifiClient::with_base_path_and_key(
//!     "https://unifi.example.com",
//!     "/proxy/network/integration/v1",
//!     "your-api-key",
//! )?;
//! for site in client.request::<GetSites>().await?.data {
//!     println!("{}", site.name);
//! }
//! # Ok(())
//! # }
//! ```

pub mod api;
#[cfg(feature = "unifi")]
pub mod client;
pub mod error;
pub mod models;
#[cfg(feature = "unifi")]
pub mod pagination;
#[cfg(feature = "protect")]
pub mod protect;
#[cfg(feature = "unifi")]
pub mod response;
#[cfg(feature = "unifi")]
pub mod stats;
#[cfg(any(feature = "unifi", feature = "protect"))]
pub(crate) mod transport;
#[cfg(feature = "unifi")]
pub mod wrappers;

#[cfg(feature = "unifi")]
pub use client::{UnifiClient, NETWORK_API_BASE_PATH, REMOTE_API_URL};
pub use error::{Error, Result};
#[cfg(feature = "unifi")]
pub use pagination::DEFAULT_PAGE_SIZE;
#[cfg(feature = "protect")]
pub use protect::ProtectClient;
#[cfg(feature = "unifi")]
pub use stats::{aggregate_clients_by_device, get_device_client_stats, DeviceClientStats};
#[cfg(feature = "unifi")]
pub use wrappers::DeviceWithInfo;

pub mod prelude {
    #[cfg(feature = "unifi")]
    pub use crate::api::networks::{Network, NetworkRequest};
    pub use crate::api::Endpoint;
    #[cfg(feature = "unifi")]
    pub use crate::client::UnifiClient;
    pub use crate::error::{Error, Result};
    #[cfg(feature = "unifi")]
    pub use crate::models::{
        APModel, Client, Device, DeviceType, FirewallAction, FirewallPolicy, FirewallZone, Site,
        Voucher, WifiBroadcast, WifiSecurity,
    };
    #[cfg(feature = "protect")]
    pub use crate::protect::prelude::*;
    #[cfg(feature = "unifi")]
    pub use crate::stats::DeviceClientStats;
    #[cfg(feature = "unifi")]
    pub use crate::wrappers::DeviceWithInfo;
}
