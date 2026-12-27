# rustifi

Async Rust client for the UniFi Network Integration API, with optional support
for the UniFi Protect Integration API.

## Install

```toml
[dependencies]
rustifi = "2"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Add `futures` to consume page streams and Protect event streams.

> This README documents 2.0, which is not on crates.io yet. Until it is, use
> `rustifi = { git = "https://github.com/JudahZF/rustifi" }`.

### Cargo features

| Feature | Default | Adds |
| --- | --- | --- |
| `unifi` | yes | UniFi Network API: `UnifiClient`, its endpoints and models, pagination and stats helpers |
| `protect` | no | UniFi Protect Integration API: `protect::ProtectClient` |

```toml
# Network + Protect
rustifi = { version = "2", features = ["protect"] }

# Protect only
rustifi = { version = "2", default-features = false, features = ["protect"] }
```

## UniFi Network

Authentication uses an API key, sent as the `X-API-Key` header. Create one in
UniFi Network under **Settings -> Control Plane -> Integrations**.

```rust
use rustifi::api::sites::GetSites;
use rustifi::UnifiClient;

#[tokio::main]
async fn main() -> rustifi::Result<()> {
    let client = UnifiClient::with_api_key("https://unifi.example.com", "your-api-key")?;

    let sites = client.request::<GetSites>().await?;
    for site in sites.data {
        println!("Site: {} ({})", site.name, site.id);
    }

    Ok(())
}
```

`new` and `with_api_key` use the UniFi OS Integration API path,
`/proxy/network/integration/v1` (`rustifi::NETWORK_API_BASE_PATH`). Use the
`with_base_path*` constructors for another path. `UnifiClient::remote(key,
host_id)` reaches a console through the Site Manager connector at api.ui.com.

Endpoints are types in `rustifi::api`. Use `request::<E>()` for endpoints
without parameters and `execute(&endpoint)` for the rest:

```rust
use rustifi::api::devices::GetDevices;

let page = client.execute(&GetDevices::new("site-id")).await?;
println!("{} of {} devices", page.count, page.total_count);
```

| Module | Endpoints |
| --- | --- |
| `sites` | list |
| `devices` | list, get, latest statistics, pending, adopt, restart, port power cycle |
| `clients` | list, get, authorize and unauthorize guest access |
| `networks` | CRUD |
| `wifi` | broadcasts: CRUD |
| `hotspot` | vouchers: list, get, generate, delete |
| `firewall` | zones: CRUD; policies: CRUD, get and set order |
| `acl` | ACL rules: CRUD, get and set order |
| `dns` | DNS policies: CRUD |
| `traffic` | traffic matching lists: CRUD |
| `resources` | read only: WANs, VPN servers, site-to-site tunnels, RADIUS profiles, device tags, DPI categories and applications, countries |

CRUD = list, get, create, update, delete. Request types take the fields the
API requires in `new(..)`. Deeply nested sub-objects that are not modeled
(for example, firewall traffic filters) are `serde_json::Value`.

### Helpers on `UnifiClient`

- `fetch_all_devices`, `fetch_all_clients`: every page in one `Vec`.
- `stream_devices`, `stream_clients`: a `Stream` of pages. Set the page size
  with `.page_size(n)` (default 100).
- `fetch_device_with_info`, `fetch_all_devices_with_info`: device, details, and
  latest statistics in one `DeviceWithInfo`.
- `fetch_client_stats_by_device`: client counts per device.

```rust
use futures::StreamExt;

let mut pages = client.stream_clients("site-id").page_size(200);
while let Some(page) = pages.next().await {
    println!("{} clients", page?.len());
}
```

## UniFi Protect

The `protect` feature wraps the Protect Integration API (Protect 5.3 or later)
at `https://{console}/proxy/protect/integration/v1`. It uses a local API key
from the console's **Integrations** page. Where that page lives depends on the
UniFi OS version.

```rust
use rustifi::protect::ProtectClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = ProtectClient::new("https://unifi.example.com", "your-api-key")?;

    for camera in client.cameras().await? {
        println!("Camera: {} ({:?})", camera.name, camera.state);
    }

    let jpeg = client.snapshot("camera-id", true).await?;
    std::fs::write("snapshot.jpg", jpeg)?;

    Ok(())
}
```

`ProtectClient` has a method for each operation in the Protect 7.4 API. Older
versions may lack some of them. The matching endpoint types are in
`rustifi::protect::api`.

| Area | Operations |
| --- | --- |
| Console | meta info, NVR, users, identity (ULP) users |
| Cameras | list, get, patch, snapshot (main and package camera), RTSPS streams, PTZ presets and patrols, talkback session, permanent microphone disable |
| Lights, sensors, chimes, viewers, bridges, fobs, link stations | list, get, patch |
| Relays, alarm hubs | list, get, patch, trigger outputs |
| Sirens, speakers | list, get, patch, test sound, stop; sirens also play |
| Liveviews | list, get, create, patch |
| Arming | arm profiles: list, create, update, delete, select, enable, disable; external arm profiles: CRUD, arm, disarm |
| Alarm manager | trigger a webhook |
| Device asset files | list, upload |
| Point of sale | send a transaction for a camera |
| WebSocket | events, device updates, updates for chosen models |

### Live events

Motion, smart-detection, doorbell, and connectivity events come over a
WebSocket. The Integration API has no REST event history and no replay cursor.
The stream ends on disconnect, so reconnect in a loop. Events that occur while
disconnected are lost.

```rust
use futures::StreamExt;
use std::time::Duration;

loop {
    let mut stream = match client.subscribe_events().await {
        Ok(stream) => stream,
        Err(e) => {
            eprintln!("subscribe failed: {e}");
            tokio::time::sleep(Duration::from_secs(5)).await;
            continue;
        }
    };
    while let Some(msg) = stream.next().await {
        match msg {
            Ok(event) => println!("{:?} {:?}", event.action, event.item.event_type),
            Err(e) => eprintln!("stream error: {e}"),
        }
    }
    tokio::time::sleep(Duration::from_secs(5)).await;
}
```

`tokio::time` needs the tokio `time` feature. `subscribe_device_updates()`
gives partial device-state patches in the same envelope.

## TLS

TLS uses rustls, so no system OpenSSL is needed. By default, constructors
check certificates against the OS trust store. Local consoles often use
self-signed certificates. For those, use the `_insecure` variants:

- `UnifiClient`: `new_insecure`, `with_api_key_insecure`,
  `with_base_path_insecure`, `with_base_path_and_key_insecure`
- `ProtectClient`: `new_insecure`

> **Warning**: the `_insecure` variants turn off certificate and hostname
> checks, which allows man-in-the-middle attacks. Use them only on trusted
> networks.

## Errors

Calls return `rustifi::Result<T>`. A non-2xx response becomes
`Error::Api { status, body }` with the response body kept. A rejected Protect
WebSocket upgrade keeps only the body bytes that arrived with the headers.
`Error` is `#[non_exhaustive]`.

## Examples

Each example is a standalone crate. Settings come from environment variables;
see the top of each `src/main.rs`.

| Example | Shows |
| --- | --- |
| `examples/fetch-all` | Network: sites, then all devices and clients and the first page of networks per site |
| `examples/rustifi-cli` | Network: a CLI (`rustifi-cli --help`) |
| `examples/protect-events` | Protect: cameras, a snapshot, and live events |

```sh
UNIFI_URL=https://192.168.1.1 UNIFI_API_KEY=your-api-key \
  cargo run --manifest-path examples/fetch-all/Cargo.toml
```

## License

GNU General Public License v2.0 (`GPL-2.0-only`). See `LICENSE.md`.
