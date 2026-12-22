use std::{fs::read, time::Duration};
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = vtp::Identity {
        ca: read("ca.der")?,
        cert: read("client.der")?,
        key: read("client-key.der")?,
    }
    .client()?;
    let e = quinn::Endpoint::client("127.0.0.1:0".parse()?)?;
    let start = std::time::Instant::now();
    let c = e
        .connect_with(config, "127.0.0.1:443".parse()?, "vpn.vipee.network")?
        .await?;
    let (ip, m) = vtp::negotiate(&c, None).await?;
    println!("Session {:?}", start.elapsed());
    let start = std::time::Instant::now();
    for _ in 0..1000 {
        let mut p = vec![
            0x45, 0, 0, 28, 0, 0, 64, 0, 64, 1, 0, 0, 10, 77, 0, ip[3], 10, 77, 0, 1, 8, 0, 247,
            255, 0, 0, 0, 0,
        ];
        let sum = p[..20]
            .chunks_exact(2)
            .map(|s| u16::from_be_bytes([s[0], s[1]]))
            .sum::<u16>();
        p[10..12].copy_from_slice(&(!sum).to_be_bytes());
        c.send_datagram(p.into())?;
        let d = tokio::time::timeout(Duration::from_secs(3), c.read_datagram()).await??;
        assert!(
            vtp::valid(&d, ip, false, m)
                && d.len() == 28
                && d[20] == 0
                && d[12..16] == [10, 77, 0, 1]
        );
    }
    println!("Mean RTT {:?}", start.elapsed() / 1000);
    println!("ICMP echo reply to {ip:?}, MTU {m}");
    Ok(())
}
