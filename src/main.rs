use eframe::egui;
use egui::{Color32, RichText, Stroke, Vec2};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use sysinfo::{Disks, System};

const BG: Color32 = Color32::from_rgb(8, 9, 11);
const PANEL: Color32 = Color32::from_rgb(17, 18, 21);
const PANEL2: Color32 = Color32::from_rgb(23, 24, 28);
const RED: Color32 = Color32::from_rgb(190, 42, 55);
const RED_HI: Color32 = Color32::from_rgb(224, 59, 72);
const TEXT: Color32 = Color32::from_rgb(242, 239, 235);
const MUTED: Color32 = Color32::from_rgb(145, 143, 143);
const LINE: Color32 = Color32::from_rgb(43, 43, 48);

#[derive(PartialEq, Clone, Copy)]
enum Page {
    Dashboard,
    Optimizer,
    Power,
    Bloatware,
    Guardian,
    Settings,
}

struct Orion {
    sys: System,
    disks: Disks,
    page: Page,
    status: String,
    plans: Vec<(String, String)>,
    selected_plan: String,
    last_refresh: Instant,
    guardian: bool,
    app_count: usize,
    temp_count: usize,
    logo: Option<egui::TextureHandle>,
}

impl Orion {
    fn run(command: &str, args: &[&str]) -> Result<String, String> {
        let output = Command::new(command)
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| e.to_string())?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
        }
    }

    fn refresh(&mut self) {
        self.sys.refresh_all();
        self.disks.refresh();
        self.last_refresh = Instant::now();
    }

    fn load_plans(&mut self) {
        self.plans.clear();
        if let Ok(s) = Self::run("powercfg", &["/list"]) {
            for line in s.lines() {
                if let Some(start) = line.find("Power Scheme GUID:") {
                    let rest = &line[start + 18..];
                    if let Some((guid, name)) = rest.split_once('(') {
                        let name = name.split(')').next().unwrap_or("").trim().to_string();
                        let guid = guid.trim().to_string();
                        if !guid.is_empty() && !name.is_empty() {
                            self.plans.push((name, guid));
                        }
                    }
                }
            }
        }
        if let Ok(s) = Self::run("powercfg", &["/getactivescheme"]) {
            self.selected_plan = s
                .split_whitespace()
                .find(|x| x.len() == 36 && x.contains('-'))
                .unwrap_or("")
                .to_string();
        }
    }

    fn action(&mut self, label: &str, command: &str, args: &[&str]) {
        self.status = match Self::run(command, args) {
            Ok(out) => {
                if out.is_empty() {
                    format!("{label}: completed successfully.")
                } else {
                    format!("{label}: {out}")
                }
            }
            Err(e) => format!("{label} failed: {e}"),
        };
    }

    fn card(ui: &mut egui::Ui, title: &str, value: String, detail: &str) {
        egui::Frame::none()
            .fill(PANEL)
            .stroke(Stroke::new(1.0, LINE))
            .rounding(egui::Rounding::same(12.0))
            .inner_margin(16.0)
            .show(ui, |ui| {
                ui.label(
                    RichText::new(title.to_uppercase())
                        .size(10.0)
                        .color(MUTED)
                        .strong(),
                );
                ui.add_space(7.0);
                ui.label(RichText::new(value).size(25.0).color(TEXT).strong());
                ui.label(RichText::new(detail).size(11.0).color(MUTED));
            });
    }

    fn section(ui: &mut egui::Ui, title: &str, subtitle: &str) {
        ui.label(RichText::new(title).size(25.0).color(TEXT).strong());
        ui.label(RichText::new(subtitle).size(12.0).color(MUTED));
        ui.add_space(17.0);
    }

    fn button(ui: &mut egui::Ui, label: &str) -> bool {
        ui.add_sized(
            [ui.available_width(), 38.0],
            egui::Button::new(RichText::new(label).color(TEXT).strong())
                .fill(RED)
                .stroke(Stroke::NONE)
                .rounding(egui::Rounding::same(8.0)),
        )
        .clicked()
    }

    fn nav_button(ui: &mut egui::Ui, label: &str, page: Page, current: Page) -> bool {
        let active = page == current;
        ui.add_sized(
            [ui.available_width(), 40.0],
            egui::Button::new(RichText::new(label).size(13.0).color(if active {
                TEXT
            } else {
                MUTED
            }))
            .fill(if active {
                Color32::from_rgb(48, 24, 29)
            } else {
                PANEL
            })
            .stroke(if active {
                Stroke::new(1.0, RED)
            } else {
                Stroke::NONE
            })
            .rounding(egui::Rounding::same(7.0)),
        )
        .clicked()
    }
}

