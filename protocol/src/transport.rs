use anyhow::{ensure, Result};
use quinn::{
    crypto::rustls::{QuicClientConfig, QuicServerConfig},
    Connection, TransportConfig,
};
use rustls::{
    pki_types::{CertificateDer, PrivateKeyDer},
    RootCertStore,
};
use std::{sync::Arc, time::Duration};
pub struct Identity {
    pub ca: Vec<u8>,
    pub cert: Vec<u8>,
    pub key: Vec<u8>,
}
impl Identity {
    fn parts(
        self,
    ) -> Result<(
        RootCertStore,
        Vec<CertificateDer<'static>>,
        PrivateKeyDer<'static>,
    )> {
        let mut roots = RootCertStore::empty();
        roots.add(self.ca.into())?;
        Ok((
            roots,
            vec![self.cert.into()],
            PrivateKeyDer::Pkcs8(self.key.into()),
        ))
    }
    pub fn server(self) -> Result<quinn::ServerConfig> {
        let (roots, chain, key) = self.parts()?;
        let verifier = rustls::server::WebPkiClientVerifier::builder_with_provider(
            roots.into(),
            rustls::crypto::ring::default_provider().into(),
        )
        .build()?;
        let mut tls = rustls::ServerConfig::builder_with_provider(
            rustls::crypto::ring::default_provider().into(),
        )
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_client_cert_verifier(verifier)
        .with_single_cert(chain, key)?;
        tls.send_tls13_tickets = 0;
        tls.alpn_protocols = vec![b"vtp/1".to_vec()];
        let mut config =
            quinn::ServerConfig::with_crypto(Arc::new(QuicServerConfig::try_from(tls)?));
        config.transport_config(transport(true)).migration(false);
        Ok(config)
    }
    pub fn client(self) -> Result<quinn::ClientConfig> {
        let (roots, chain, key) = self.parts()?;
        let mut tls = rustls::ClientConfig::builder_with_provider(
            rustls::crypto::ring::default_provider().into(),
        )
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_root_certificates(roots)
        .with_client_auth_cert(chain, key)?;
        tls.resumption = rustls::client::Resumption::disabled();
        tls.alpn_protocols = vec![b"vtp/1".to_vec()];
        let mut config = quinn::ClientConfig::new(Arc::new(QuicClientConfig::try_from(tls)?));
        config.transport_config(transport(false));
        Ok(config)
    }
}
fn transport(server: bool) -> Arc<TransportConfig> {
    let mut t = TransportConfig::default();
    t.max_concurrent_uni_streams(0u8.into())
        .max_concurrent_bidi_streams((server as u8).into())
        .keep_alive_interval(Some(Duration::from_secs(5)))
        .max_idle_timeout(Some(quinn::VarInt::from(20000u32).into()))
        .datagram_receive_buffer_size(Some(262144))
        .datagram_send_buffer_size(262144);
    Arc::new(t)
}
fn capacity(c: &Connection) -> Result<u16> {
    let n = c.max_datagram_size().unwrap_or_default().min(1150);
    ensure!(n >= 576);
    Ok(n as u16)
}
pub async fn negotiate(c: &Connection, id: Option<u8>) -> Result<([u8; 4], u16)> {
    tokio::time::timeout(Duration::from_secs(10), async {
        let cap = capacity(c)?;
        if let Some(i) = id {
            ensure!((2..255).contains(&i));
            let (mut tx, mut rx) = c.accept_bi().await?;
            let offer = rx.read_to_end(2).await?;
            ensure!(offer.len() == 2);
            let mtu = cap.min(u16::from_be_bytes([offer[0], offer[1]]));
            ensure!(mtu >= 576);
            let ip = [10, 77, 0, i];
            tx.write_all(&ip).await?;
            tx.write_all(&mtu.to_be_bytes()).await?;
            tx.finish()?;
            Ok((ip, mtu))
        } else {
            let (mut tx, mut rx) = c.open_bi().await?;
            tx.write_all(&cap.to_be_bytes()).await?;
            tx.finish()?;
            let reply = rx.read_to_end(6).await?;
            ensure!(reply.len() == 6 && reply[..3] == [10, 77, 0] && (2..255).contains(&reply[3]));
            let mtu = u16::from_be_bytes([reply[4], reply[5]]);
            ensure!((576..=cap).contains(&mtu));
            Ok(([10, 77, 0, reply[3]], mtu))
        }
    })
    .await?
}
