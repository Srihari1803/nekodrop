// SPDX-License-Identifier: GPL-2.0-only
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod server;

use eframe::egui::{self, Color32, RichText};
use qrcode::{types::Color, QrCode};
use server::{Event, SharedFile};
use std::{net::Ipv4Addr, path::PathBuf, time::{Duration, Instant}};

const INK: Color32 = Color32::from_rgb(230, 240, 252);
const MUTED: Color32 = Color32::from_rgb(163, 183, 206);
const SKY: Color32 = Color32::from_rgb(145, 207, 255);
const PANEL: Color32 = Color32::from_rgb(25, 40, 60);
const WARN: Color32 = Color32::from_rgb(253, 215, 152);

fn main() -> eframe::Result<()> {
    eframe::run_native("Luft Drop", eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 770.0]).with_min_inner_size([680.0, 600.0]),
        ..Default::default()
    }, Box::new(|cc| Ok(Box::new(LuftApp::new(cc)))))
}

struct LuftApp {
    addresses: Vec<Ipv4Addr>,
    selected: Option<Ipv4Addr>,
    files: Vec<SharedFile>,
    receive_dir: Option<PathBuf>,
    receiving: bool,
    acknowledged: bool,
    session: Option<server::Handle>,
    qr: Option<QrCode>,
    started: Option<Instant>,
    activity: Vec<String>,
    message: String,
}

impl LuftApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = Color32::from_rgb(14, 25, 40);
        visuals.window_fill = PANEL;
        visuals.override_text_color = Some(INK);
        visuals.selection.bg_fill = Color32::from_rgb(41, 106, 154);
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(40, 62, 86);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(54, 91, 123);
        cc.egui_ctx.set_visuals(visuals);
        let mut style = (*cc.egui_ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(12.0, 10.0);
        style.spacing.button_padding = egui::vec2(13.0, 9.0);
        cc.egui_ctx.set_style(style);
        let addresses = server::private_addresses();
        let selected = addresses.first().copied();
        Self {
            addresses, selected, files: Vec::new(), receive_dir: None,
            receiving: false, acknowledged: false, session: None,
            qr: None, started: None, activity: Vec::new(), message: String::new(),
        }
    }

    fn add_files(&mut self, paths: Vec<PathBuf>) {
        for path in paths {
            if self.files.len() >= 128 {
                self.message = "At most 128 shared files per session.".into();
                break;
            }
            match SharedFile::from_path(&path) {
                Ok(file) if !self.files.iter().any(|f| f.path == file.path) => self.files.push(file),
                Ok(_) => {}
                Err(err) => self.message = format!("Could not add file: {err}"),
            }
        }
    }

    fn stop(&mut self, reason: &str) {
        self.session.take();
        self.qr = None;
        self.started = None;
        self.acknowledged = false;
        self.message = reason.into();
    }

    fn start(&mut self) {
        let Some(address) = self.selected else { return };
        let dir = if self.receiving { self.receive_dir.clone() } else { None };
        match server::start(address, self.files.clone(), dir) {
            Ok(session) => {
                self.qr = QrCode::new(session.url.as_bytes()).ok();
                self.session = Some(session);
                self.started = Some(Instant::now());
                self.activity.clear();
                self.message.clear();
            }
            Err(err) => self.message = format!("Could not start sharing: {err}"),
        }
    }

    fn refresh_addresses(&mut self) {
        let addresses = server::private_addresses();
        if !self.selected.is_some_and(|ip| addresses.contains(&ip)) {
            self.selected = addresses.first().copied();
        }
        self.addresses = addresses;
    }

    fn update_events(&mut self) {
        let mut closed = None;
        if let Some(session) = self.session.as_ref() {
            for event in session.events.try_iter() {
                match event {
                    Event::Activity(msg) => {
                        self.activity.insert(0, msg);
                        self.activity.truncate(20);
                    }
                    Event::Closed(msg) => closed = Some(msg),
                }
            }
        }
        if let Some(reason) = closed { self.stop(&reason); }
    }

    fn file_panel(&mut self, ui: &mut egui::Ui, active: bool) {
        ui.heading("Send from this PC");
        ui.label(RichText::new("Choose only the files you want to share.").color(MUTED));
        if ui.add_enabled(!active, egui::Button::new("＋  Add files")).clicked() {
            if let Some(paths) = rfd::FileDialog::new().pick_files() { self.add_files(paths); }
        }
        if self.files.is_empty() {
            ui.label(RichText::new("Drag files here, or use Add files.").color(MUTED));
        } else {
            let mut remove = None;
            egui::ScrollArea::vertical().id_salt("shared-files").max_height(160.0).show(ui, |ui| {
                for (i, file) in self.files.iter().enumerate() {
                    ui.horizontal(|ui| {
                        if ui.add_enabled(!active, egui::Button::new("Remove")).clicked() { remove = Some(i); }
                        ui.vertical(|ui| {
                            ui.label(&file.name);
                            ui.label(RichText::new(file_size(file.bytes)).small().color(MUTED));
                        });
                    });
                    ui.separator();
                }
            });
            if let Some(i) = remove { self.files.remove(i); }
        }
        ui.add_space(12.0);
        ui.heading("Receive on this PC");
        ui.add_enabled(!active, egui::Checkbox::new(&mut self.receiving, "Allow uploads for this session"));
        if self.receiving {
            if ui.add_enabled(!active, egui::Button::new("Choose destination folder")).clicked() {
                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                    self.receive_dir = Some(dir);
                }
            }
            if let Some(dir) = self.receive_dir.as_ref() {
                ui.label(RichText::new(dir.display().to_string()).color(SKY));
            } else {
                ui.label(RichText::new("No destination folder selected.").color(WARN));
            }
            ui.label(RichText::new("512 MiB per file • 2 GiB per session • Never opens received files automatically.").small().color(MUTED));
        }
    }

    fn connection_panel(&mut self, ui: &mut egui::Ui, active: bool) {
        ui.heading("Local sharing session");
        ui.label(RichText::new(if active { "●  Sharing is active" } else { "○  Sharing is stopped" })
            .strong().color(if active { SKY } else { MUTED }));
        if active {
            if let Some(session) = self.session.as_ref() {
                if let Some(qr) = self.qr.as_ref() {
                    draw_qr(ui, qr);
                }
                ui.label("Scan with your phone camera or open this link in a browser.");
                ui.label(RichText::new(&session.url).color(SKY).small()).on_hover_text("This URL grants access to the session. Keep it private.");
                if ui.button("Copy private link").clicked() { ui.ctx().copy_text(session.url.clone()); }
            }
            if let Some(started) = self.started {
                let left = (server::SESSION_MINUTES * 60).saturating_sub(started.elapsed().as_secs());
                ui.label(RichText::new(format!("Expires in {:02}:{:02}", left / 60, left % 60)).color(MUTED));
            }
            if ui.button(RichText::new("Stop sharing").color(WARN)).clicked() {
                self.stop("Session stopped. The previous link is no longer valid.");
            }
        } else {
            ui.label(RichText::new("Pick the IP belonging to your current Wi-Fi or Ethernet network.").color(MUTED));
            egui::ComboBox::from_id_salt("lan-address")
                .selected_text(self.selected.map(|p| p.to_string()).unwrap_or_else(|| "No private network found".into()))
                .show_ui(ui, |ui| {
                    for ip in &self.addresses {
                        ui.selectable_value(&mut self.selected, Some(*ip), ip.to_string());
                    }
                });
            if ui.button("Refresh network addresses").clicked() { self.refresh_addresses(); }
            ui.add_space(6.0);
            ui.label(RichText::new("Transfers use local HTTP and are not encrypted. Anyone with the link can access the selected files while sharing is active.").color(WARN));
            ui.checkbox(&mut self.acknowledged, "I trust this private network and will keep the link private.");
            let ready = self.acknowledged && self.selected.is_some()
                && (!self.files.is_empty() || self.receiving)
                && (!self.receiving || self.receive_dir.is_some());
            if ui.add_enabled(ready, egui::Button::new(RichText::new("Start sharing").strong().color(SKY))).clicked() { self.start(); }
            ui.label(RichText::new("Sessions expire after 15 minutes. A Windows firewall prompt may appear; use only your trusted private network.").small().color(MUTED));
        }
    }
}

