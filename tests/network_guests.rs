#![cfg(feature = "unifi")]

//! Hotspot guest and voucher endpoints against the Network spec (v11.1.65).

use rustifi::api::clients::GuestAuthorizationMethod;
use rustifi::api::guests::{
    EndHotspotGuestAccess, EndHotspotGuestAccessByFilter, GetHotspotGuest, GetHotspotGuests,
    IssuePersonalWifiPassword, RevokePersonalWifiPassword,
};
use rustifi::api::hotspot::{
    DeleteVoucher, DeleteVouchersByFilter, GenerateVouchers, GenerateVouchersRequest, GetVoucher,
    GetVouchers,
};
use rustifi::{Error, UnifiClient};
use serde_json::{json, Value};
use wiremock::matchers::{body_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const GUESTS: &str = "/proxy/network/integration/v1/sites/site-1/hotspot/guests";
const VOUCHERS: &str = "/proxy/network/integration/v1/sites/site-1/hotspot/vouchers";

fn client_for(server: &MockServer) -> UnifiClient {
    UnifiClient::with_api_key(server.uri(), "test-api-key").unwrap()
}

/// Answer one `verb` request to `url_path` with `response`.
async fn serve(verb: &str, url_path: &str, response: ResponseTemplate) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method(verb))
        .and(path(url_path))
        .and(header("X-API-Key", "test-api-key"))
        .respond_with(response)
        .expect(1)
        .mount(&server)
        .await;
    server
}

/// Decoded query pairs and body of the only request the server received.
async fn received(server: &MockServer) -> (Vec<(String, String)>, Vec<u8>) {
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    let query = requests[0].url.query_pairs().into_owned().collect();
    (query, requests[0].body.clone())
}

fn pairs(expected: &[(&str, &str)]) -> Vec<(String, String)> {
    expected
        .iter()
        .map(|(name, value)| ((*name).to_string(), (*value).to_string()))
        .collect()
}

fn ok(body: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(body)
}

fn full_guest() -> Value {
    json!({
        "id": "guest-1",
        "macAddress": "ba:42:8b:0d:f4:9c",
        "authorization": {
            "authorizationMethod": "VOUCHER",
            "authorizedAt": "2026-12-27T10:00:00Z",
            "expiresAt": "2026-12-28T10:00:00Z",
            "dataUsageLimitMBytes": 1024,
            "rxRateLimitKbps": 1000,
            "txRateLimitKbps": 500,
            "voucherId": "voucher-1",
            "usage": { "bytes": 30, "durationSec": 60, "rxBytes": 10, "txBytes": 20 }
        },
        "guestDetails": {
            "firstName": "Jane", "lastName": "Doe",
            "email": "jane.doe@example.com", "roomNumber": "101"
        },
        "personalWifiPassword": {
            "ssid": "Hotel Guests", "chosenByGuest": false, "password": "hunter2-wifi"
        }
    })
}

fn full_voucher() -> Value {
    json!({
        "id": "voucher-1", "code": "4861409510", "name": "hotel-guest",
        "createdAt": "2026-12-27T09:00:00Z",
        "activatedAt": "2026-12-27T10:00:00Z",
        "expiresAt": "2026-12-28T10:00:00Z",
        "authorizedGuestLimit": 5, "authorizedGuestCount": 2, "expired": true,
        "timeLimitMinutes": 1440, "dataUsageLimitMBytes": 1024,
        "rxRateLimitKbps": 1000, "txRateLimitKbps": 500
    })
}

