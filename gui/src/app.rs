use eframe::egui::{self, Color32, RichText};
use std::{
    fs,
    os::windows::process::CommandExt,
    process::Command,
    time::{Duration, Instant},
};
fn sc(args: &[&str]) -> bool {
    Command::new(r"C:\Windows\System32\sc.exe")
        .creation_flags(0x08000000)
        .args(args)
        .status()
        .is_ok_and(|s| s.success())
}
#[derive(Default)]
struct Panel {
    last: Option<Instant>,
    raw: String,
    up: u64,
    down: u64,
    speed: String,
    error: String,
    auto: bool,
}
impl eframe::App for Panel {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_secs(1));
        let now = Instant::now();
        if self.last.is_none_or(|t| t.elapsed().as_secs() > 0) {
            self.raw = fs::read_to_string("status").unwrap_or_else(|_| "Disconnected".into());
            let fields: Vec<_> = self.raw.split_whitespace().collect();
            let num = |i: usize| {
                fields
                    .get(i)
                    .and_then(|s| s.parse::<u64>().ok())
                    .unwrap_or_default()
            };
            let sec = self.last.map_or(1., |t| t.elapsed().as_secs_f64());
            self.speed = format!(
                "Up {:.1} KB/s       Down {:.1} KB/s",
                num(3).saturating_sub(self.up) as f64 / 1000. / sec,
                num(4).saturating_sub(self.down) as f64 / 1000. / sec
            );
            self.up = num(3);
            self.down = num(4);
            self.last = Some(now);
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(20.);
            ui.vertical_centered(|ui| {
                let f: Vec<_> = self.raw.split_whitespace().collect();
                let state = f.first().copied().unwrap_or("Connecting");
                let active = matches!(state, "Connecting" | "Connected" | "Retrying");
                let accent = Color32::from_rgb(76, 222, 189);
                ui.heading("VipeeVPN");
                ui.label("vpn.vipee.network");
                ui.add_space(28.);
                ui.label(
                    RichText::new(state)
                        .size(19.)
                        .color(if state == "Connected" {
                            accent
                        } else {
                            Color32::LIGHT_GRAY
                        }),
                );
                ui.add_space(14.);
                if ui
                    .add_sized(
                        [240., 64.],
                        egui::Button::new(
                            RichText::new(if active { "Disconnect" } else { "Connect" })
                                .size(21.)
                                .color(Color32::BLACK),
                        )
                        .fill(accent)
                        .corner_radius(28.),
                    )
                    .clicked()
                {
                    self.error = if sc(&[if active { "stop" } else { "start" }, "VipeeVPN"]) {
                        String::new()
                    } else {
                        "Service command failed. Check installation and privileges.".into()
                    };
                }
                ui.add_space(20.);
                if f.len() == 6 {
                    ui.label(format!("Gateway {}    {} ms", f[1], f[5]));
                    ui.label(format!(
                        "{} s    {:.2} MB transferred",
                        f[2],
                        (self.up + self.down) as f64 / 1e6
                    ));
                    ui.label(&self.speed);
                }
                ui.add_space(12.);
                ui.separator();
                ui.add_enabled_ui(!active, |ui| {
                    if let Ok(mut config) = fs::read_to_string("client.toml") {
                        for (key, label) in [
                            ("kill_switch", "Kill switch (experimental)"),
                            ("reconnect", "Automatic reconnection"),
                        ] {
                            let mut value = config.contains(&format!("{key} = true"));
                            if ui.checkbox(&mut value, label).changed() {
                                config = config.replace(
                                    &format!("{key} = {}", !value),
                                    &format!("{key} = {value}"),
                                );
                                if fs::write("client.toml", &config).is_err() {
                                    self.error = "Cannot save settings".into();
                                }
                            }
                        }
                    }
                    if ui
                        .checkbox(&mut self.auto, "Start VPN with Windows")
                        .changed()
                        && !sc(&[
                            "config",
                            "VipeeVPN",
                            "start=",
                            if self.auto { "delayed-auto" } else { "demand" },
                        ])
                    {
                        self.auto = !self.auto;
                        self.error = "Cannot change service startup".into();
                    }
                });
                ui.colored_label(Color32::LIGHT_RED, &self.error);
            });
        });
    }
}
pub fn launch() -> eframe::Result {
    std::env::set_current_dir(std::env::current_exe().unwrap().parent().unwrap()).unwrap();
    eframe::run_native(
        "VipeeVPN",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([360., 455.]),
            ..Default::default()
        },
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::<Panel>::default())
        }),
    )
}
