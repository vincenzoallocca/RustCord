//! Game Shelf's call: a red column at the top of the chat's side panel, with
//! who is in the call, your microphone and leaving in words, and Discord's
//! call panel on a dark plate. Without the room for it (a narrow window, a
//! search, a page with no side panel) the call stays in the user panel.

use super::ui_theme::{shelf_open, INK, PAPER, SHELF_RED};
use super::*;
use discord::model::Id;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// The column was drawn: the user panel leaves the call to it.
static SHOWN: AtomicBool = AtomicBool::new(false);

const ROW: f32 = 40.0;
const PAD: f32 = 12.0;

/// The chat is about to be drawn. Whether the column was there last frame.
pub(super) fn begin() -> bool {
    SHOWN.swap(false, Relaxed)
}

/// (Its own Leave button takes the place of the panel's hang-up icon.)
pub fn shown() -> bool {
    SHOWN.load(Relaxed)
}

/// How tall the list of `n` people is with `room` for it: whole rows, one at
/// least, and half of the next when it scrolls so that it shows there's more.
fn people_height(n: usize, room: f32) -> f32 {
    let all = n as f32 * ROW;
    if all <= room { all } else { (((room / ROW - 0.5).floor() + 0.5) * ROW).max(ROW) }
}

impl RustCord {
    pub(super) fn call_shelf_wanted(&self) -> bool {
        self.voice.is_some() && shelf_open()
    }

    /// `rest` in the side panel, under the call's column if there is one.
    pub(super) fn under_call(&mut self, ui: &mut Ui, rest: impl FnOnce(&mut Self, &mut Ui)) {
        if !self.call_shelf_wanted() {
            return rest(self, ui);
        }
        let full = ui.max_rect();
        let bottom = self.call_column(ui, full, false);
        let below = full.with_min_y(bottom);
        let mut child = ui.new_child(egui::UiBuilder::new().id_salt("under_call").max_rect(below).layout(*ui.layout()));
        child.set_clip_rect(below.intersect(ui.clip_rect()));
        rest(self, &mut child);
        ui.advance_cursor_after_rect(full);
    }