#[tokio::test]
async fn list_guests_sends_query_and_parses_minimal_and_unknown_entries() {
    let minimal = json!({
        "id": "guest-2",
        "macAddress": "aa:bb:cc:dd:ee:ff",
        "authorization": {
            "authorizationMethod": "CARRIER_PIGEON",
            "authorizedAt": "2026-12-27T10:00:00Z",
            "expiresAt": "2026-12-28T10:00:00Z"
        }
    });
    let server = serve(
        "GET",
        GUESTS,
        ok(json!({
            "offset": 50, "limit": 2, "count": 2, "totalCount": 60,
            "data": [full_guest(), minimal]
        })),
    )
    .await;

    let filter = "guestDetails.roomNumber.eq('101')";
    let page = client_for(&server)
        .execute(
            &GetHotspotGuests::new("site-1")
                .offset(50)
                .limit(2)
                .filter(filter),
        )
        .await
        .unwrap();

    let (query, _) = received(&server).await;
    assert_eq!(
        query,
        pairs(&[("offset", "50"), ("limit", "2"), ("filter", filter)])
    );
    assert_eq!(page.next_offset(), Some(52));

    let minimal = &page.data[1];
    assert_eq!(
        minimal.authorization.authorization_method,
        GuestAuthorizationMethod::Unknown
    );
    assert_eq!(minimal.guest_details, None);
    assert_eq!(minimal.personal_wifi_password, None);
}

#[tokio::test]
async fn get_guest_parses_every_field_and_redacts_the_password() {
    let server = serve("GET", &format!("{GUESTS}/guest-1"), ok(full_guest())).await;
    let guest = client_for(&server)
        .execute(&GetHotspotGuest::new("site-1", "guest-1"))
        .await
        .unwrap();

    assert_eq!(guest.id, "guest-1");
    assert_eq!(guest.mac_address.as_str(), "ba:42:8b:0d:f4:9c");
    assert_eq!(
        guest.authorization.authorization_method,
        GuestAuthorizationMethod::Voucher
    );
    assert_eq!(guest.authorization.voucher_id.as_deref(), Some("voucher-1"));
    assert_eq!(guest.authorization.data_usage_limit_mbytes, Some(1024));
    assert_eq!(guest.authorization.usage.as_ref().unwrap().tx_bytes, 20);

    let debug = format!("{guest:?}");
    assert!(!debug.contains("hunter2-wifi"), "{debug}");

    let details = guest.guest_details.unwrap();
    assert_eq!(details.first_name.as_deref(), Some("Jane"));
    assert_eq!(details.last_name.as_deref(), Some("Doe"));
    assert_eq!(details.email.as_deref(), Some("jane.doe@example.com"));
    assert_eq!(details.room_number.as_deref(), Some("101"));

    let wifi = guest.personal_wifi_password.unwrap();
    assert_eq!(wifi.ssid, "Hotel Guests");
    assert!(!wifi.chosen_by_guest);
    assert_eq!(wifi.password.as_deref(), Some("hunter2-wifi"));
}

#[tokio::test]
async fn end_access_targets_one_guest_without_a_filter() {
    let server = serve(
        "DELETE",
        &format!("{GUESTS}/guest-1"),
        ok(json!({ "unauthorizedGuestDeviceCount": 1 })),
    )
    .await;
    let ended = client_for(&server)
        .execute(&EndHotspotGuestAccess::new("site-1", "guest-1"))
        .await
        .unwrap();
    assert_eq!(ended.unauthorized_guest_device_count, 1);
    assert_eq!(received(&server).await, (vec![], vec![]));
}

#[tokio::test]
async fn end_access_by_filter_sends_the_filter() {
    let server = serve(
        "DELETE",
        GUESTS,
        ok(json!({ "unauthorizedGuestDeviceCount": 500 })),
    )
    .await;
    let filter = "authorization.voucherId.eq(voucher-1)";
    let ended = client_for(&server)
        .execute(&EndHotspotGuestAccessByFilter::new("site-1", filter))
        .await
        .unwrap();
    assert_eq!(ended.unauthorized_guest_device_count, 500);
    assert_eq!(
        received(&server).await,
        (pairs(&[("filter", filter)]), vec![])
    );
}

/// Callers repeat the bulk call until the count is 0, so a missing count must
/// not read as "done".
#[tokio::test]
async fn end_access_by_filter_rejects_a_missing_count() {
    let server = serve("DELETE", GUESTS, ok(json!({}))).await;
    let error = client_for(&server)
        .execute(&EndHotspotGuestAccessByFilter::new("site-1", "id.eq(x)"))
        .await
        .unwrap_err();
    assert!(matches!(error, Error::Parse(_)), "{error:?}");
}

