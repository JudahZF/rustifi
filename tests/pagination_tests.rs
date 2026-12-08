#![cfg(feature = "unifi")]

use rustifi::api::clients::GetClients;
use rustifi::api::devices::GetDevices;
use rustifi::api::Endpoint;
use rustifi::pagination::DEFAULT_PAGE_SIZE;
use rustifi::response::SiteResponse;

#[test]
fn test_default_page_size() {
    assert_eq!(DEFAULT_PAGE_SIZE, 100);
}

#[test]
fn test_get_clients_without_pagination() {
    let endpoint = GetClients::new("site-123");

    assert_eq!(endpoint.site_id, "site-123");
    assert!(endpoint.offset.is_none());
    assert!(endpoint.limit.is_none());

    let params = endpoint.query_params();
    assert!(params.is_empty());
}

#[test]
fn test_get_clients_with_pagination() {
    let endpoint = GetClients::with_pagination("site-123", 50, 25);

    assert_eq!(endpoint.site_id, "site-123");
    assert_eq!(endpoint.offset, Some(50));
    assert_eq!(endpoint.limit, Some(25));

    let params = endpoint.query_params();
    assert_eq!(params.len(), 2);
    assert!(params.contains(&("offset", "50".to_string())));
    assert!(params.contains(&("limit", "25".to_string())));
}

#[test]
fn test_get_clients_builder_pattern() {
    let endpoint = GetClients::new("site-123").offset(100).limit(50);

    assert_eq!(endpoint.offset, Some(100));
    assert_eq!(endpoint.limit, Some(50));

    let params = endpoint.query_params();
    assert_eq!(params.len(), 2);
}

#[test]
fn test_get_devices_without_pagination() {
    let endpoint = GetDevices::new("site-456");

    assert_eq!(endpoint.site_id, "site-456");
    assert!(endpoint.offset.is_none());
    assert!(endpoint.limit.is_none());

    let params = endpoint.query_params();
    assert!(params.is_empty());
}

#[test]
fn test_get_devices_with_pagination() {
    let endpoint = GetDevices::with_pagination("site-456", 0, 100);

    assert_eq!(endpoint.site_id, "site-456");
    assert_eq!(endpoint.offset, Some(0));
    assert_eq!(endpoint.limit, Some(100));

    let params = endpoint.query_params();
    assert_eq!(params.len(), 2);
}

#[test]
fn test_get_devices_builder_pattern() {
    let endpoint = GetDevices::new("site-456").offset(200).limit(100);

    assert_eq!(endpoint.offset, Some(200));
    assert_eq!(endpoint.limit, Some(100));
}

#[test]
fn test_site_response_has_more_true() {
    let response: SiteResponse<String> = SiteResponse {
        data: vec!["item1".to_string(), "item2".to_string()],
        offset: 0,
        limit: 2,
        count: 2,
        total_count: 10,
    };

    assert!(response.has_more());
    assert_eq!(response.next_offset(), Some(2));
}

#[test]
fn test_site_response_has_more_false() {
    let response: SiteResponse<String> = SiteResponse {
        data: vec!["item1".to_string(), "item2".to_string()],
        offset: 8,
        limit: 2,
        count: 2,
        total_count: 10,
    };

    assert!(!response.has_more());
    // next_offset() returns None when there are no more pages
    assert_eq!(response.next_offset(), None);
}

#[test]
fn test_site_response_empty() {
    let response: SiteResponse<String> = SiteResponse {
        data: vec![],
        offset: 0,
        limit: 100,
        count: 0,
        total_count: 0,
    };

    assert!(!response.has_more());
    // next_offset() returns None when there are no more pages
    assert_eq!(response.next_offset(), None);
}

#[test]
fn test_site_response_exact_page() {
    // When we're at the last page exactly
    let response: SiteResponse<String> = SiteResponse {
        data: vec!["item".to_string(); 10],
        offset: 90,
        limit: 10,
        count: 10,
        total_count: 100,
    };

    assert!(!response.has_more()); // 90 + 10 = 100, not less than 100
                                   // next_offset() returns None when there are no more pages
    assert_eq!(response.next_offset(), None);
}

