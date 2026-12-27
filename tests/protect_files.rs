#![cfg(feature = "protect")]

use rustifi::protect::models::file::{AssetFileType, AssetMimeType};
use rustifi::protect::ProtectClient;
use rustifi::Error;
use serde_json::json;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const FILES_PATH: &str = "/proxy/protect/integration/v1/files/animations";

#[tokio::test]
async fn test_list_files() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(FILES_PATH))
        .and(header("X-API-Key", "test-key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            {
                "name": "34225b30-fe6a-11af-1690-29424bd911c2.png",
                "type": "animations",
                "originalName": "welcome-animation.png",
                "path": "/data/animations/34225b30-fe6a-11af-1690-29424bd911c2.png"
            },
            { "name": "a.caf", "type": "someFutureType", "path": "/data/a.caf" }
        ])))
        .expect(1)
        .mount(&server)
        .await;

    let client = ProtectClient::new(server.uri(), "test-key").unwrap();
    let files = client.files(AssetFileType::Animations).await.unwrap();

    assert_eq!(files.len(), 2);
    assert_eq!(files[0].name, "34225b30-fe6a-11af-1690-29424bd911c2.png");
    assert_eq!(files[0].file_type, AssetFileType::Animations);
    assert_eq!(
        files[0].original_name.as_deref(),
        Some("welcome-animation.png")
    );
    assert_eq!(
        files[0].path,
        "/data/animations/34225b30-fe6a-11af-1690-29424bd911c2.png"
    );
    assert_eq!(files[1].file_type, AssetFileType::Unknown);
    assert_eq!(files[1].original_name, None);
}

#[tokio::test]
async fn test_upload_file_sends_one_multipart_part() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(FILES_PATH))
        .and(header("X-API-Key", "test-key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "name": "1.png", "type": "animations", "path": "/data/animations/1.png"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let data = b"\x89PNG\r\n\x00\xff";
    let client = ProtectClient::new(server.uri(), "test-key").unwrap();
    let file = client
        .upload_file(
            AssetFileType::Animations,
            "a\"\r\nX-Evil: 1/b.png",
            AssetMimeType::Png,
            data,
        )
        .await
        .unwrap();
    assert_eq!(file.name, "1.png");

    let request = &server.received_requests().await.unwrap()[0];
    let content_type = request.headers["content-type"].to_str().unwrap();
    let boundary = content_type
        .strip_prefix("multipart/form-data; boundary=")
        .unwrap();
    let expected = [
        format!(
            "--{boundary}\r\n\
             Content-Disposition: form-data; name=\"file\"; \
             filename=\"a%22%0D%0AX-Evil: 1%2Fb.png\"\r\n\
             Content-Type: image/png\r\n\r\n"
        )
        .as_bytes(),
        data,
        format!("\r\n--{boundary}--\r\n").as_bytes(),
    ]
    .concat();
    assert_eq!(request.body, expected);
}

#[tokio::test]
async fn test_upload_file_keeps_the_error_body() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(FILES_PATH))
        .respond_with(
            ResponseTemplate::new(400)
                .set_body_json(json!({ "error": "Bad file", "name": "BAD_REQUEST" })),
        )
        .mount(&server)
        .await;

    let client = ProtectClient::new(server.uri(), "test-key").unwrap();
    let result = client
        .upload_file(
            AssetFileType::Animations,
            "a.gif",
            AssetMimeType::Gif,
            b"GIF",
        )
        .await;

    match result {
        Err(Error::Api { status, body }) => {
            assert_eq!(status, 400);
            assert!(body.contains("Bad file"));
        }
        other => panic!("expected an API error, got {other:?}"),
    }
}

#[test]
fn test_mime_types_match_the_spec() {
    let types = [
        AssetMimeType::Gif,
        AssetMimeType::Jpeg,
        AssetMimeType::Png,
        AssetMimeType::Mpeg,
        AssetMimeType::Mp4,
        AssetMimeType::Wave,
        AssetMimeType::Caf,
    ];
    assert_eq!(
        types.map(AssetMimeType::as_str),
        [
            "image/gif",
            "image/jpeg",
            "image/png",
            "audio/mpeg",
            "audio/mp4",
            "audio/wave",
            "audio/x-caf",
        ]
    );
}
