#[async_trait::async_trait]
pub trait TcpClientSocketSettings {
    async fn get_host_port(&self) -> Option<String>;
    async fn get_tls_settings(&self) -> Option<TlsSettings>;
}

#[derive(Debug, Clone)]
pub struct TlsSettings {
    pub server_name: String,
    /// When `true`, the TLS handshake accepts ANY server certificate
    /// (self-signed, expired, wrong host) while still verifying the handshake
    /// signature. DANGER: disables MITM protection — use only for endpoints
    /// that present a self-signed certificate trusted out-of-band. Defaults to
    /// `false` via [`TlsSettings::new`].
    pub accept_invalid_certs: bool,
}

impl TlsSettings {
    /// Standard TLS settings with full certificate validation.
    pub fn new(server_name: String) -> Self {
        Self {
            server_name,
            accept_invalid_certs: false,
        }
    }
}
