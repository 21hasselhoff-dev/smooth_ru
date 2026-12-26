//! One notification of the stack in the corner of the monitor.
use crate::layout::{NOTICE_MARGIN, NOTICE_W};
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_core::i18n::tr;
use smooth_core::rect;

const PAD: f32 = 14.0;
const ICON: f32 = 34.0;
const GAP: f32 = 12.0;
const TITLE_H: f32 = 20.0;
const BODY_SIZE: f32 = 12.5;
/// Longer text is cut here with an ellipsis, so a card never grows past the screen.
const BODY_MAX: f32 = 74.0;
const FOOT_H: f32 = 32.0;
const FOOT_GAP: f32 = 10.0;

/// The text that goes under the title.
fn body_of(n: &Notice) -> String {
    n.note.body.replace('\n', " · ")
}
fn title_of(n: &Notice) -> String {
    if n.note.title.is_empty() {
        n.note.app.clone()
    } else {
        n.note.title.clone()
    }
}
fn has_buttons(n: &Notice) -> bool {
    matches!(n.to, To::Update)
}
fn body_height(sh: &Shared, n: &Notice, w: f32) -> f32 {
    let text = body_of(n);
    if text.trim().is_empty() {
        return 0.0;
    }
    let tw = (w - 2.0 * PAD - ICON - GAP).max(1.0);
    sh.measure(&text, BODY_SIZE, 400, Some(tw)).1.ceil().min(BODY_MAX)
}

/// The size of one card: its width is the token, its height follows its text.
pub fn size(sh: &Shared, n: &Notice, max_w: f32) -> (f32, f32) {
    let w = NOTICE_W.min((max_w - 2.0 * NOTICE_MARGIN).max(1.0));
    let body = body_height(sh, n, w);
    let foot = if has_buttons(n) { FOOT_GAP + FOOT_H } else { 0.0 };
    let h = PAD + TITLE_H + if body > 0.0 { 2.0 + body } else { 0.0 } + foot + PAD;
    (w.ceil(), h.ceil())
}

/// What a click on the card itself does.
fn open_act(n: &Notice) -> Act {
    match &n.to {
        To::Sender => Act::NoteOpen(n.note.id),
        To::Thread(id) => Act::Agent(id.clone()),
        To::Update => Act::NoticeOpen(n.key),
    }
}

pub fn draw(ui: &mut Ui, n: &Notice) {
    let c = ui.c;
    let whole = ui.p.area();
    // The card as a whole is one button: it opens its sender, thread or the update page.
    ui.spot(whole, &title_of(n), 18.0, open_act(n)).glow = None;
    let mut a = whole.inset(PAD, PAD);
    let mut top = a.cut_top(TITLE_H.max(ICON) + 2.0);
    let icon = top.cut_left(ICON).center(ICON, ICON);
    let close = rect(whole.right() - PAD - 26.0, whole.y + PAD - 2.0, 26.0, 26.0);
    top.cut_right(30.0);
    ui.icon_button(close, g::CLOSE, tr("Dismiss"), Act::NoticeDismiss(n.key));
    match smooth_core::color::Color::parse(&n.note.body) {
        _ if !n.note.aumid.is_empty() || n.note.face.is_some() => ui.sender(&n.note, icon),
        Some(picked) => ui.p.fill(icon.center(30.0, 30.0), 9.0, picked),
        None if n.note.app == smooth_core::APP => super::welcome::mark(ui, icon.center(26.0, 26.0)),
        None => ui.p.icon(g::BELL, icon, 18.0, c.dim),
    }
    let text = top;
    let title = title_of(n);
    ui.text(&title, rect(text.x, text.y + 1.0, text.w, TITLE_H), 13.5, 600, c.text);
    let body = body_of(n);
    if !body.trim().is_empty() {
        let h = body_height(ui.p.shared(), n, whole.w);
        ui.para(&body, rect(text.x, text.y + TITLE_H + 2.0, text.w, h), BODY_SIZE, c.dim);
    }
    if has_buttons(n) {
        let mut foot = a.cut_bottom(FOOT_H);
        foot.y -= FOOT_GAP;
        let label = tr("Update now");
        let w = ui.p.measure(label, 13.0, 600) + 36.0;
        ui.button(rect(foot.x, foot.y + FOOT_GAP, w.max(96.0), FOOT_H), None, label, Kind::Primary, Act::Update);
    }
}