#[tokio::test]
async fn issue_personal_wifi_password_parses_created_response() {
    let server = serve(
        "POST",
        &format!("{GUESTS}/guest-1/personal-wifi-password"),
        ResponseTemplate::new(201).set_body_json(json!({
            "ssid": "Hotel Guests", "chosenByGuest": false, "password": "hunter2-wifi"
        })),
    )
    .await;
    let issued = client_for(&server)
        .execute(&IssuePersonalWifiPassword::new("site-1", "guest-1"))
        .await
        .unwrap();
    assert_eq!(issued.password.as_deref(), Some("hunter2-wifi"));
    assert_eq!(received(&server).await, (vec![], vec![]));
}

#[tokio::test]
async fn errors_do_not_leak_passwords_or_voucher_codes() {
    let server = serve(
        "POST",
        &format!("{GUESTS}/guest-1/personal-wifi-password"),
        ok(json!({ "ssid": "Hotel", "password": "x", "chosenByGuest": "hunter2-wifi" })),
    )
    .await;
    let parse = client_for(&server)
        .execute(&IssuePersonalWifiPassword::new("site-1", "guest-1"))
        .await
        .unwrap_err();
    assert!(matches!(parse, Error::Parse(_)), "{parse:?}");

    // Nothing listens on port 1, so the request fails to connect.
    let connect = UnifiClient::with_api_key("http://127.0.0.1:1", "test-api-key")
        .unwrap()
        .execute(&GetVouchers::new("site-1").filter("code.eq('hunter2-code')"))
        .await
        .unwrap_err();
    assert!(matches!(connect, Error::Request(_)), "{connect:?}");

    for error in [parse, connect] {
        let text = format!("{error} {error:?}");
        assert!(!text.contains("hunter2"), "{text}");
    }
}

#[tokio::test]
async fn issue_personal_wifi_password_reports_conflict() {
    let server = serve(
        "POST",
        &format!("{GUESTS}/guest-1/personal-wifi-password"),
        ResponseTemplate::new(409).set_body_json(json!({ "message": "off" })),
    )
    .await;
    let error = client_for(&server)
        .execute(&IssuePersonalWifiPassword::new("site-1", "guest-1"))
        .await
        .unwrap_err();
    assert!(matches!(error, Error::Api { status: 409, .. }), "{error:?}");
}

#[tokio::test]
async fn revoke_personal_wifi_password_accepts_empty_body() {
    let server = serve(
        "DELETE",
        &format!("{GUESTS}/guest-1/personal-wifi-password"),
        ResponseTemplate::new(200),
    )
    .await;
    let body = client_for(&server)
        .execute(&RevokePersonalWifiPassword::new("site-1", "guest-1"))
        .await
        .unwrap();
    assert_eq!(body.http_status_code, None);
}

