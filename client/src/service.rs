use anyhow::{ensure, Result};
use std::{
    fs::{read, write},
    net::Ipv4Addr,
    process::Command,
    sync::{
        atomic::{AtomicU64, Ordering::Relaxed},
        Arc,
    },
    time::{Duration, Instant},
};
use windows_service::{
    service::*,
    service_control_handler::{self, ServiceControlHandlerResult as Response},
};
const NAME: &str = "VipeeVPN";
windows_service::define_windows_service!(entry, main_service);
pub fn dispatch() -> Result<()> {
    windows_service::service_dispatcher::start(NAME, entry)?;
    Ok(())
}
fn main_service(_: Vec<std::ffi::OsString>) {
    let _ = start();
}
fn start() -> Result<()> {
    std::env::set_current_dir(std::env::current_exe()?.parent().unwrap())?;
    let (stop, mut signal) = tokio::sync::watch::channel(false);
    let h = service_control_handler::register(NAME, move |e| match e {
        ServiceControl::Stop => {
            let _ = stop.send(true);
            Response::NoError
        }
        ServiceControl::Interrogate => Response::NoError,
        _ => Response::NotImplemented,
    })?;
    let status = |current_state, code| {
        h.set_service_status(ServiceStatus {
            service_type: ServiceType::OWN_PROCESS,
            current_state,
            controls_accepted: if current_state == ServiceState::Running {
                ServiceControlAccept::STOP
            } else {
                ServiceControlAccept::empty()
            },
            exit_code: ServiceExitCode::Win32(code),
            checkpoint: 0,
            wait_hint: Duration::default(),
            process_id: None,
        })
    };
    status(ServiceState::Running, 0)?;
    let _ = write("status", "Connecting");
    let result = tokio::runtime::Runtime::new()?.block_on(async {
        tokio::select! {_=signal.changed()=>Ok(()),r=run()=>r}
    });
    let _ = write(
        "status",
        if result.is_err() {
            "Error"
        } else {
            "Disconnected"
        },
    );
    status(ServiceState::Stopped, if result.is_err() { 1 } else { 0 })?;
    result
}
#[derive(serde::Deserialize)]
struct Config {
    hostname: String,
    port: u16,
    kill_switch: bool,
    reconnect: bool,
}
fn network(args: &[String]) -> Result<()> {
    ensure!(
        Command::new(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-File", "network.ps1"])
            .args(args)
            .status()?
            .success(),
        "network configuration failed"
    );
    Ok(())
}
struct Cleanup;
impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = network(&["Down".into()]);
    }
}
struct Ring(Arc<wintun::Session>);
impl Drop for Ring {
    fn drop(&mut self) {
        let _ = self.0.shutdown();
    }
}
async fn run() -> Result<()> {
    let cfg: Config = toml::from_str(&std::fs::read_to_string("client.toml")?)?;
    let remote = tokio::net::lookup_host((cfg.hostname.as_str(), cfg.port))
        .await?
        .find(|x| x.is_ipv4())
        .ok_or_else(|| anyhow::anyhow!("no IPv4"))?;
    let config = vtp::Identity {
        ca: read("ca.der")?,
        cert: read("client.der")?,
        key: read("client-key.der")?,
    }
    .client()?;
    let mut endpoint = quinn::Endpoint::client("0.0.0.0:0".parse()?)?;
    endpoint.set_default_client_config(config);
    let _cleanup = Cleanup;
    network(&[
        "Pin".into(),
        remote.ip().to_string(),
        (cfg.kill_switch as u8).to_string(),
    ])?;
    loop {
        let _ = write("status", "Connecting");
        let result = async {
            let c = endpoint.connect(remote, &cfg.hostname)?.await?;
            let (ip, m) = vtp::negotiate(&c, None).await?;
            let dll = std::env::current_exe()?.with_file_name("wintun.dll");
            let api = unsafe { wintun::load_from_path(dll)? };
            let a = wintun::Adapter::create(&api, NAME, NAME, None)?;
            let ring = Ring(Arc::new(a.start_session(4194304)?));
            network(&[
                "Up".into(),
                a.get_adapter_index()?.to_string(),
                Ipv4Addr::from(ip).to_string(),
                m.to_string(),
            ])?;
            pump(c, ring, ip, m).await
        }
        .await;
        if !cfg.reconnect {
            return result;
        }
        let _ = write("status", "Retrying");
        tokio::time::sleep(Duration::from_secs(3)).await;
    }
}
async fn pump(c: quinn::Connection, ring: Ring, ip: [u8; 4], m: u16) -> Result<()> {
    let start = Instant::now();
    let up = Arc::new(AtomicU64::new(0));
    let mut down = 0u64;
    let (tx, reader, count) = (c.clone(), ring.0.clone(), up.clone());
    let mut job = tokio::task::spawn_blocking(move || {
        while let Ok(packet) = reader.receive_blocking() {
            let p = packet.bytes();
            if vtp::valid(p, ip, true, m) && tx.send_datagram(p.to_vec().into()).is_ok() {
                count.fetch_add(p.len() as u64, Relaxed);
            }
        }
    });
    let mut timer = tokio::time::interval(Duration::from_secs(1));
    loop {
        tokio::select! {
        _= &mut job=>anyhow::bail!("adapter closed"),
        _=timer.tick()=>{let _=write("status",format!("Connected {} {} {} {} {}",c.remote_address().ip(),start.elapsed().as_secs(),up.load(Relaxed),down,c.rtt().as_millis()));}
        d=c.read_datagram()=>{
        let p=d?;
        if vtp::valid(&p,ip,false,m){
        if let Ok(mut slot)=ring.0.allocate_send_packet(p.len() as u16){
        slot.bytes_mut().copy_from_slice(&p);
        ring.0.send_packet(slot);
        down+=p.len() as u64;
        }
        }
        }
        }
    }
}