impl eframe::App for Orion {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.last_refresh.elapsed() > Duration::from_secs(2) {
            self.refresh();
            ctx.request_repaint();
        }

        egui::SidePanel::left("orion_sidebar")
            .exact_width(218.0)
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(11, 12, 14))
                    .inner_margin(16.0)
                    .stroke(Stroke::new(1.0, LINE)),
            )
            .show(ctx, |ui| {
                ui.add_space(8.0);
                if let Some(logo) = &self.logo {
                    ui.image((logo.id(), Vec2::new(176.0, 76.0)));
                } else {
                    ui.label(RichText::new("ORION").size(29.0).strong().color(TEXT));
                    ui.label(
                        RichText::new("OPTIMIZATION FRAMEWORK")
                            .size(9.0)
                            .color(MUTED),
                    );
                }
                ui.add_space(30.0);
                ui.label(RichText::new("WORKSPACE").size(10.0).strong().color(MUTED));
                ui.add_space(9.0);
                for (name, page) in [
                    ("Overview", Page::Dashboard),
                    ("OOF Optimizer", Page::Optimizer),
                    ("Power Plans", Page::Power),
                    ("Bloatware", Page::Bloatware),
                    ("ORION Guardian", Page::Guardian),
                    ("Settings", Page::Settings),
                ] {
                    if Self::nav_button(ui, name, page, self.page) {
                        self.page = page;
                    }
                    ui.add_space(5.0);
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.label(
                        RichText::new("DABAAKE KE MAAR WINDOWS JA")
                            .size(9.0)
                            .color(RED_HI)
                            .strong(),
                    );
                    ui.label(
                        RichText::new("OOF  /  VERSION 0.3.0")
                            .size(10.0)
                            .color(MUTED),
                    );
                });
            });

        egui::CentralPanel::default().frame(egui::Frame::none().fill(BG).inner_margin(25.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new("ORION CONTROL CENTER").size(10.0).color(RED_HI).strong());
                        ui.label(RichText::new(match self.page {
                            Page::Dashboard => "System overview",
                            Page::Optimizer => "OOF Optimizer",
                            Page::Power => "Power management",
                            Page::Bloatware => "Bloatware inventory",
                            Page::Guardian => "ORION Guardian",
                            Page::Settings => "Settings",
                        }).size(27.0).color(TEXT).strong());
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("● LIVE").size(11.0).color(Color32::from_rgb(85, 190, 120)));
                    });
                });
                ui.add_space(20.0);
                match self.page {
                    Page::Dashboard => {
                        let cpu = self.sys.global_cpu_info().cpu_usage();
                        let total = self.sys.total_memory() as f64 / 1_073_741_824.0;
                        let used = self.sys.used_memory() as f64 / 1_073_741_824.0;
                        let mem = if total > 0.0 { used / total * 100.0 } else { 0.0 };
                        let disk = self.disks.list().first();
                        let free = disk.map(|d| d.available_space() as f64 / 1_073_741_824.0).unwrap_or(0.0);
                        let total_disk = disk.map(|d| d.total_space() as f64 / 1_073_741_824.0).unwrap_or(0.0);
                        egui::Grid::new("metrics").num_columns(2).spacing([12.0, 12.0]).show(ui, |ui| {
                            Self::card(ui, "Processor", format!("{cpu:.1}%"), "Current total CPU utilization");
                            Self::card(ui, "Memory", format!("{mem:.1}%"), &format!("{used:.1} / {total:.1} GB used"));
                            ui.end_row();
                            Self::card(ui, "System drive", format!("{free:.1} GB"), &format!("{total_disk:.1} GB total · first detected disk"));
                            Self::card(ui, "Operating system", System::long_os_version().unwrap_or_else(|| "Windows".into()), &System::host_name().unwrap_or_else(|| "PC".into()));
                            ui.end_row();
                        });
                        ui.add_space(22.0);
                        Self::section(ui, "Quick maintenance", "Safe actions. Each action runs only when you request it.");
                        egui::Frame::none().fill(PANEL).rounding(egui::Rounding::same(12.0)).inner_margin(16.0).show(ui, |ui| {
                            ui.label(RichText::new("DNS resolver cache").color(TEXT).strong());
                            ui.label(RichText::new("Refresh Windows' local DNS cache.").color(MUTED).size(12.0));
                            if Self::button(ui, "FLUSH DNS CACHE") {
                                self.action("DNS cache flush", "ipconfig", &["/flushdns"]);
                            }
                        });
                    }
                    Page::Optimizer => {
                        Self::section(ui, "Optimization tools", "Conservative Windows maintenance. No blind registry hacks or service disabling.");
                        egui::Grid::new("optimizer").num_columns(2).spacing([12.0, 12.0]).show(ui, |ui| {
                            egui::Frame::none().fill(PANEL).rounding(egui::Rounding::same(10.0)).inner_margin(15.0).show(ui, |ui| {
                                ui.label(RichText::new("DNS maintenance").strong().color(TEXT));
                                ui.label(RichText::new("Flush the resolver cache.").color(MUTED));
                                if Self::button(ui, "Flush DNS") { self.action("DNS flush", "ipconfig", &["/flushdns"]); }
                            });
                            egui::Frame::none().fill(PANEL).rounding(egui::Rounding::same(10.0)).inner_margin(15.0).show(ui, |ui| {
                                ui.label(RichText::new("System file check").strong().color(TEXT));
                                ui.label(RichText::new("Windows integrity scan. Can take time.").color(MUTED));
                                if Self::button(ui, "Run SFC scan") { self.action("SFC scan", "sfc", &["/scannow"]); }
                            });
                            ui.end_row();
                            egui::Frame::none().fill(PANEL).rounding(egui::Rounding::same(10.0)).inner_margin(15.0).show(ui, |ui| {
                                ui.label(RichText::new("Component store").strong().color(TEXT));
                                ui.label(RichText::new("DISM health check.").color(MUTED));
                                if Self::button(ui, "Check image health") { self.action("DISM check", "DISM", &["/Online", "/Cleanup-Image", "/CheckHealth"]); }
                            });
                            egui::Frame::none().fill(PANEL).rounding(egui::Rounding::same(10.0)).inner_margin(15.0).show(ui, |ui| {
                                ui.label(RichText::new("Restore point").strong().color(TEXT));
                                ui.label(RichText::new("Request a Windows restore point. Requires admin and System Protection.").color(MUTED));
                                if Self::button(ui, "Create restore point") { self.action("Restore point request", "powershell", &["-NoProfile", "-Command", "Checkpoint-Computer -Description 'ORION Restore Point' -RestorePointType MODIFY_SETTINGS"]); }
                            });
                            ui.end_row();
                        });
                    }
                    Page::Power => {
                        Self::section(ui, "Power schemes", "Read installed Windows power plans and activate the selected scheme.");
                        if Self::button(ui, "REFRESH POWER PLANS") { self.load_plans(); }
                        ui.add_space(12.0);
                        let plans = self.plans.clone();
                        for (name, guid) in plans {
                            let active = guid.eq_ignore_ascii_case(&self.selected_plan);
                            egui::Frame::none().fill(if active { Color32::from_rgb(43, 22, 27) } else { PANEL })
                                .stroke(Stroke::new(1.0, if active { RED } else { LINE }))
                                .rounding(egui::Rounding::same(9.0)).inner_margin(14.0).show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.label(RichText::new(&name).color(TEXT).strong());
                                            ui.label(RichText::new(&guid).size(10.0).color(MUTED));
                                        });
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if active {
                                                ui.label(RichText::new("ACTIVE").color(RED_HI).strong());
                                            } else if ui.button("Activate").clicked() {
                                                self.action("Power plan activation", "powercfg", &["/setactive", &guid]);
                                                self.load_plans();
                                            }
                                        });
                                    });
                                });
                            ui.add_space(7.0);
                        }
                        ui.add_space(10.0);
                        if Self::button(ui, "RESTORE DEFAULT POWER SCHEMES") {
                            self.action("Default power schemes", "powercfg", &["-restoredefaultschemes"]);
                            self.load_plans();
                        }
                    }
                    Page::Bloatware => {
                        Self::section(ui, "Installed app inventory", "Read-only inventory. Uninstall is deliberately not automated blindly.");
                        if Self::button(ui, "SCAN MICROSOFT STORE APPS") {
                            match Self::run("powershell", &["-NoProfile", "-Command", "Get-AppxPackage | Select-Object Name,Version | Format-Table -AutoSize | Out-String"]) {
                                Ok(s) => { self.app_count = s.lines().filter(|l| !l.trim().is_empty()).count().saturating_sub(2); self.status = s; }
                                Err(e) => self.status = e,
                            }
                        }
                        ui.add_space(12.0);
                        Self::card(ui, "Inventory entries", self.app_count.to_string(), "Packages found in the latest scan");
                        ui.add_space(12.0);
                        ui.label(RichText::new("Removal policy").color(TEXT).strong());
                        ui.label(RichText::new("System components and dependencies are not bulk-removed. Review individual packages before uninstalling.").color(MUTED));
                    }
                    Page::Guardian => {
                        Self::section(ui, "Background protection", "Guardian controls are session-only in this build; no hidden service is installed.");
                        egui::Frame::none().fill(PANEL).rounding(egui::Rounding::same(12.0)).inner_margin(18.0).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Guardian monitoring").color(TEXT).strong());
                                ui.checkbox(&mut self.guardian, "Enable session monitoring");
                            });
                            ui.label(RichText::new("When enabled, ORION refreshes local telemetry while this window is open. It does not install a startup task.").color(MUTED).size(12.0));
                        });
                    }
                    Page::Settings => {
                        Self::section(ui, "Application settings", "ORION desktop configuration.");
                        Self::card(ui, "Build", "0.3.0".into(), "ORION Optimization Framework");
                        ui.add_space(12.0);
                        Self::card(ui, "Theme", "Vanta Black / Creamy Red".into(), "High-contrast dark interface");
                    }
                }
                ui.add_space(18.0);
                egui::Frame::none().fill(PANEL2).rounding(egui::Rounding::same(8.0)).inner_margin(10.0).show(ui, |ui| {
                    ui.label(RichText::new("ACTIVITY").size(9.0).strong().color(RED_HI));
                    ui.label(RichText::new(&self.status).size(11.0).color(MUTED));
                });
            });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([940.0, 640.0])
            .with_title("ORION — Optimization Framework"),
        ..Default::default()
    };
    eframe::run_native(
        "ORION",
        options,
        Box::new(|cc| {
            let mut app = Orion {
                sys: System::new_all(),
                disks: Disks::new_with_refreshed_list(),
                page: Page::Dashboard,
                status: "ORION is ready.".into(),
                plans: Vec::new(),
                selected_plan: String::new(),
                last_refresh: Instant::now(),
                guardian: false,
                app_count: 0,
                temp_count: 0,
                logo: None,
            };
            let path = std::path::Path::new("logo/orion-logo.png");
            if let Ok(image) = image::open(path) {
                let rgba = image.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let pixels = rgba.into_raw();
                app.logo = Some(cc.egui_ctx.load_texture(
                    "orion-logo",
                    egui::ColorImage::from_rgba_unmultiplied(size, &pixels),
                    egui::TextureOptions::LINEAR,
                ));
            }
            app.refresh();
            app.load_plans();
            Ok(Box::new(app))
        }),
    )
}
