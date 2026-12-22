use quinn::Endpoint;
use rcgen::*;
use vtp::*;
fn pair() -> (Identity, Identity) {
    let mut p = CertificateParams::default();
    p.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let k = KeyPair::generate().unwrap();
    let ca = p.self_signed(&k).unwrap();
    let issue = |name: &str| {
        let key = KeyPair::generate().unwrap();
        let cert = CertificateParams::new(vec![name.to_owned()])
            .unwrap()
            .signed_by(&key, &ca, &k)
            .unwrap();
        Identity {
            ca: ca.der().to_vec(),
            cert: cert.der().to_vec(),
            key: key.serialize_der(),
        }
    };
    (issue("vpn.vipee.network"), issue("device"))
}
async fn run(bad: bool, name: &str) -> anyhow::Result<()> {
    let (server, mut client) = pair();
    if bad {
        let other = pair().1;
        client.cert = other.cert;
        client.key = other.key;
    }
    let s = Endpoint::server(server.server()?, "127.0.0.1:0".parse()?)?;
    let c = Endpoint::client("127.0.0.1:0".parse()?)?;
    let conn = c.connect_with(client.client()?, s.local_addr()?, name)?;
    let (a, b) = tokio::try_join!(conn, async { s.accept().await.unwrap().await })?;
    let (x, y) = tokio::try_join!(negotiate(&a, None), negotiate(&b, Some(2)))?;
    assert_eq!(x, y);
    let mut p = vec![
        0x45, 0, 0, 28, 0, 0, 64, 0, 64, 1, 0, 0, 10, 77, 0, 2, 1, 1, 1, 1, 8, 0, 247, 255, 0, 0,
        0, 0,
    ];
    let sum = p[..20]
        .chunks_exact(2)
        .map(|s| u16::from_be_bytes([s[0], s[1]]))
        .sum::<u16>();
    p[10..12].copy_from_slice(&(!sum).to_be_bytes());
    a.send_datagram(p.clone().into())?;
    let d = b.read_datagram().await?;
    assert!(valid(&d, x.0, true, x.1));
    assert!(!valid(&d, [10, 77, 0, 3], true, x.1));
    for i in 0..28 {
        assert!(!valid(&d[..i], x.0, true, x.1));
    }
    p[8] = 0;
    assert!(!valid(&p, x.0, true, x.1));
    Ok(())
}
#[tokio::test]
async fn authenticated() {
    run(false, "vpn.vipee.network").await.unwrap()
}
#[tokio::test]
async fn wrong_host() {
    assert!(run(false, "wrong.test").await.is_err())
}
#[tokio::test]
async fn foreign_client() {
    assert!(run(true, "vpn.vipee.network").await.is_err())
}
