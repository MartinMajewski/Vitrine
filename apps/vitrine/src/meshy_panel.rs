//! The Meshy library (029): a floating overlay under the ribbon. Logs in with an API key kept in
//! the Keychain, lists the account's finished models as square cards (paged, newest first) and
//! hands a chosen model to the app, which downloads and opens it like a local file.
use eframe::egui::{
    self, Align2, ColorImage, CornerRadius, Frame, Id, RichText, Sense, SetOpenCommand, Stroke,
    TextureHandle, TextureOptions, vec2,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use vitrine_meshy::{Client, Error, Item, Kind, Page, keychain, merge};
use vitrine_theme::{color, icons, number};

const WIDTH: f32 = 420.0;
const COLUMNS: usize = 3;
/// Thumbnails fetched at the same time.
const MAX_THUMBS: usize = 4;
/// Thumbnails are scaled down to this many pixels per side before upload.
const THUMB_PX: u32 = 256;
const DASHBOARD: &str = "https://www.meshy.ai/settings/api";
const WORKSPACE: &str = "https://www.meshy.ai/workspace";

/// What the app must do for the panel.
pub enum Event {
    /// Download this model and open it.
    Show(Item),
    /// Logged out: downloaded files go too.
    LoggedOut,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Session {
    LoggedOut,
    Verifying,
    LoggedIn,
}

enum Thumb {
    Loading,
    Decoded(ColorImage),
    Ready(TextureHandle),
    Failed,
}

/// A worker's answer. `u64` is the generation it was started in; older answers are dropped.
enum Msg {
    Verified(u64, Result<Arc<Client>, Error>),
    Pages(u64, Vec<(Kind, Result<Page, Error>)>),
    Thumb(u64, String, Option<ColorImage>),
}

pub struct Panel {
    pub session: Session,
    key_input: String,
    /// The key field shows its text (eye toggle).
    show_key: bool,
    pub error: Option<String>,
    client: Option<Arc<Client>>,
    pub items: Vec<Item>,
    /// Per kind: next page (1-based) and whether Meshy may have more.
    cursors: HashMap<Kind, (u32, bool)>,
    loading: bool,
    /// Load more on scroll; off after an error until Refresh.
    auto: bool,
    thumbs: HashMap<String, Thumb>,
    tried_keychain: bool,
    generation: u64,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
}

impl Default for Panel {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self {
            session: Session::LoggedOut,
            key_input: String::new(),
            show_key: false,
            error: None,
            client: None,
            items: Vec::new(),
            cursors: fresh_cursors(),
            loading: false,
            auto: true,
            thumbs: HashMap::new(),
            tried_keychain: false,
            generation: 0,
            tx,
            rx,
        }
    }
}

fn fresh_cursors() -> HashMap<Kind, (u32, bool)> {
    Kind::ALL.iter().map(|k| (*k, (1, true))).collect()
}

impl Panel {
    /// The logged-in client, for downloads.
    pub fn client(&self) -> Option<Arc<Client>> {
        self.client.clone()
    }

    fn more(&self) -> bool {
        self.cursors.values().any(|c| c.1)
    }

    fn reset_list(&mut self) {
        self.generation += 1;
        self.items.clear();
        self.thumbs.clear();
        self.cursors = fresh_cursors();
        self.loading = false;
        self.auto = true;
    }

    fn verify(&mut self, key: String, store: bool) {
        self.session = Session::Verifying;
        self.error = None;
        let (tx, generation) = (self.tx.clone(), self.generation);
        std::thread::spawn(move || {
            let client = Client::new(key.clone());
            let result = client.verify().and_then(|()| {
                if store {
                    keychain::store(&key).map_err(|e| {
                        Error::Network(format!("can't save the key in the Keychain: {e}"))
                    })?;
                }
                Ok(Arc::new(client))
            });
            let _ = tx.send(Msg::Verified(generation, result));
        });
    }

    /// Forgets the session; the caller removes the Keychain entry.
    fn log_out(&mut self, events: &mut Vec<Event>) {
        self.reset_list();
        self.client = None;
        self.session = Session::LoggedOut;
        self.error = None;
        events.push(Event::LoggedOut);
    }

    /// Fetches the next page of every kind that may have more.
    fn load_more(&mut self) {
        let Some(client) = self.client.clone() else {
            return;
        };
        if self.loading || !self.more() {
            return;
        }
        self.loading = true;
        let wanted: Vec<(Kind, u32)> = Kind::ALL
            .iter()
            .filter_map(|k| self.cursors[k].1.then_some((*k, self.cursors[k].0)))
            .collect();
        let (tx, generation) = (self.tx.clone(), self.generation);
        std::thread::spawn(move || {
            let pages = wanted
                .into_iter()
                .map(|(k, n)| (k, client.page(k, n)))
                .collect();
            let _ = tx.send(Msg::Pages(generation, pages));
        });
    }

    /// Applies a worker's answer. Pure state change (no UI), so it is unit-tested.
    fn receive(&mut self, msg: Msg) {
        match msg {
            Msg::Verified(g, result) if g == self.generation => match result {
                Ok(client) => {
                    self.client = Some(client);
                    self.session = Session::LoggedIn;
                    self.key_input.clear();
                }
                Err(e) => {
                    self.session = Session::LoggedOut;
                    self.error = Some(e.to_string());
                }
            },
            Msg::Pages(g, pages) if g == self.generation => {
                self.loading = false;
                for (kind, result) in pages {
                    match result {
                        Ok(page) => {
                            let c = self.cursors.get_mut(&kind).expect("every kind");
                            *c = (c.0 + 1, page.more);
                            merge(&mut self.items, page.items);
                        }
                        Err(Error::Unauthorized) => {
                            // The key was revoked: back to the form, keep what the owner typed.
                            self.reset_list();
                            self.client = None;
                            self.session = Session::LoggedOut;
                            self.error = Some(Error::Unauthorized.to_string());
                            return;
                        }
                        Err(e) => {
                            self.auto = false;
                            self.error = Some(e.to_string());
                        }
                    }
                }
            }
            Msg::Thumb(g, id, image) if g == self.generation => {
                self.thumbs
                    .insert(id, image.map_or(Thumb::Failed, Thumb::Decoded));
            }
            _ => {} // from before a Refresh or Log out
        }
    }

    fn request_thumbs(&mut self, visible: &[&Item]) {
        let in_flight = self
            .thumbs
            .values()
            .filter(|t| matches!(t, Thumb::Loading))
            .count();
        let Some(client) = self.client.clone() else {
            return;
        };
        for (id, url) in thumbs_to_request(visible, &self.thumbs, in_flight) {
            self.thumbs.insert(id.clone(), Thumb::Loading);
            let (tx, generation, client) = (self.tx.clone(), self.generation, client.clone());
            std::thread::spawn(move || {
                let image = client.fetch(&url).ok().and_then(|b| decode_thumb(&b));
                let _ = tx.send(Msg::Thumb(generation, id, image));
            });
        }
    }

    /// Draws the overlay in `area` (the viewport) while `open`. Returns what the app must do.
    pub fn show(&mut self, ctx: &egui::Context, open: &mut bool, area: egui::Rect) -> Vec<Event> {
        let mut events = Vec::new();
        while let Ok(msg) = self.rx.try_recv() {
            self.receive(msg);
        }
        if self.session == Session::Verifying || self.loading || self.has_loading_thumbs() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        if !*open {
            return events;
        }
        if !self.tried_keychain {
            self.tried_keychain = true;
            if let Some(key) = keychain::load() {
                self.verify(key, false);
            }
        }
        let margin = number("space.3");
        let height = (area.height() - 2. * margin).max(200.);
        egui::Area::new(Id::unique("meshy-library"))
            .order(egui::Order::Middle)
            .fixed_pos(area.left_top() + vec2(margin, margin))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(color("core.surface"))
                    .stroke((1.0, color("semantic.border")))
                    .corner_radius(number("radius.lg"))
                    .inner_margin(margin)
                    .show(ui, |ui| {
                        ui.set_width(WIDTH);
                        ui.set_height(height - 2. * margin);
                        self.header(ui, open, &mut events);
                        ui.separator();
                        match self.session {
                            Session::LoggedIn => self.gallery(ui, &mut events),
                            _ => self.login(ui),
                        }
                    });
            });
        events
    }

    fn has_loading_thumbs(&self) -> bool {
        self.thumbs.values().any(|t| matches!(t, Thumb::Loading))
    }

    fn header(&mut self, ui: &mut egui::Ui, open: &mut bool, events: &mut Vec<Event>) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("MESHY LIBRARY")
                    .size(number("typography.size.xs"))
                    .color(color("core.line"))
                    .extra_letter_spacing(1.5),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(icons::X).on_hover_text("Close").clicked() {
                    *open = false;
                }
                if self.session == Session::LoggedIn {
                    if ui.button("Log out").clicked() {
                        keychain::delete();
                        self.log_out(events);
                    }
                    if ui.button("Refresh").clicked() {
                        self.reset_list();
                        self.error = None;
                    }
                }
            });
        });
    }

    fn login(&mut self, ui: &mut egui::Ui) {
        let busy = self.session == Session::Verifying;
        ui.add_space(number("space.3"));
        ui.label("Log in with a Meshy API key. Create one on the Meshy dashboard.");
        ui.add_space(number("space.3"));
        // One row: right-to-left alone would take the panel's whole height.
        let field = ui
            .horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (icon, tip) = if self.show_key {
                        (icons::EYE_SLASH, "Hide the key")
                    } else {
                        (icons::EYE, "Show the key")
                    };
                    if ui.button(icon).on_hover_text(tip).clicked() {
                        self.show_key = !self.show_key;
                    }
                    ui.add_enabled(
                        !busy,
                        egui::TextEdit::singleline(&mut self.key_input)
                            .password(!self.show_key)
                            .hint_text("msy_…")
                            .desired_width(f32::INFINITY),
                    )
                })
                .inner
            })
            .inner;
        field.context_menu(|ui| {
            if ui.button("Paste").clicked() {
                // The focused field receives the system clipboard on the next frame.
                field.request_focus();
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::RequestPaste);
                ui.close();
            }
        });
        let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.horizontal(|ui| {
            let can = !busy && !self.key_input.trim().is_empty();
            if ui.add_enabled(can, egui::Button::new("Log in")).clicked() || (can && enter) {
                let key = self.key_input.trim().to_string();
                self.verify(key, true);
            }
            if ui.button("Open Meshy dashboard").clicked() {
                // eframe is built without its `links` feature, so `ctx.open_url` does nothing.
                let _ = std::process::Command::new("/usr/bin/open")
                    .arg(DASHBOARD)
                    .spawn();
            }
            if busy {
                ui.spinner();
            }
        });
        if let Some(e) = &self.error {
            ui.add_space(number("space.3"));
            ui.label(RichText::new(e).color(color("semantic.danger")));
        }
        ui.add_space(number("space.3"));
        ui.label(
            RichText::new("The key is kept in your macOS Keychain.")
                .size(number("typography.size.xs"))
                .color(color("core.muted")),
        );
    }

    fn gallery(&mut self, ui: &mut egui::Ui, events: &mut Vec<Event>) {
        if let Some(e) = &self.error {
            ui.label(RichText::new(e).color(color("semantic.danger")));
        }
        if self.items.is_empty() && self.auto {
            // First page after login or Refresh.
            self.load_more();
        }
        if self.items.is_empty() {
            ui.add_space(number("space.4"));
            ui.vertical_centered(|ui| {
                if self.loading {
                    ui.spinner();
                } else {
                    // Meshy's API lists only models generated through the API (checked 2026-12-03).
                    ui.label("No models made through the Meshy API yet.");
                    ui.add_space(number("space.3"));
                    ui.label(
                        RichText::new(
                            "Models created on meshy.ai are not visible to API keys. Download \
                             them from meshy.ai and open them with File › Open.",
                        )
                        .color(color("core.muted")),
                    );
                    ui.add_space(number("space.3"));
                    if ui.button("Open meshy.ai").clicked() {
                        let _ = std::process::Command::new("/usr/bin/open")
                            .arg(WORKSPACE)
                            .spawn();
                    }
                }
            });
            return;
        }
        let gap = number("space.3");
        let side = ((WIDTH - gap * (COLUMNS - 1) as f32) / COLUMNS as f32).floor();
        let caption = number("typography.size.xs");
        let mut visible: Vec<usize> = Vec::new();
        let mut at_end = false;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (row, chunk) in self.items.chunks(COLUMNS).enumerate() {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for (col, item) in chunk.iter().enumerate() {
                            let index = row * COLUMNS + col;
                            let (rect, resp) = ui.allocate_exact_size(
                                vec2(side, side + caption * 1.8),
                                Sense::click(),
                            );
                            if ui.is_rect_visible(rect) {
                                visible.push(index);
                                card(
                                    ui,
                                    rect,
                                    side,
                                    item,
                                    self.thumbs.get(&item.id),
                                    resp.hovered(),
                                );
                            }
                            card_menu(&resp, item, events);
                        }
                    });
                    ui.add_space(gap / 2.);
                }
                if self.loading {
                    ui.vertical_centered(|ui| ui.spinner());
                } else if self.more() && self.auto {
                    let r = ui.label(RichText::new("Loading more…").color(color("core.muted")));
                    at_end = ui.is_rect_visible(r.rect);
                }
            });
        if at_end {
            self.load_more();
        }
        // Upload decoded thumbnails of visible cards; fetch the missing ones.
        for &i in &visible {
            let id = &self.items[i].id;
            if let Some(Thumb::Decoded(_)) = self.thumbs.get(id) {
                let Some(Thumb::Decoded(image)) = self.thumbs.remove(id) else {
                    unreachable!()
                };
                let handle =
                    ui.ctx()
                        .load_texture(format!("meshy-{id}"), image, TextureOptions::LINEAR);
                self.thumbs.insert(id.clone(), Thumb::Ready(handle));
            }
        }
        let items: Vec<Item> = visible.iter().map(|&i| self.items[i].clone()).collect();
        let refs: Vec<&Item> = items.iter().collect();
        self.request_thumbs(&refs);
    }
}

