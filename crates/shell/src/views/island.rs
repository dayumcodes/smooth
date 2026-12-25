//! The island: the pill at the top of the screen, and the panel it opens. The numbers are
//! PixelPerch's own, so that the two look alike: a closed pill of 148×30 and an open one of 560×260.
use crate::state::*;
use crate::ui::*;
use smooth_core::date::{minutes, Date};
use smooth_core::i18n::{month, month_short, tr, weekday, weekday_short};
use smooth_core::rect;

/// The pill at rest, and the panel it opens: PixelPerch's idle clock and its open island.
pub const PILL: (f32, f32) = (172.0, 30.0);
/// The shoulder at each end of the notch, PixelPerch's SHOULDER_DIP.
pub const SHOULDER: f32 = 12.0;
pub const PANEL: (f32, f32) = (560.0, 260.0);
/// The thin line the island rests as while a window is under it, PixelPerch's slim island.
pub const SLIM: (f32, f32) = (120.0, 6.0);
/// The clock's text, the room at each end and the gap between the time and the day.
const IDLE_TEXT: f32 = 12.5;
const IDLE_PAD: f32 = 8.0;
const IDLE_GAP: f32 = 8.0;

const PAD: f32 = 22.0;
/// The row of tabs at the top of the panel.
const TABS: f32 = 22.0;
/// Which of them is open: the calendar, for now the only one.
const CALENDAR: usize = 3;
const GLYPHS: [char; 15] = [g::HEADPHONES, g::SEARCH, g::PERSON, g::CALENDAR, g::TODO, g::EDIT, g::APPS, g::BRUSH, g::DELETE, g::PICTURE, g::SPEED, g::CLOCK, g::COPY, g::BELL, g::SETTINGS];

pub fn size(_st: &State, _ctx: Ctx) -> (f32, f32) {
    PANEL
}

/// The pill at rest: the time, then the day, side by side and always there, the way PixelPerch's
/// closed clock writes them ("16:52  Fri 25 Dec").
pub fn rest(ui: &mut Ui) {
    let a = ui.p.area();
    let c = ui.c;
    // The thin line says nothing; it is only the island, keeping its place.
    if a.h < 12.0 {
        return;
    }
    let day = Date::of(ui.st.now);
    let time = ui.st.clock(minutes(ui.st.now));
    let date = format!("{} {} {}", weekday_short(day.weekday()), day.d, month_short(day.m));
    let (tw, dw) = (ui.p.measure(&time, IDLE_TEXT, 600), ui.p.measure(&date, IDLE_TEXT, 400));
    let x = a.x + ((a.w - (tw + IDLE_GAP + dw)) / 2.0).round().max(IDLE_PAD);
    ui.text(&time, rect(x, a.y, tw + 2.0, a.h), IDLE_TEXT, 600, c.text);
    ui.text(&date, rect(x + tw + IDLE_GAP, a.y, dw + 2.0, a.h), IDLE_TEXT, 400, c.dim);
}

/// The week of the year, counted the way the calendar does: the Monday of this week is in it.
fn week(d: Date) -> i64 {
    let monday = d.add(-(d.weekday() as i64));
    let jan = Date::new(monday.y, 1, 1);
    1 + (monday.days() - jan.add(-(jan.weekday() as i64)).days()) / 7
}

pub fn draw(ui: &mut Ui) {
    let a = ui.p.area();
    let c = ui.c;
    let st = ui.st;
    let day = Date::of(st.now);
    // The tabs across the top.
    let row = rect(a.x + PAD, a.y + 14.0, a.w - PAD * 2.0, TABS);
    let step = row.w / GLYPHS.len() as f32;
    for (i, gl) in GLYPHS.iter().enumerate() {
        let cell = rect(row.x + (step * i as f32).round(), row.y, step, TABS);
        let on = i == CALENDAR;
        ui.p.icon(*gl, cell, 15.0, if on { c.text } else { c.dim });
        if on {
            ui.p.circle(cell.cx(), cell.bottom() + 1.0, 2.0, c.accent);
        }
    }
    // The day, and what there is on it.
    let top = a.y + 52.0;
    ui.text(&day.d.to_string(), rect(a.x + PAD, top, 66.0, 56.0), 52.0, 600, c.text);
    let info = a.x + PAD + 70.0;
    ui.text(weekday(day.weekday()), rect(info, top + 4.0, 170.0, 20.0), 14.0, 600, c.accent);
    ui.text(&format!("{} · W{}", tr("Today"), week(day)), rect(info, top + 25.0, 170.0, 17.0), 11.5, 400, c.dim);
    ui.text(&st.clock(minutes(st.now)), rect(info, top + 42.0, 170.0, 19.0), 13.0, 600, c.text);
    ui.text(tr("Nothing on this day"), rect(a.x + PAD, top + 72.0, 250.0, 20.0), 12.0, 400, c.dim);
    // What is typed here becomes an event, as it does in the home panel.
    let field = rect(a.x + PAD, a.y + a.h - 46.0, 250.0, 32.0);
    ui.field(field, Field::Agenda, tr("Add a reminder, e.g. Meet…"), Some(g::ADD), 12.5);
    // The month, on the right.
    let cal = rect(a.x + a.w - PAD - 216.0, top, 216.0, a.h - 52.0 - 16.0);
    let head = rect(cal.x, cal.y, cal.w, 20.0);
    ui.text(&format!("{} {}", month(day.m), day.y), head, 14.0, 600, c.text);
    ui.icon_button(rect(head.right() - 40.0, head.y - 3.0, 20.0, 20.0), g::LEFT, tr("Previous month"), Act::None);
    ui.icon_button(rect(head.right() - 18.0, head.y - 3.0, 20.0, 20.0), g::RIGHT, tr("Next month"), Act::None);
    let names: [&str; 7] = [weekday_short(6), weekday_short(0), weekday_short(1), weekday_short(2), weekday_short(3), weekday_short(4), weekday_short(5)];
    let days = rect(cal.x, head.bottom() + 8.0, cal.w, cal.bottom() - head.bottom() - 8.0);
    let cols = days.columns(7, 0.0);
    for (i, name) in names.iter().enumerate() {
        ui.center(name, rect(cols[i].x, days.y, cols[i].w, 16.0), 10.5, 400, c.dim);
    }
    let grid = rect(days.x, days.y + 20.0, days.w, days.bottom() - days.y - 20.0);
    let row_h = grid.h / 6.0;
    let first = Date::new(day.y, day.m, 1);
    // The grid starts on Sunday; `weekday` counts from Monday.
    let lead = ((first.weekday() + 1) % 7) as i64;
    for i in 0..42i64 {
        let d = first.add(i - lead);
        let cell = rect(cols[(i % 7) as usize].x, grid.y + (i / 7) as f32 * row_h, cols[(i % 7) as usize].w, row_h);
        let today = d == day;
        if today {
            ui.p.circle(cell.cx(), cell.cy(), (row_h / 2.0 - 1.0).min(13.0), c.accent);
        }
        let col = if today {
            c.on_accent
        } else if d.m != day.m {
            c.faint
        } else {
            c.text
        };
        ui.center(&d.d.to_string(), cell, 12.5, if today { 600 } else { 400 }, col);
    }
}
