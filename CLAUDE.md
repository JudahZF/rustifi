# CLAUDE.md - rustifi

Async Rust client for the UniFi Network Integration API, plus the UniFi Protect
Integration API behind the `protect` feature.

## Commands

- `cargo build`, `cargo test`, `cargo fmt`
- `cargo test <name>` runs matching tests.
- Feature combos (CI runs these with `--locked` on stable, beta, nightly):
  - `cargo test` (default: `unifi`)
  - `cargo build --no-default-features`
  - `cargo test --no-default-features --features protect`
  - `cargo test --all-features`
- Lint (CI, stable):
  - `cargo fmt --all -- --check`
  - `cargo clippy --locked --all-targets --all-features -- -D warnings`
  - `RUSTDOCFLAGS="-D warnings" cargo doc --locked --all-features --no-deps`
- Examples are standalone crates with their own `Cargo.lock`, not workspace
  members. CI runs
  `cargo check --locked --manifest-path examples/<name>/Cargo.toml`.

## Features

- `unifi` (default): Network API. Gates `client`, `pagination`, `response`,
  `stats`, `wrappers`, and most of `api` and `models`.
- `protect`: Protect API (`src/protect/`). Adds `tokio-tungstenite` for the
  WebSocket streams.
- TLS is rustls with the aws-lc-rs provider, built once in
  `transport::tls_config` and shared by reqwest and the WebSockets. No system
  OpenSSL is needed. Do not add `native-tls` or rely on a global
  `CryptoProvider`.
- Shared code (`api/endpoint.rs`, `models/common.rs`, `error.rs`,
  `transport.rs`) must build with either feature alone.
- Gate new Network code with `#[cfg(feature = "unifi")]`. Test files in
  `tests/` start with `#![cfg(feature = "...")]`.

## Layout

- `src/lib.rs`: modules, feature gates, re-exports, `prelude`.
- `src/error.rs`: `Error` (thiserror, `#[non_exhaustive]`) and `Result<T>`.
- `src/transport.rs`: crate-private HTTP client setup and `execute_endpoint`.
- `src/api/`: the `Endpoint` trait and one module per Network resource.
- `src/models/`: Network models. `src/response/`: response wrappers
  (`ApiResponse`, `SiteResponse`, ...).
- `src/client.rs`: `UnifiClient`. `pagination.rs`, `wrappers.rs`, `stats.rs`
  add helper methods and types.
- `src/protect/`: `client.rs` (`ProtectClient`), `api/`, `models/`, `ws.rs`
  (WebSocket event and device-update streams).
- `tests/`: integration tests against `wiremock`.

## Conventions

- New endpoint: a struct in `src/api/<resource>.rs` or `src/protect/api/`
  that implements `Endpoint` (`PATH`, `METHOD`, `Response`; override
  `build_path`, `query_params`, `request_body` as needed). Callers use
  `client.execute(&E::new(..))`, or `client.request::<E>()` when `E: Default`.
- Protect IDs in URL paths go through `protect::api::encode_id`.
- Errors: return `crate::Result<T>`. Add an `Error` variant for a new failure
  kind. No `Box<dyn Error>` in the public API. Avoid `unwrap` and `expect`
  in library code outside tests.
- Models: derive `Clone, Debug, Deserialize, PartialEq` (plus `Eq`, `Default`,
  `Copy`, `Hash` where they fit). Use `#[serde(default)]` on optional fields and
  an `#[serde(other)] Unknown` variant on API enums so new values still parse.
  If the enum is also sent in requests, use `#[serde(other, skip_serializing)]`.
- Requests follow the official spec (developer.ui.com/network, /protect):
  required fields are `new(..)` arguments, optional ones are builder methods.
- TLS checks stay on by default. Only the explicit `_insecure` constructors
  turn them off.
- Doc comments on public items. Doctests that need a controller use `no_run`.
- Keep `README.md` in sync with the public API.

## Releases

- Conventional Commits. CI checks PR commits. `sailr.json` lists the allowed
  types and a subject length of 10 to 52 characters.
- release-plz and git-cliff set versions and write `CHANGELOG.md`. Do not edit
  `CHANGELOG.md` by hand. Mark breaking changes with `!` or a
  `BREAKING CHANGE:` footer.
