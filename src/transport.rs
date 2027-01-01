//! Shared HTTP and TLS transport used by the UniFi Network and Protect clients.

use std::sync::Arc;

use reqwest::Client;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{verify_tls12_signature, verify_tls13_signature, WebPkiSupportedAlgorithms};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, SignatureScheme};
use rustls_platform_verifier::BuilderVerifierExt;

use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::error::{Error, Result};

/// Build the rustls config shared by HTTPS requests and Protect WebSockets.
///
/// The aws-lc-rs crypto provider is passed explicitly, so this never relies on
/// (or panics for lack of) a process-wide default `CryptoProvider`.
///
/// - Strict: the server certificate and hostname are checked against the OS
///   trust store with `rustls-platform-verifier`.
/// - `accept_invalid_certs`: any certificate for any hostname is accepted; see
///   [`AcceptAnyServerCert`].
///
/// No ALPN protocols are offered, so HTTPS stays on HTTP/1.1 and the same
/// config works for WebSocket upgrades.
///
/// # Security Warning
/// Passing `accept_invalid_certs = true` disables TLS certificate validation.
/// Only use this for local consoles with self-signed certificates on trusted
/// networks.
pub(crate) fn tls_config(accept_invalid_certs: bool) -> Result<ClientConfig> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let builder = ClientConfig::builder_with_provider(provider.clone())
        .with_safe_default_protocol_versions()
        .map_err(|e| Error::Tls(e.to_string()))?;

    let builder = if accept_invalid_certs {
        builder
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(AcceptAnyServerCert(
                provider.signature_verification_algorithms,
            )))
    } else {
        builder
            .with_platform_verifier()
            .map_err(|e| Error::Tls(e.to_string()))?
    };

    Ok(builder.with_no_client_auth())
}