#[tokio::test]
async fn guest_ids_are_encoded_as_one_path_segment() {
    let server = serve(
        "DELETE",
        &format!("{GUESTS}/a%2Fb%3Fc"),
        ok(json!({ "unauthorizedGuestDeviceCount": 0 })),
    )
    .await;
    client_for(&server)
        .execute(&EndHotspotGuestAccess::new("site-1", "a/b?c"))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_vouchers_sends_filter() {
    let server = serve(
        "GET",
        VOUCHERS,
        ok(json!({
            "offset": 0, "limit": 100, "count": 1, "totalCount": 1, "data": [full_voucher()]
        })),
    )
    .await;
    let page = client_for(&server)
        .execute(&GetVouchers::new("site-1").filter("expired.eq(true)"))
        .await
        .unwrap();
    assert_eq!(page.data[0].id, "voucher-1");
    assert_eq!(
        received(&server).await.0,
        pairs(&[("filter", "expired.eq(true)")])
    );
}

#[tokio::test]
async fn get_voucher_parses_guest_and_expiry_fields_and_redacts_the_code() {
    let server = serve("GET", &format!("{VOUCHERS}/voucher-1"), ok(full_voucher())).await;
    let voucher = client_for(&server)
        .execute(&GetVoucher::new("site-1", "voucher-1"))
        .await
        .unwrap();
    assert_eq!(voucher.code, "4861409510");
    assert_eq!(voucher.authorized_guest_limit, Some(5));
    assert_eq!(voucher.authorized_guest_count, 2);
    assert!(voucher.expired);
    assert_eq!(voucher.expires_at.as_deref(), Some("2026-12-28T10:00:00Z"));

    let debug = format!("{voucher:?}");
    assert!(!debug.contains("4861409510"), "{debug}");
}

#[tokio::test]
async fn generate_vouchers_sends_guest_limit_only_when_set() {
    let server = MockServer::start().await;
    for body in [
        json!({ "count": 2, "name": "hotel", "timeLimitMinutes": 60 }),
        json!({ "count": 2, "name": "hotel", "timeLimitMinutes": 60, "authorizedGuestLimit": 5 }),
    ] {
        Mock::given(method("POST"))
            .and(path(VOUCHERS))
            .and(body_json(body))
            .respond_with(
                ResponseTemplate::new(201).set_body_json(json!({ "vouchers": [full_voucher()] })),
            )
            .expect(1)
            .mount(&server)
            .await;
    }

    let client = client_for(&server);
    let request = GenerateVouchersRequest::new(2, "hotel", 60);
    for request in [request.clone(), request.authorized_guest_limit(5)] {
        let created = client
            .execute(&GenerateVouchers::new("site-1", request))
            .await
            .unwrap();
        assert_eq!(created.data.vouchers.len(), 1);
    }
}

#[tokio::test]
async fn delete_vouchers_by_filter_sends_the_filter() {
    let server = serve("DELETE", VOUCHERS, ok(json!({ "vouchersDeleted": 7 }))).await;
    let filter = "name.like('hotel*')";
    let deleted = client_for(&server)
        .execute(&DeleteVouchersByFilter::new("site-1", filter))
        .await
        .unwrap();
    assert_eq!(deleted.vouchers_deleted, 7);
    assert_eq!(
        received(&server).await,
        (pairs(&[("filter", filter)]), vec![])
    );
}

#[tokio::test]
async fn delete_voucher_targets_one_voucher_without_a_filter() {
    let server = serve(
        "DELETE",
        &format!("{VOUCHERS}/voucher-1"),
        ok(json!({ "vouchersDeleted": 1 })),
    )
    .await;
    let deleted = client_for(&server)
        .execute(&DeleteVoucher::new("site-1", "voucher-1"))
        .await
        .unwrap();
    assert_eq!(deleted.vouchers_deleted, 1);
    assert_eq!(received(&server).await, (vec![], vec![]));
}

#[test]
fn voucher_filters_are_redacted_in_debug() {
    use rustifi::api::hotspot::{DeleteVouchersByFilter, GetVouchers};
    let filter = "code.eq('4861409510')";
    let list = format!("{:?}", GetVouchers::new("s").filter(filter));
    let delete = format!("{:?}", DeleteVouchersByFilter::new("s", filter));
    assert!(!list.contains("4861409510"), "{list}");
    assert!(!delete.contains("4861409510"), "{delete}");
}

#[test]
fn bulk_deletes_reject_a_blank_filter() {
    use rustifi::api::guests::EndHotspotGuestAccessByFilter;
    use rustifi::api::hotspot::DeleteVouchersByFilter;
    use rustifi::api::Endpoint as _;
    for filter in ["", "  "] {
        assert!(DeleteVouchersByFilter::new("s", filter)
            .request_body()
            .is_err());
        assert!(EndHotspotGuestAccessByFilter::new("s", filter)
            .request_body()
            .is_err());
    }
    assert!(DeleteVouchersByFilter::new("s", "expired.eq(true)")
        .request_body()
        .is_ok());
}
