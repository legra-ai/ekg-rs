#![cfg(not(target_family = "wasm"))]

use rustls::{ALL_VERSIONS, ClientConfig, RootCertStore};

/// Create a TLS 1.3 config to be used with Hyper, AWS SDK, etc.
pub async fn create() -> Result<ClientConfig, ekg_error::Error> {
    tracing::debug!("Attempting to create a TLS 1.3 config:");

    // Let webpki load the Mozilla root certificates.
    let mut root_store = RootCertStore::empty();

    root_store.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());

    let config =
        ClientConfig::builder_with_provider(rustls::crypto::aws_lc_rs::default_provider().into())
            .with_protocol_versions(ALL_VERSIONS)
            .expect("the AWS-LC provider must support the configured TLS protocol versions")
            .with_root_certificates(root_store)
            .with_no_client_auth();

    Ok(config)
}