/// One square card with its caption below.
fn card(
    ui: &egui::Ui,
    rect: egui::Rect,
    side: f32,
    item: &Item,
    thumb: Option<&Thumb>,
    hovered: bool,
) {
    let painter = ui.painter_at(rect);
    let square = egui::Rect::from_min_size(rect.min, vec2(side, side));
    let radius = CornerRadius::same(number("radius.md") as u8);
    painter.rect_filled(square, radius, color("ramp.graphite.200"));
    match thumb {
        Some(Thumb::Ready(handle)) => {
            egui::Image::new((handle.id(), square.size()))
                .corner_radius(radius)
                .paint_at(ui, square);
        }
        Some(Thumb::Loading | Thumb::Decoded(_)) | None if item.thumbnail_url.is_some() => {
            painter.text(
                square.center(),
                Align2::CENTER_CENTER,
                icons::CLOUD,
                egui::FontId::proportional(number("typography.size.xl")),
                color("core.muted"),
            );
        }
        _ => {
            painter.text(
                square.center(),
                Align2::CENTER_CENTER,
                icons::CUBE,
                egui::FontId::proportional(number("typography.size.xl")),
                color("core.muted"),
            );
        }
    }
    if hovered {
        painter.rect_stroke(
            square,
            radius,
            Stroke::new(2.0, color("core.line")),
            egui::StrokeKind::Inside,
        );
    }
    let size = number("typography.size.xs");
    let galley = painter.layout(
        item.title.clone(),
        egui::FontId::proportional(size),
        color("core.text"),
        f32::INFINITY,
    );
    let text = if galley.size().x > side {
        elide(&painter, &item.title, side, size)
    } else {
        item.title.clone()
    };
    painter.text(
        egui::pos2(square.left(), square.bottom() + size * 0.4),
        Align2::LEFT_TOP,
        text,
        egui::FontId::proportional(size),
        color("core.text"),
    );
}

