//! Command-line front end for [`UnifiFetcher`].
//!
//! Connection settings come from flags or the matching `UNIFI_*` environment
//! variables. Set `RUST_LOG=debug` to see HTTP-level logs.

use std::process::ExitCode;

use clap::{Parser, Subcommand};
use rustifi_cli::UnifiFetcher;

/// Fetch and display data from a UniFi Network controller.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Controller URL, for example https://192.168.1.1
    #[arg(long, env = "UNIFI_URL")]
    url: String,

    /// Network Integration API key
    #[arg(long, env = "UNIFI_API_KEY", hide_env_values = true)]
    api_key: String,

    /// API base path on the controller
    #[arg(
        long,
        env = "UNIFI_BASE_PATH",
        default_value = "/proxy/network/integration/v1"
    )]
    base_path: String,

    /// Accept self-signed TLS certificates (trusted networks only)
    #[arg(
        long,
        env = "UNIFI_INSECURE",
        value_parser = clap::builder::FalseyValueParser::new()
    )]
    insecure: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List sites
    Sites,
    /// List devices in a site
    Devices {
        site_id: String,
        /// Fetch every page instead of the first
        #[arg(long)]
        all: bool,
        /// Fetch details and statistics for every device
        #[arg(long, conflicts_with = "all")]
        with_info: bool,
    },
    /// Show one device with details and statistics
    Device { site_id: String, device_id: String },
    /// List clients in a site
    Clients {
        site_id: String,
        /// Fetch every page instead of the first
        #[arg(long)]
        all: bool,
        /// Print every page as it arrives
        #[arg(long, conflicts_with = "all")]
        stream: bool,
    },
    /// Count clients per device
    ClientStats { site_id: String },
    /// List networks in a site
    Networks { site_id: String },
}

#[tokio::main]
async fn main() -> ExitCode {
    env_logger::init();

    match run(Cli::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

async fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error>> {
    let fetcher = UnifiFetcher::new(&cli.url, &cli.api_key, Some(&cli.base_path), cli.insecure)?;

    match cli.command {
        Command::Sites => {
            fetcher.fetch_sites().await?;
        }
        Command::Devices {
            site_id,
            with_info: true,
            ..
        } => fetcher.fetch_all_devices_with_info(&site_id).await?,
        Command::Devices {
            site_id, all: true, ..
        } => fetcher.fetch_all_devices(&site_id).await?,
        Command::Devices { site_id, .. } => fetcher.fetch_devices(&site_id).await?,
        Command::Device { site_id, device_id } => {
            fetcher.fetch_device_details(&site_id, &device_id).await?
        }
        Command::Clients {
            site_id,
            stream: true,
            ..
        } => fetcher.stream_clients(&site_id).await?,
        Command::Clients {
            site_id, all: true, ..
        } => fetcher.fetch_all_clients(&site_id).await?,
        Command::Clients { site_id, .. } => fetcher.fetch_clients(&site_id).await?,
        Command::ClientStats { site_id } => fetcher.fetch_client_stats_by_device(&site_id).await?,
        Command::Networks { site_id } => fetcher.fetch_networks(&site_id).await?,
    }

    Ok(())
}
