// SPDX-License-Identifier: GPL-2.0-only
// Dedicated NekoDrop sharing window: a roomy device grid, file staging and
// current receiving policy. Keep the compatibility setting/module IDs.
use super::*;

const HEAD: f32 = 44.;
const SECTION: f32 = 46.;
const FOOT: f32 = 100.;
const PAD: f32 = 20.;
const CAPTION: f32 = 42.;

#[derive(Clone, Copy)]
struct SharingLayout {
    body_y: f32,
    body_w: f32,
    body_h: f32,
    footer_y: f32,
}
impl SharingLayout {
    fn new(width: f32, height: f32) -> Self {
        let body_y = HEAD + SECTION;
        let footer_y = (height - FOOT).max(body_y);
        Self {
            body_y,
            body_w: (width - 2. * PAD).max(0.),
            body_h: (footer_y - body_y - 10.).max(0.),
            footer_y,
        }
    }
}

/// Window entity of the Finder window. The peer body is drawn by the shared
/// radar view (`Ui::nearby`) through a headless `Ui` clone: gpui offers no way
/// to build a `Context<Ui>` outside the entity, so the clone is only ever
/// reached through `Entity::update`.
pub struct Finder {
    ui: Entity<Ui>,
    parent: Ui,
    live: Option<live::Live>,
    _sync: Subscription,
}

/// Opens the Finder window (FinderWindow.xaml.cs:41 opens it from the settings
/// toggle). The caller owns that toggle; this only needs the calling panel so
/// the new window shares its state channel and can open settings back.
pub fn open(parent: &Ui, cx: &mut App) {
    if let Some(existing) = cx
        .windows()
        .iter()
        .filter_map(|h| h.downcast::<Finder>())
        .next()
    {
        let _ = existing.update(cx, |s, w, cx|{
            if parent.links_ui.open(){
                s.ui.update(cx,|ui,cx|{ui.links_ui=parent.links_ui.clone();cx.notify()});
            }
            w.activate_window()
        });
        return;
    }
    let mut state = parent.clone();
    // Per-window state: the clone gets its own scroll handles, animation scene
    // and popups, exactly like `Ui::open_tab` does for a second panel.
    state.page = Page::Send;
    state.prefs = Default::default();
    state.wlan = Default::default();
    state.scroll = ScrollHandle::new();
    state.peers = ScrollHandle::new();
    state.glide = Default::default();
    state.peer_glide = Default::default();
    state.scene = Default::default();
    state.plugin_peer = None;
    state.gaze = Default::default();
    state.quick_popup = None;
    state.mode = 2;
    let owner = parent.clone();
    let (target, scale, _) = placement::target(760., 520., false);
    let bounds = Bounds::new(
        point(
            px(target.left as f32 / scale),
            px(target.top as f32 / scale),
        ),
        size(
            px(target.width() as f32 / scale),
            px(target.height() as f32 / scale),
        ),
    );
    let title = nekodrop_core::l10n::L::t("send.title");
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            kind: WindowKind::Normal,
            is_resizable: true,
            is_minimizable: true,
            window_min_size: Some(size(px(560.), px(380.))),
            ..Default::default()
        },
        move |win, cx| {
            placement::place(win, target);
            #[cfg(windows)]
            touch::install(placement::handle(win));
            win.set_window_title(&title);
            let ui = cx.new(|cx| {
                state.watch(cx);
                state
            });
            cx.new(|cx| Finder::new(ui, owner, cx))
        },
    ).detach();
}

pub fn is_open(cx: &App) -> bool {
    cx.windows()
        .iter()
        .filter_map(|h| h.downcast::<Finder>())
        .next()
        .is_some()
}

pub fn close(cx: &mut App) {
    if let Some(h) = cx
        .windows()
        .iter()
        .filter_map(|h| h.downcast::<Finder>())
        .next()
    {
        let _ = h.update(cx, |_, w, _| w.remove_window());
    }
}

impl Finder {
    fn new(ui: Entity<Ui>, parent: Ui, cx: &mut Context<Self>) -> Self {
        let live = ui.read(cx).live.clone();
        let sync = cx.observe(
            &ui,
            |_: &mut Finder, _: Entity<Ui>, cx: &mut Context<Finder>| cx.notify(),
        );
        cx.on_release(|s: &mut Finder, _| {
            if let Some(l) = &s.live {
                l.send(live::Action::Clear)
            }
        })
        .detach();
        Finder {
            ui,
            parent,
            live,
            _sync: sync,
        }
    }
    fn dispatch(&self, a: live::Action) {
        if let Some(l) = &self.live {
            l.send(a)
        }
    }
}

impl Render for Finder {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::LABEL_INDEX.with(|n| n.set(0));
        let size = w.viewport_size();
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        let layout = SharingLayout::new(width, height);
        let (staged, devices, receive, receiving) = {
            let ui = self.ui.read(cx);
            let enabled = !ui.offline && ui.options.first() != Some(&false);
            let receiving = enabled && ui.state.version > 0 && ui.state.airdrop_issue.is_none();
            let receive = if !enabled {
                L::t("recv.off")
            } else if ui.state.version == 0 {
                L::t("status.starting")
            } else if ui.state.airdrop_issue.is_some() {
                L::t("pill.airPaused")
            } else if ui.options.get(10) == Some(&true) && ui.state.apple_present && ui.contacts {
                L::t("aid.contacts")
            } else {
                L::t("recv.everyone")
            };
            (ui.state.files.len(), ui.state.devices.len(), receive, receiving)
        };

