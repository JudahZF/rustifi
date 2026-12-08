//! List Protect cameras, save a snapshot of the first one, then tail live events.
//!
//! Environment:
//! - `PROTECT_URL` (required), for example `https://192.168.1.1`
//! - `PROTECT_API_KEY` (required), a Protect Integration API key
//! - `PROTECT_INSECURE=1` (optional) accepts self-signed certificates; use it
//!   on trusted networks only

use std::error::Error;
use std::time::Duration;

use futures::StreamExt;
use rustifi::protect::ProtectClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let base_url = require_env("PROTECT_URL")?;
    let api_key = require_env("PROTECT_API_KEY")?;

    let client = if std::env::var("PROTECT_INSECURE").is_ok_and(|v| v == "1") {
        ProtectClient::new_insecure(base_url, api_key)?
    } else {
        ProtectClient::new(base_url, api_key)?
    };

    let info = client.meta_info().await?;
    println!("Protect version: {}", info.application_version);

    let cameras = client.cameras().await?;
    for camera in &cameras {
        println!(
            "Camera: {} [{}] ({:?})",
            camera.name, camera.id, camera.state
        );
    }

    if let Some(camera) = cameras.first() {
        let jpeg = client.snapshot(&camera.id, false).await?;
        let path = format!("{}.jpg", camera.id);
        std::fs::write(&path, jpeg)?;
        println!("Saved snapshot of {} to {}", camera.name, path);
    }

    println!("Tailing live events (Ctrl-C to quit)...");
    loop {
        let mut stream = match client.subscribe_events().await {
            Ok(stream) => stream,
            Err(e) => {
                eprintln!("subscription failed: {e}; retrying in 5s");
                tokio::time::sleep(Duration::from_secs(5)).await;
                continue;
            }
        };
        while let Some(msg) = stream.next().await {
            match msg {
                Ok(event) => println!(
                    "[{:?}] {:?} on {} (smart: {:?})",
                    event.action,
                    event.item.event_type,
                    event.item.device,
                    event.item.smart_detect_types
                ),
                Err(e) => eprintln!("stream error: {e}"),
            }
        }
        eprintln!("disconnected; reconnecting in 5s (events in between are lost)");
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
}

fn require_env(name: &str) -> Result<String, String> {
    std::env::var(name).map_err(|_| format!("{name} is not set"))
}