#[test]
fn test_site_response_partial_last_page() {
    // When the last page has fewer items than the limit
    let response: SiteResponse<String> = SiteResponse {
        data: vec!["item".to_string(); 5],
        offset: 95,
        limit: 10,
        count: 5,
        total_count: 100,
    };

    assert!(!response.has_more()); // 95 + 5 = 100, not less than 100
                                   // next_offset() returns None when there are no more pages
    assert_eq!(response.next_offset(), None);
}

#[tokio::test]
async fn collection_advances_by_items_received_and_stops_on_an_empty_page() {
    use rustifi::UnifiClient;
    use serde_json::json;
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    for (offset, data) in [
        (0, json!([{ "id": "first" }])),
        (1, json!([{ "id": "second" }])),
        (2, json!([])),
    ] {
        Mock::given(method("GET"))
            .and(path("/integration/v1/sites/site/clients"))
            .and(query_param("offset", offset.to_string()))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "offset": offset,
                "limit": 100,
                "count": usize::from(offset < 2),
                "totalCount": 3,
                "data": data,
            })))
            .expect(1)
            .mount(&server)
            .await;
    }

    let client = UnifiClient::with_base_path(server.uri(), "/integration/v1").unwrap();
    let clients = client.fetch_all_clients("site").await.unwrap();
    let ids: Vec<_> = clients.iter().map(|client| client.id.as_str()).collect();
    assert_eq!(ids, ["first", "second"]);
}

#[tokio::test]
async fn stream_reports_a_repeated_offset_and_terminates() {
    use futures::StreamExt;
    use rustifi::{Error, UnifiClient};
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/integration/v1/sites/site/clients"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "offset": 0, "limit": 1, "count": 1, "totalCount": 2,
            "data": [{ "id": "first" }],
        })))
        .expect(2)
        .mount(&server)
        .await;

    let client = UnifiClient::with_base_path(server.uri(), "/integration/v1").unwrap();
    let mut stream = client.stream_clients("site").page_size(1);
    assert_eq!(stream.next().await.unwrap().unwrap()[0].id, "first");
    assert!(matches!(
        stream.next().await,
        Some(Err(Error::Pagination {
            requested: 1,
            received: 0
        }))
    ));
    assert!(stream.next().await.is_none());
}

#[tokio::test]
async fn device_info_finds_a_device_after_the_first_page() {
    use rustifi::UnifiClient;
    use serde_json::json;
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    let device = json!({
        "id": "target", "macAddress": "aa:bb:cc:dd:ee:ff", "ipAddress": "192.168.1.2",
        "name": "Target", "model": "U6-Pro", "state": "ONLINE", "supported": true,
        "firmwareUpdatable": false, "configurationId": "config",
    });
    let mut other = device.clone();
    other["id"] = json!("other");
    for (offset, item) in [(0, other), (1, device.clone())] {
        Mock::given(method("GET"))
            .and(path("/integration/v1/sites/site/devices"))
            .and(query_param("offset", offset.to_string()))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "offset": offset, "limit": 1, "count": 1, "totalCount": 2, "data": [item],
            })))
            .expect(1)
            .mount(&server)
            .await;
    }
    Mock::given(method("GET"))
        .and(path("/integration/v1/sites/site/devices/target"))
        .respond_with(ResponseTemplate::new(200).set_body_json(device))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(
            "/integration/v1/sites/site/devices/target/statistics/latest",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "uptimeSec": 7 })))
        .mount(&server)
        .await;

    let client = UnifiClient::with_base_path(server.uri(), "/integration/v1").unwrap();
    let info = client
        .fetch_device_with_info("site", "target")
        .await
        .unwrap();
    assert_eq!(info.id(), "target");
    assert_eq!(info.uptime_sec(), 7);
}