    /// The column in `full`, the whole of it when it is `alone`. Gives its bottom.
    pub(super) fn call_column(&mut self, ui: &mut Ui, full: Rect, alone: bool) -> f32 {
        let Some((channel, guild)) = self.voice.as_ref().map(|v| (v.channel, v.guild)) else { return full.top() };
        SHOWN.store(true, Relaxed);
        let mut people = self.store.voice.get(&channel).cloned().unwrap_or_default();
        people.sort_by_key(|u| !self.store.voice_flags_in(channel, *u).streaming);
        const TITLE: f32 = 52.0;
        const BUTTON: f32 = 36.0;
        let plate_h = self.voice_plate_height();
        let fixed = TITLE + PAD + BUTTON + PAD + plate_h + PAD;
        // (The member list under it keeps at least 40 % of the panel.)
        let room = full.height() * if alone { 1.0 } else { 0.6 } - fixed;
        let people_h = people_height(people.len(), room);
        let column = if alone { full } else { full.with_max_y((full.top() + fixed + people_h).min(full.bottom())) };
        ui.painter().rect_filled(column, 0.0, SHELF_RED);

        let name = self.store.channels.get(&channel).map(crate::store::Store::channel_label).unwrap_or_default();
        let title = Rect::from_min_size(column.min + vec2(PAD, 8.0), vec2(column.width() - 2.0 * PAD, TITLE - 8.0));
        let font = bold_font(22.0);
        let text = elide_text_emoji(ui, &name, &font, title.width());
        let resp = ui.interact(title, egui::Id::new("call_shelf_title"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        a11y(&resp, egui::WidgetType::Button, crate::i18n::tr("Open the call"));
        let drawn = paint_text_emoji(ui, ui.painter(), pos2(title.left(), title.center().y), &text, font, PAPER);
        if resp.hovered() {
            ui.painter().hline(drawn.x_range(), drawn.bottom(), Stroke::new(1.0_f32, PAPER));
        }
        if resp.on_hover_text(crate::i18n::tr("Open the call")).clicked() {
            self.open_call_view();
        }

        let list = Rect::from_min_size(pos2(column.left(), column.top() + TITLE), vec2(column.width(), people_h));
        let mut child = ui.new_child(egui::UiBuilder::new().id_salt("call_people").max_rect(list).layout(egui::Layout::top_down(egui::Align::Min)));
        child.set_clip_rect(list.intersect(ui.clip_rect()));
        child.spacing_mut().item_spacing.y = 0.0;
        scroll::vertical().id_salt("call_people").auto_shrink([false, false]).show_rows(&mut child, ROW, people.len(), |ui, rows| {
            for &user in &people[rows] {
                self.call_person(ui, channel, guild, user);
            }
        });

        let y = list.bottom() + PAD;
        let w = (column.width() - 3.0 * PAD) / 2.0;
        let muted = self.self_mute || self.self_deaf;
        let mic = Rect::from_min_size(pos2(column.left() + PAD, y), vec2(w, BUTTON));
        let (glyph, label) = if muted { (icon::MIC_OFF, "Unmute") } else { (icon::MIC, "Mute") };
        if column_button(ui, mic, "call_shelf_mic", glyph, label, INK, PAPER) {
            self.toggle_self_mute();
        }
        let leave = mic.translate(vec2(w + PAD, 0.0));
        let left = column_button(ui, leave, "call_shelf_leave", crate::voice_call::HANG_UP, "Leave", PAPER, INK);

        let t = self.theme.clone();
        let plate = Rect::from_min_size(pos2(column.left() + PAD, mic.bottom() + PAD), vec2(column.width() - 2.0 * PAD, plate_h));
        ui.painter().rect_filled(plate, 4.0, t.bg_secondary_alt);
        let mut child = ui.new_child(egui::UiBuilder::new().id_salt("call_plate").max_rect(plate.shrink(6.0)).layout(egui::Layout::top_down(egui::Align::Min)));
        self.voice_panel(&mut child, &t);
        if left {
            self.leave_voice();
        }
        column.bottom()
    }

    fn call_person(&mut self, ui: &mut Ui, channel: Id, guild: Option<Id>, user: Id) {
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        let account = self.store.users.get(&user);
        let nick = guild.and_then(|g| self.store.members.get(&(g, user))).and_then(|m| m.nick.clone());
        let name = nick.or_else(|| account.map(|u| crate::streamer::name(u).into_owned())).unwrap_or_default();
        a11y(&resp, egui::WidgetType::Button, &name);
        if resp.hovered() {
            ui.painter().rect_filled(r, 0.0, Color32::from_black_alpha(40));
        }
        let av = Rect::from_center_size(pos2(r.left() + PAD + 14.0, r.center().y), vec2(28.0, 28.0));
        paint_avatar(ui, av, account.map(|u| u.avatar_or_default(64)), &name);
        let speaking = self.is_speaking(user);
        if speaking {
            // (Green would be lost on the red.)
            ui.painter().rect_stroke(av.expand(2.0), 4.0, Stroke::new(2.0_f32, PAPER));
        }
        let mut flags = self.store.voice_flags_in(channel, user);
        if Some(user) == self.store.me_id() {
            flags.muted = self.self_mute || self.self_deaf || flags.server_mute;
            flags.deafened = self.self_deaf || flags.server_deaf;
        }
        let mut right = r.right() - PAD;
        for glyph in [(flags.deafened, icon::DEAFENED), (flags.muted, icon::MIC_OFF), (flags.video, crate::camera::CAMERA), (flags.streaming, crate::golive::SCREEN)].into_iter().filter(|g| g.0).map(|g| g.1) {
            ui.painter().text(pos2(right - 8.0, r.center().y), Align2::CENTER_CENTER, glyph, icon_font(15.0), PAPER);
            right -= 20.0;
        }
        let font = if speaking { bold_font(15.0) } else { crate::style::medium(15.0) };
        let x = av.right() + 10.0;
        let text = elide_text_emoji(ui, &name, &font, right - x);
        paint_text_emoji(ui, ui.painter(), pos2(x, r.center().y), &text, font, PAPER);
        let at = resp.interact_pointer_pos().unwrap_or(av.center());
        if resp.secondary_clicked() {
            self.toggle_voice_menu(voice_menu::VoiceMenuKind::User(user, channel), Rect::from_min_size(at, vec2(1.0, 1.0)));
        } else if resp.clicked() {
            if let Some(u) = self.store.users.get(&user).cloned() {
                self.golive_ui.card = None;
                self.open_profile(u, guild, self.beside_member_list(at));
            }
        }
    }
}

/// A button of the column: an icon and a word, on a solid colour.
fn column_button(ui: &Ui, r: Rect, id: &str, glyph: &str, label: &str, fill: Color32, ink: Color32) -> bool {
    let label = crate::i18n::tr(label);
    let resp = ui.interact(r, egui::Id::new(id), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    a11y(&resp, egui::WidgetType::Button, label);
    let p = ui.painter();
    p.rect_filled(r, 4.0, if resp.hovered() { fill.lerp_to_gamma(ink, 0.14) } else { fill });
    let font = crate::style::medium(14.0);
    let text = elide_text_emoji(ui, label, &font, r.width() - 44.0);
    let galley = p.layout_no_wrap(text.to_string(), font, ink);
    let x = r.center().x - (galley.size().x + 24.0) / 2.0;
    p.text(pos2(x + 9.0, r.center().y), Align2::CENTER_CENTER, glyph, icon_font(16.0), ink);
    p.galley(pos2(x + 24.0, r.center().y - galley.size().y / 2.0), galley, ink);
    // (A long word is cut: the whole of it on hover.)
    resp.on_hover_text(label).clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_list_fits_its_room() {
        assert_eq!(people_height(3, 200.0), 120.0);
        assert_eq!(people_height(5, 200.0), 200.0);
        // Too many: whole rows and half of the next.
        assert_eq!(people_height(9, 200.0), 180.0);
        // No room at all still shows somebody.
        assert_eq!(people_height(9, -50.0), ROW);
        assert_eq!(people_height(0, -50.0), ROW);
    }
}
