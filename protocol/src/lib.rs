mod transport;
pub use transport::*;
pub fn valid(p: &[u8], ip: [u8; 4], up: bool, mtu: u16) -> bool {
    if p.len() < 20
        || p.len() > mtu as usize
        || p[0] != 0x45
        || p[8] == 0
        || p[6] & 0xbf != 0
        || p[7] != 0
        || u16::from_be_bytes([p[2], p[3]]) as usize != p.len()
    {
        return false;
    }
    let offset = if up { 12 } else { 16 };
    p[offset..offset + 4] == ip
        && p[..20]
            .chunks_exact(2)
            .map(|s| u16::from_be_bytes([s[0], s[1]]) as u32)
            .sum::<u32>()
            % 65535
            == 0
}
