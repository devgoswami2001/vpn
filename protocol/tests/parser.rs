#[test]
fn malformed_corpus() {
    let mut x = 1234567u32;
    let mut p = [0u8; 1500];
    for i in 0..50000 {
        let len = i % 1501;
        for v in &mut p[..len] {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            *v = x as u8;
        }
        if i % 2 == 0 {
            p[0] = 69;
            p[2..4].copy_from_slice(&(len as u16).to_be_bytes());
            p[6] = 0;
            p[7] = 0;
        }
        let ip = p[12..16].try_into().unwrap();
        if vtp::valid(&p[..len], ip, true, 1150) {
            assert!((20..=1150).contains(&len));
            p[10] ^= 1;
            assert!(!vtp::valid(&p[..len], ip, true, 1150));
        }
    }
}