impl eframe::App for LuftApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.update_events();
        let active = self.session.is_some();
        if !active {
            let dropped: Vec<_> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
            if !dropped.is_empty() { self.add_files(dropped); }
        }
        ctx.request_repaint_after(Duration::from_millis(250));
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("◈").size(38.0).color(SKY));
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Luft Drop").size(32.0).strong());
                        ui.label(RichText::new("Share files across your local network").color(MUTED));
                    });
                });
                ui.add_space(12.0);
                ui.columns(2, |cols| {
                    egui::Frame::group(cols[0].style()).fill(PANEL).show(&mut cols[0], |ui| {
                        ui.set_width(ui.available_width());
                        self.file_panel(ui, active);
                    });
                    egui::Frame::group(cols[1].style()).fill(PANEL).show(&mut cols[1], |ui| {
                        ui.set_width(ui.available_width());
                        self.connection_panel(ui, active);
                    });
                });
                if !self.message.is_empty() {
                    ui.label(RichText::new(&self.message).color(WARN));
                }
                if !self.activity.is_empty() {
                    ui.add_space(8.0);
                    ui.heading("This session");
                    for item in &self.activity { ui.label(item); }
                }
                ui.add_space(8.0);
                ui.separator();
                ui.label(RichText::new("Driverless edition • No cloud accounts • No native AirDrop integration").small().color(MUTED));
            });
        });
    }
}

fn file_size(bytes: u64) -> String {
    if bytes < 1024 { format!("{bytes} B") }
    else if bytes < 1024 * 1024 { format!("{:.1} KiB", bytes as f64 / 1024.0) }
    else { format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0)) }
}

fn draw_qr(ui: &mut egui::Ui, qr: &QrCode) {
    let count = qr.width();
    let side = (ui.available_width().min(206.0) / (count + 8) as f32).floor().max(1.0);
    let extent = side * (count + 8) as f32;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(extent, extent), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::WHITE);
    for y in 0..count {
        for x in 0..count {
            if qr[(x, y)] == Color::Dark {
                let corner = rect.min + egui::vec2((x + 4) as f32 * side, (y + 4) as f32 * side);
                painter.rect_filled(egui::Rect::from_min_size(corner, egui::vec2(side, side)), 0.0, Color32::BLACK);
            }
        }
    }
}
