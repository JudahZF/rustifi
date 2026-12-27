#[cfg(feature = "unifi")]
pub mod acl;
#[cfg(feature = "unifi")]
pub mod clients;
#[cfg(feature = "unifi")]
pub mod devices;
#[cfg(feature = "unifi")]
pub mod dns;
pub mod endpoint;
#[cfg(feature = "unifi")]
pub mod firewall;
#[cfg(feature = "unifi")]
pub mod guests;
#[cfg(feature = "unifi")]
pub mod hotspot;
#[cfg(feature = "unifi")]
pub mod info;
#[cfg(feature = "unifi")]
pub mod networks;
#[cfg(feature = "unifi")]
pub mod resources;
#[cfg(feature = "unifi")]
pub mod sites;
#[cfg(feature = "unifi")]
pub mod switching;
#[cfg(feature = "unifi")]
pub mod traffic;
#[cfg(feature = "unifi")]
pub mod wifi;

pub use endpoint::Endpoint;

#[cfg(any(feature = "unifi", feature = "protect"))]
pub(crate) fn encode_id(id: &str) -> String {
    use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};

    const PATH_SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
        .remove(b'-')
        .remove(b'_')
        .remove(b'.')
        .remove(b'~');

    // The URL parser normalizes literal and percent-encoded dot segments.
    // These values are invalid IDs, but must not change the requested route.
    match id {
        "." => "%252E".to_owned(),
        ".." => "%252E%252E".to_owned(),
        _ => utf8_percent_encode(id, PATH_SEGMENT).to_string(),
    }
}