/// `text` shortened with an ellipsis to fit `width`.
fn elide(painter: &egui::Painter, text: &str, width: f32, size: f32) -> String {
    let fits = |s: &str| {
        painter
            .layout_no_wrap(
                s.into(),
                egui::FontId::proportional(size),
                color("core.text"),
            )
            .size()
            .x
            <= width
    };
    let chars: Vec<char> = text.chars().collect();
    let mut n = chars.len();
    while n > 0
        && !fits(&format!(
            "{}…",
            chars[..n].iter().collect::<String>().trim_end()
        ))
    {
        n -= 1;
    }
    format!("{}…", chars[..n].iter().collect::<String>().trim_end())
}

/// A click (or right-click) on a card opens its menu with "Show in Vitrine".
fn card_menu(resp: &egui::Response, item: &Item, events: &mut Vec<Event>) {
    let resp = resp
        .clone()
        .on_hover_text(format!("{}\n{}", item.title, item.kind.label()));
    egui::Popup::menu(&resp)
        .open_memory((resp.clicked() || resp.secondary_clicked()).then_some(SetOpenCommand::Toggle))
        .show(|ui| {
            let can = item.glb_url.is_some();
            let b = ui.add_enabled(can, egui::Button::new("Show in Vitrine"));
            let b = if can {
                b
            } else {
                b.on_disabled_hover_text("Meshy offers no GLB file for this model.")
            };
            if b.clicked() {
                events.push(Event::Show(item.clone()));
                ui.close();
            }
        });
}