/// Build a reqwest client with the crate's standard settings on top of a
/// config from [`tls_config`].
pub(crate) fn build_http_client(tls: ClientConfig, cookies: bool) -> Result<Client> {
    let mut builder = Client::builder()
        .user_agent(concat!("rustifi/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(std::time::Duration::from_secs(30))
        .timeout(std::time::Duration::from_secs(60))
        // reqwest recognizes the config only if both crates use the same
        // rustls version; otherwise `build()` fails with an unknown-backend
        // error (covered by the tests below).
        .tls_backend_preconfigured(tls);

    if cookies {
        let cookie_store = Arc::new(reqwest::cookie::Jar::default());
        builder = builder.cookie_store(true).cookie_provider(cookie_store);
    }

    Ok(builder.build()?)
}

/// Certificate verifier for the `*_insecure` constructors.
///
/// UniFi consoles ship self-signed certificates and are often reached by IP,
/// so any certificate chain is accepted for any hostname, like the
/// `danger_accept_invalid_certs` + `danger_accept_invalid_hostnames` native-tls
/// setup this replaces.
///
/// The TLS 1.2/1.3 handshake signatures are still checked with the provider's
/// algorithms, so the server must hold the private key of the certificate it
/// presents. This does not stop a man-in-the-middle that uses its own
/// certificate; that is the documented risk of the insecure constructors.
#[derive(Debug)]
struct AcceptAnyServerCert(WebPkiSupportedAlgorithms);

impl ServerCertVerifier for AcceptAnyServerCert {
    fn verify_server_cert(
        &self,
        _end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(message, cert, dss, &self.0)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(message, cert, dss, &self.0)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.0.supported_schemes()
    }
}

/// Execute an [`Endpoint`] request against `{url_prefix}/{path}` and
/// deserialize the JSON response.
///
/// `url_prefix` is the caller-computed base (e.g. `https://host/proxy/network/integration/v1` or the
/// remote connector form) without a trailing slash.
pub(crate) async fn execute_endpoint<E>(
    http: &Client,
    url_prefix: &str,
    api_key: Option<&str>,
    endpoint: &E,
) -> Result<E::Response>
where
    E: Endpoint,
    E::Response: for<'a> serde::Deserialize<'a>,
{
    let url = format!("{}/{}", url_prefix, endpoint.build_path());

    let mut headers = reqwest::header::HeaderMap::new();
    if let Some(api_key) = api_key {
        headers.insert("X-API-Key", api_key.parse()?);
    }

    let mut request = http.request(E::METHOD.into(), &url).headers(headers);

    // Append query parameters using reqwest's query() for proper URL encoding
    let params = endpoint.query_params();
    if !params.is_empty() {
        request = request.query(&params);
    }

    // Add JSON body for POST/PUT/PATCH methods
    if let Some(body) = endpoint.request_body()? {
        request = request.json(&body);
    }

    let response = request.send().await.map_err(without_query)?;

    if !response.status().is_success() {
        // Preserve the error body — controllers return JSON describing the
        // actual failure reason, which error_for_status() would discard.
        let status = response.status().as_u16();
        let body = response
            .text()
            .await
            .map_err(without_query)
            .unwrap_or_else(|e| format!("<failed to read error body: {e}>"));
        return Err(Error::Api { status, body });
    }

    let body = response.text().await.map_err(without_query)?;
    // Some endpoints (e.g. DELETE) return an empty body; deserialize it as null
    // so responses typed as Option<_> or () succeed.
    let effective_body = if body.trim().is_empty() {
        "null"
    } else {
        &body
    };
    serde_json::from_str(effective_body).map_err(|e| parse_error(&e, E::PATH))
}

/// Describe a parse failure without the response or the value that caused it:
/// both can hold passwords and stream URLs.
pub(crate) fn parse_error(error: &serde_json::Error, source: &str) -> Error {
    let message = error.to_string();
    // serde quotes the offending value before ", expected".
    let message = message
        .rfind(", expected ")
        .map_or(message.as_str(), |i| &message[i + 2..]);
    Error::Parse(format!("{message} (in {source})"))
}

/// Drop the query from an error's URL: filters can hold secrets such as
/// voucher codes.
fn without_query(mut error: reqwest::Error) -> reqwest::Error {
    if let Some(url) = error.url_mut() {
        url.set_query(None);
    }
    error
}

impl From<HttpMethod> for reqwest::Method {
    fn from(method: HttpMethod) -> Self {
        match method {
            HttpMethod::Get => reqwest::Method::GET,
            HttpMethod::Post => reqwest::Method::POST,
            HttpMethod::Put => reqwest::Method::PUT,
            HttpMethod::Patch => reqwest::Method::PATCH,
            HttpMethod::Delete => reqwest::Method::DELETE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustls::pki_types::PrivatePkcs8KeyDer;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    /// Serve `ok` over HTTPS with a self-signed certificate for `unifi.local`
    /// on 127.0.0.1, i.e. an untrusted cert whose name does not match the URL,
    /// as with a UniFi console reached by IP. Returns the URL.
    async fn self_signed_server() -> String {
        let cert = rcgen::generate_simple_self_signed(vec!["unifi.local".to_string()]).unwrap();
        let key = PrivatePkcs8KeyDer::from(cert.signing_key.serialize_der());
        let config = rustls::ServerConfig::builder_with_provider(Arc::new(
            rustls::crypto::aws_lc_rs::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![cert.cert.der().clone()], key.into())
        .unwrap();
        let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(config));

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("https://{}/", listener.local_addr().unwrap());
        tokio::spawn(async move {
            while let Ok((tcp, _)) = listener.accept().await {
                let acceptor = acceptor.clone();
                tokio::spawn(async move {
                    // Handshakes from the strict client fail here by design.
                    let Ok(mut tls) = acceptor.accept(tcp).await else {
                        return;
                    };
                    let mut request = [0u8; 1024];
                    let _ = tls.read(&mut request).await;
                    let _ = tls
                        .write_all(
                            b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nconnection: close\r\n\r\nok",
                        )
                        .await;
                    let _ = tls.shutdown().await;
                });
            }
        });
        url
    }

    #[tokio::test]
    async fn insecure_config_accepts_self_signed_cert_and_strict_rejects_it() {
        let url = self_signed_server().await;

        let insecure = build_http_client(tls_config(true).unwrap(), false).unwrap();
        let body = insecure
            .get(&url)
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert_eq!(body, "ok");

        let strict = build_http_client(tls_config(false).unwrap(), false).unwrap();
        let err = strict.get(&url).send().await.unwrap_err();
        assert!(
            err.is_connect(),
            "expected a TLS connect error, got {err:?}"
        );
    }
}