        let mut root = div()
            .on_key_down(accessibility::dialog_tab)
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(material::background(w, cx))
            .font_family(ui_face())
            .on_drop(cx.listener(|s: &mut Finder, e: &ExternalPaths, _, cx| {
                let files = Ui::paths(e);
                if !files.is_empty() {
                    s.ui.update(cx, |ui, _| ui.stage_files(files));
                }
            }));
        // Use Windows-style caption controls instead of macOS traffic lights.
        root = root
            .child(at(0., 0., width - 3. * CAPTION, HEAD).window_control_area(WindowControlArea::Drag))
            .child(radar::brand(24., HEAD / 2.))
            .child(strong(txt(48., HEAD / 2., width - 3. * CAPTION - 54., "NekoDrop · AirDrop", 14., INK)))
            .child(at(0., HEAD, width, 1.).bg(rgb(EDGE)));
        for (i, glyph, caption) in [
            (0, "\u{e921}", L::t("finder.minimize")),
            (1, "\u{e922}", L::t("finder.zoom")),
            (2, "\u{e8bb}", L::t("send.close")),
        ] {
            root = root.child(click(
                at(width - (3 - i) as f32 * CAPTION, 0., CAPTION, HEAD)
                    .hover(|s| s.bg(rgb(TINT)))
                    .child(icon(CAPTION / 2., HEAD / 2., glyph, 12., SUB)),
                96000 + i,
                cx,
                move |s, w, _cx| match i {
                    0 => w.minimize_window(),
                    1 => w.zoom_window(),
                    _ => {
                        s.dispatch(live::Action::Clear);
                        w.remove_window()
                    }
                },
            ).aria_label(caption));
        }

        root = root
            .child(at(PAD, HEAD + 4., layout.body_w, SECTION - 4.)
                .flex().items_center().gap(px(10.))
                .child(label(L::t("main.nearby"), 19., INK).font_weight(FontWeight::SEMIBOLD))
                .child(div().px(px(8.)).py(px(2.)).rounded_full().bg(rgb(TINT))
                    .child(numeric(label(devices.to_string(), 12., TEAL)))));

        // Keep the existing send/receive, peer options and drop handlers.
        // Force grid mode only on this window, not in the user's main panel.
        let grid = self.ui.update(cx, |ui, ui_cx| {
            ui.mode = 2;
            let grid = ui.nearby(at(0., 0., layout.body_w, layout.body_h),
                layout.body_w, layout.body_h, 0., w, ui_cx);
            let grid = ui.peer_options(grid, layout.body_w, layout.body_h, ui_cx);
            ui.links_overlay(grid, layout.body_w, layout.body_h, ui_cx)
        });
        root = root.child(at(PAD, layout.body_y, layout.body_w, layout.body_h)
            .overflow_hidden().child(grid));

        // One persistent staging strip: add/drop/paste, count and clear.
        let tray_y = layout.footer_y;
        let add_w = 116.;
        let paste_w = 68.;
        let clear_w = 66.;
        let add_x = width - PAD - add_w - 12.;
        let paste_x = add_x - paste_w - 6.;
        let clear_x = paste_x - clear_w - 6.;
        let text_w = (clear_x - PAD - 48.).max(1.);
        let first = if staged == 0 { L::t("main.dropTitle") } else { L::t("main.files") };
        let second = if staged == 0 { L::t("main.dropTarget") } else { L::f("main.count", &[&staged]) };
        root = root
            .child(panel(PAD, tray_y, layout.body_w, 55., 12., CARD)
                .drag_over::<ExternalPaths>(|s, _, _, _| s.bg(rgb(TINT)).border_color(rgb(TEAL))))
            .child(parts::halo(Part::Avatar, PAD + 26., tray_y + 27., 17., TINT))
            .child(icon(PAD + 26., tray_y + 27., "\u{e7c3}", 17., TEAL))
            .child(strong(txt(PAD + 48., tray_y + 19., text_w, first, 13., INK)))
            .child(numeric(txt(PAD + 48., tray_y + 38., text_w, second, 11., SUB)))
            .child(click(button(add_x, tray_y + 12., add_w, 31., L::t("main.addShort"), true),
                96010, cx, |s, _, cx| s.ui.update(cx, |ui, _| ui.pick(None))))
            .child(click(button(paste_x, tray_y + 12., paste_w, 31., L::t("main.paste"), false),
                96013, cx, |s, _, cx| s.ui.update(cx, |ui, _| ui.stage_clipboard())));
        if staged > 0 {
            root = root.child(click(
                button(clear_x, tray_y + 12., clear_w, 31., L::t("main.clear"), false),
                96011, cx, |s, _, _| s.dispatch(live::Action::Clear),
            ));
        }

        // Read-only policy indication; no automatic change to receiving settings.
        let status = format!("{} · {}", L::t("recv.title"), receive);
        root
            .child(radar::disc(PAD + 6., height - 23., 4., if receiving { TEAL } else { SUB }))
            .child(txt(PAD + 18., height - 23., width - 2. * PAD - 118., status, 12., SUB))
            .child(click(
                button(width - PAD - 94., height - 38., 94., 30., L::t("main.settings"), false),
                96012, cx, |s, _, cx| s.parent.open(Settings, cx),
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn sharing_grid_and_tray_fit_minimum_and_wide_windows() {
        for (width, height) in [(560., 380.), (760., 520.), (1280., 720.)] {
            let layout = SharingLayout::new(width, height);
            assert!(layout.body_w >= 520.);
            assert!(layout.body_h >= 128.);
            assert!(layout.body_y + layout.body_h < layout.footer_y);
            assert!(layout.footer_y + 55. < height - 38.);
        }
    }
}
