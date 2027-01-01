use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::error::{Error, Result};
use crate::protect::client::{ProtectClient, PROTECT_BASE_PATH};
use crate::protect::models::file::{AssetFile, AssetFileType, AssetMimeType};
use crate::transport::parse_error;
use reqwest::header::{HeaderValue, CONTENT_TYPE};
use std::collections::HashSet;

/// Fetch all device asset files of one type.
/// Endpoint: GET /proxy/protect/integration/v1/files/{fileType}
#[derive(Debug, Clone)]
pub struct GetFiles {
    pub file_type: AssetFileType,
}

impl GetFiles {
    pub fn new(file_type: AssetFileType) -> Self {
        Self { file_type }
    }
}

impl Endpoint for GetFiles {
    const PATH: &'static str = "files/{fileType}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Vec<AssetFile>;

    fn build_path(&self) -> String {
        format!("files/{}", self.file_type.as_str())
    }
}

/// Escape a file name for a quoted `filename="..."` parameter.
///
/// Quotes and control characters could end the parameter or start a new
/// header, and slashes could be read as a directory, so all of them are
/// percent-encoded. Other characters are sent as UTF-8, as browsers do.
fn escape_file_name(name: &str) -> String {
    let mut escaped = String::with_capacity(name.len());
    for c in name.chars() {
        if c.is_control() || matches!(c, '"' | '\\' | '/') {
            let mut utf8 = [0; 4];
            for byte in c.encode_utf8(&mut utf8).bytes() {
                escaped.push_str(percent_encoding::percent_encode_byte(byte));
            }
        } else {
            escaped.push(c);
        }
    }
    escaped
}

/// Pick a multipart boundary that does not occur in `data`.
///
/// Collects the taken suffixes in one pass, so data full of boundary-like text
/// cannot force a rescan per candidate.
fn boundary_for(data: &[u8]) -> String {
    const PREFIX: &str = "rustifi-boundary-";
    const SUFFIX_LEN: usize = 16;

    let taken: HashSet<&[u8]> = data
        .windows(PREFIX.len() + SUFFIX_LEN)
        .filter_map(|window| window.strip_prefix(PREFIX.as_bytes()))
        .collect();
    let mut n = 0_u64;
    loop {
        let suffix = format!("{n:0SUFFIX_LEN$x}");
        if !taken.contains(suffix.as_bytes()) {
            return format!("{PREFIX}{suffix}");
        }
        n += 1;
    }
}

/// Build a `multipart/form-data` body with a single `file` part.
///
/// Written by hand because reqwest's `multipart` feature adds dependencies.
fn multipart_body(
    boundary: &str,
    file_name: &str,
    mime_type: AssetMimeType,
    data: &[u8],
) -> Vec<u8> {
    let head = format!(
        "--{boundary}\r\n\
         Content-Disposition: form-data; name=\"file\"; filename=\"{}\"\r\n\
         Content-Type: {}\r\n\r\n",
        escape_file_name(file_name),
        mime_type.as_str(),
    );
    let tail = format!("\r\n--{boundary}--\r\n");
    [head.as_bytes(), data, tail.as_bytes()].concat()
}

impl ProtectClient {
    /// Fetch all device asset files of one type.
    pub async fn files(&self, file_type: AssetFileType) -> Result<Vec<AssetFile>> {
        self.execute(&GetFiles::new(file_type)).await
    }

    /// Upload a device asset file.
    /// Endpoint: POST /proxy/protect/integration/v1/files/{fileType}
    ///
    /// `file_name` is only the display name: the console assigns its own
    /// unique [`AssetFile::name`]. Quotes, slashes, and control characters in
    /// it are percent-encoded.
    ///
    /// This is a dedicated method because the [`Endpoint`] trait models JSON
    /// request bodies only.
    pub async fn upload_file(
        &self,
        file_type: AssetFileType,
        file_name: &str,
        mime_type: AssetMimeType,
        data: &[u8],
    ) -> Result<AssetFile> {
        let url = format!(
            "{}/{PROTECT_BASE_PATH}/files/{}",
            self.base_url(),
            file_type.as_str()
        );
        let boundary = boundary_for(data);

        let response = self
            .http()
            .post(&url)
            .header("X-API-Key", self.api_key().parse::<HeaderValue>()?)
            .header(
                CONTENT_TYPE,
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(multipart_body(&boundary, file_name, mime_type, data))
            .send()
            .await?;

        let status = response.status();
        if !status.is_success() {
            let body = response
                .text()
                .await
                .unwrap_or_else(|e| format!("<failed to read error body: {e}>"));
            return Err(Error::Api {
                status: status.as_u16(),
                body,
            });
        }

        let body = response.text().await?;
        serde_json::from_str(&body).map_err(|e| parse_error(&e, GetFiles::PATH))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundary_never_occurs_in_the_data() {
        let data = b"x rustifi-boundary-0000000000000000 y";
        assert_eq!(boundary_for(data), "rustifi-boundary-0000000000000001");
        assert_eq!(boundary_for(b""), "rustifi-boundary-0000000000000000");
        let data = b"rustifi-boundary-0000000000000001rustifi-boundary-0000000000000000";
        assert_eq!(boundary_for(data), "rustifi-boundary-0000000000000002");
    }

    #[test]
    fn file_names_cannot_break_out_of_the_header() {
        assert_eq!(
            escape_file_name("a\"\r\nX-Evil: 1\\../b\0\u{85}é.png"),
            "a%22%0D%0AX-Evil: 1%5C..%2Fb%00%C2%85é.png"
        );
    }
}