/// Visible cards whose thumbnail should be fetched now: not asked for yet, with a link,
/// at most [`MAX_THUMBS`] in flight.
fn thumbs_to_request(
    visible: &[&Item],
    thumbs: &HashMap<String, Thumb>,
    in_flight: usize,
) -> Vec<(String, String)> {
    visible
        .iter()
        .filter(|i| !thumbs.contains_key(&i.id))
        .filter_map(|i| Some((i.id.clone(), i.thumbnail_url.clone()?)))
        .take(MAX_THUMBS.saturating_sub(in_flight))
        .collect()
}

fn decode_thumb(bytes: &[u8]) -> Option<ColorImage> {
    let img = image::load_from_memory(bytes)
        .ok()?
        .thumbnail(THUMB_PX, THUMB_PX)
        .to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, img.as_raw()))
}

/// This run's folder for downloaded models; removed on quit and Log out.
pub fn download_dir() -> PathBuf {
    std::env::temp_dir().join(format!("{PREFIX}{}", std::process::id()))
}

const PREFIX: &str = "vitrine-meshy-";

/// Where a downloaded model goes: its own folder (by id) and a file named after its title, so
/// Save As suggests a readable name.
pub fn download_path(item: &Item) -> PathBuf {
    let safe = |s: &str, max: usize| -> String {
        let s: String = s
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || " -_".contains(c) {
                    c
                } else {
                    '_'
                }
            })
            .take(max)
            .collect();
        s.trim().to_string()
    };
    let name = Some(safe(&item.title, 60))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "model".into());
    download_dir()
        .join(safe(&item.id, 80))
        .join(format!("{name}.glb"))
}

