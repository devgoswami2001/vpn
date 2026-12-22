use anyhow::{ensure, Result};
use quinn::{Connection, Endpoint};
use std::{
    collections::HashMap,
    fs::{read, File, OpenOptions},
    io::{Read, Write},
    os::{fd::AsRawFd, unix::fs::OpenOptionsExt},
    process::Command,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::io::unix::AsyncFd;
type Table = Arc<Mutex<HashMap<u8, Option<(Connection, u16)>>>>;
struct Lease(u8, Table);
impl Drop for Lease {
    fn drop(&mut self) {
        self.1.lock().unwrap().remove(&self.0);
    }
}
fn adapter() -> Result<AsyncFd<File>> {
    let f = OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NONBLOCK)
        .open("/dev/net/tun")?;
    let mut req: libc::ifreq = unsafe { std::mem::zeroed() };
    for (dst, b) in req.ifr_name.iter_mut().zip(b"vipee0") {
        *dst = *b as _;
    }
    req.ifr_ifru.ifru_flags = (libc::IFF_TUN | libc::IFF_NO_PI | libc::IFF_TUN_EXCL) as _;
    if unsafe { libc::ioctl(f.as_raw_fd(), libc::TUNSETIFF, &mut req) } < 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    for args in [
        "addr add 10.77.0.1/24 dev vipee0",
        "link set dev vipee0 mtu 1150 up",
    ] {
        ensure!(Command::new("ip")
            .args(args.split_whitespace())
            .status()?
            .success());
    }
    // SAFETY: File owns the descriptor exclusively until deregistration.
    Ok(unsafe { AsyncFd::register(f)? })
}
async fn session(c: Connection, t: Table, f: Arc<AsyncFd<File>>) -> Result<()> {
    let lease = {
        let mut map = t.lock().unwrap();
        let id = (2..255)
            .find(|i| !map.contains_key(i))
            .ok_or_else(|| anyhow::anyhow!("full"))?;
        map.insert(id, None);
        Lease(id, t.clone())
    };
    let (ip, m) = vtp::negotiate(&c, Some(lease.0)).await?;
    t.lock().unwrap().insert(lease.0, Some((c.clone(), m)));
    loop {
        let p = c.read_datagram().await?;
        if vtp::valid(&p, ip, true, m) {
            match f.get_ref().write(&p) {
                Ok(n) => ensure!(n == p.len()),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => continue,
                Err(e) => return Err(e.into()),
            }
        }
    }
}
#[tokio::main]
pub async fn run() -> Result<()> {
    let config = vtp::Identity {
        ca: read("ca.der")?,
        cert: read("server.der")?,
        key: read("server-key.der")?,
    }
    .server()?;
    let s = Endpoint::server(config, "0.0.0.0:443".parse()?)?;
    let f = Arc::new(adapter()?);
    let t: Table = Default::default();
    let permits = Arc::new(tokio::sync::Semaphore::new(32));
    let mut buf = [0; 2048];
    let mut attempts = 0;
    let mut start = std::time::Instant::now();
    loop {
        tokio::select! {
        Some(i)=s.accept()=>{
        if start.elapsed()>=Duration::from_secs(1){attempts=0;start=std::time::Instant::now();}
        if attempts>=64{i.ignore();continue}
        attempts+=1;
        if !i.remote_address_validated(){let _=i.retry();continue}
        let Ok(permit)=permits.clone().try_acquire_owned() else{i.refuse();continue};
        let (f,t)=(f.clone(),t.clone());
        tokio::spawn(async move{
        let _guard=permit;
        if let Ok(Ok(c))=tokio::time::timeout(Duration::from_secs(10),i.into_future()).await{
        if session(c.clone(),t,f).await.is_err(){c.close(1u8.into(),b"");}
        }
        });
        }
        ready=f.readable()=>{
        let Ok(n)=ready?.try_io(|fd|fd.get_ref().read(&mut buf)) else{continue};
        let p=&buf[..n?];
        if p.len()<20{continue}
        let id=p[19];
        if let Some(Some((c,m)))=t.lock().unwrap().get(&id){
        if vtp::valid(p,[10,77,0,id],false,*m){let _=c.send_datagram(p.to_vec().into());}
        }
        }
        }
    }
}
use std::future::IntoFuture;