/// A downloaded Meshy model (Save goes to Save As; not listed in Recent).
pub fn is_download(path: &Path) -> bool {
    path.starts_with(download_dir())
}

/// Removes download folders of runs that are no longer running (left by a crash or force quit).
pub fn sweep_stale(dir: &Path, alive: impl Fn(u32) -> bool) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let Some(pid) = name
            .strip_prefix(PREFIX)
            .and_then(|p| p.parse::<u32>().ok())
        else {
            continue;
        };
        if pid != std::process::id() && !alive(pid) {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

/// Whether process `pid` runs (another Vitrine keeps its downloads).
pub fn process_alive(pid: u32) -> bool {
    std::process::Command::new("/bin/kill")
        .args(["-0", &pid.to_string()])
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, t: i64, thumb: bool) -> Item {
        Item {
            id: id.into(),
            kind: Kind::Text,
            title: format!("model {id}"),
            created_at: t,
            thumbnail_url: thumb.then(|| format!("https://t/{id}.png")),
            glb_url: Some(format!("https://m/{id}.glb")),
        }
    }

    fn page(items: Vec<Item>, more: bool) -> Result<Page, Error> {
        Ok(Page { items, more })
    }

    fn logged_in() -> Panel {
        let mut p = Panel {
            session: Session::Verifying,
            ..Default::default()
        };
        // Never called: receiving makes no network request.
        p.receive(Msg::Verified(0, Ok(Arc::new(Client::new("msy_test")))));
        p
    }

    #[test]
    fn login_succeeds_or_shows_the_error() {
        let mut p = Panel {
            session: Session::Verifying,
            ..Default::default()
        };
        p.receive(Msg::Verified(0, Err(Error::Unauthorized)));
        assert_eq!(p.session, Session::LoggedOut);
        assert!(p.error.as_deref().unwrap().contains("rejected"));
        let p = logged_in();
        assert_eq!(p.session, Session::LoggedIn);
        assert!(p.client().is_some());
    }

    #[test]
    fn pages_merge_newest_first_and_track_paging() {
        let mut p = logged_in();
        let g = p.generation;
        p.receive(Msg::Pages(
            g,
            vec![
                (Kind::Text, page(vec![item("a", 1, true)], true)),
                (Kind::Image, page(vec![item("b", 5, true)], false)),
            ],
        ));
        let ids: Vec<_> = p.items.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(ids, ["b", "a"]);
        assert_eq!(p.cursors[&Kind::Text], (2, true));
        assert_eq!(p.cursors[&Kind::Image], (2, false));
        assert!(p.more());
    }

    #[test]
    fn revoked_key_returns_to_the_form_and_errors_stop_auto_loading() {
        let mut p = logged_in();
        let g = p.generation;
        p.receive(Msg::Pages(
            g,
            vec![(Kind::Text, Err(Error::Network("offline".into())))],
        ));
        assert_eq!(p.session, Session::LoggedIn);
        assert!(!p.auto && p.error.is_some());
        p.receive(Msg::Pages(g, vec![(Kind::Text, Err(Error::Unauthorized))]));
        assert_eq!(p.session, Session::LoggedOut);
        assert!(p.client().is_none() && p.items.is_empty());
        assert!(p.error.as_deref().unwrap().contains("rejected"));
    }

    #[test]
    fn answers_from_before_a_refresh_are_dropped() {
        let mut p = logged_in();
        let old = p.generation;
        p.reset_list();
        p.receive(Msg::Pages(
            old,
            vec![(Kind::Text, page(vec![item("a", 1, true)], true))],
        ));
        assert!(p.items.is_empty());
        p.receive(Msg::Thumb(old, "a".into(), None));
        assert!(p.thumbs.is_empty());
    }

    #[test]
    fn log_out_clears_everything_and_tells_the_app() {
        let mut p = logged_in();
        p.items.push(item("a", 1, true));
        let mut events = Vec::new();
        p.log_out(&mut events);
        assert_eq!(p.session, Session::LoggedOut);
        assert!(p.items.is_empty() && p.client().is_none());
        assert!(matches!(events[..], [Event::LoggedOut]));
    }

    #[test]
    fn thumbnails_are_requested_for_visible_cards_up_to_the_limit() {
        let items: Vec<Item> = (0..8).map(|i| item(&i.to_string(), i, i != 2)).collect();
        let refs: Vec<&Item> = items.iter().collect();
        let mut thumbs = HashMap::new();
        thumbs.insert("0".to_string(), Thumb::Failed);
        let want = thumbs_to_request(&refs, &thumbs, 1);
        // "0" was asked for already, "2" has no picture; 3 slots left.
        let ids: Vec<_> = want.iter().map(|w| w.0.as_str()).collect();
        assert_eq!(ids, ["1", "3", "4"]);
        assert!(thumbs_to_request(&refs, &thumbs, MAX_THUMBS).is_empty());
    }

    #[test]
    fn downloads_live_in_this_runs_folder_with_readable_names() {
        let mut i = item("018a-xyz", 1, true);
        i.title = "a red/car: \"fast\"".into();
        let p = download_path(&i);
        assert!(is_download(&p));
        assert_eq!(p.file_name().unwrap(), "a red_car_ _fast_.glb");
        i.title = "///".into();
        assert!(download_path(&i).ends_with("018a-xyz/___.glb"));
        i.title = String::new();
        assert!(download_path(&i).ends_with("018a-xyz/model.glb"));
        assert!(!is_download(Path::new("/Users/me/model.glb")));
    }

    #[test]
    fn stale_folders_of_dead_runs_are_swept() {
        let root = std::env::temp_dir().join(format!("vitrine-sweep-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for name in [
            "vitrine-meshy-1",
            "vitrine-meshy-2",
            "vitrine-meshy-x",
            "other",
        ] {
            std::fs::create_dir_all(root.join(name).join("sub")).unwrap();
        }
        let mine = root.join(format!("{PREFIX}{}", std::process::id()));
        std::fs::create_dir_all(&mine).unwrap();
        sweep_stale(&root, |pid| pid == 2);
        let left: std::collections::BTreeSet<String> = std::fs::read_dir(&root)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert!(!left.contains("vitrine-meshy-1"));
        assert!(left.contains("vitrine-meshy-2") && left.contains("vitrine-meshy-x"));
        assert!(left.contains("other") && mine.exists());
        std::fs::remove_dir_all(&root).unwrap();
        assert!(process_alive(std::process::id()));
    }
}
