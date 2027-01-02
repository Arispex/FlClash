//! How a row shows its `TrayExtra`, and how an open menu takes new badges.

use std::collections::HashMap;

use objc2::rc::Retained;
use objc2_app_kit::{NSBezierPath, NSColor, NSFont, NSFontWeightSemibold, NSMenu};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use super::menu::{draw_text, text_width, ItemView, TrayMenu};
use crate::desktop::tray::{TrayBadge, TrayItem, TrayTone};

const BADGE_HEIGHT: f64 = 16.0;
const BADGE_PADDING: f64 = 5.0;
const BADGE_RADIUS: f64 = 3.0;
const FONT_SIZE: f64 = 11.0;
/// As wide as a delay gets, for the row of a node that has none yet.
const WIDEST: &str = "0000 ms";
pub(super) const NOTE_HEIGHT: f64 = 18.0;
const NOTE_MARGIN: f64 = 2.0;

fn badge_font() -> Retained<NSFont> {
    NSFont::monospacedDigitSystemFontOfSize_weight(FONT_SIZE, unsafe { NSFontWeightSemibold })
}

fn width(text: &str) -> f64 {
    (text_width(text, &badge_font()) + 2.0 * BADGE_PADDING).max(BADGE_HEIGHT)
}

pub(super) fn badge_place(badge: &TrayBadge) -> f64 {
    match badge.text.chars().count() {
        1 => width(&badge.text),
        _ => width(&badge.text).max(width(WIDEST)),
    }
}

pub(super) fn draw_badge(badge: &TrayBadge, end: f64, bounds: NSRect) -> f64 {
    if badge.text.is_empty() {
        return 0.0;
    }
    let width = width(&badge.text);
    let fill = match badge.tone {
        TrayTone::Blue => NSColor::systemBlueColor(),
        TrayTone::Green => NSColor::systemGreenColor(),
        TrayTone::Orange => NSColor::systemOrangeColor(),
        TrayTone::Red => NSColor::systemRedColor(),
    };
    fill.setFill();
    let y = (bounds.size.height - BADGE_HEIGHT) / 2.0;
    let area = NSRect::new(
        NSPoint::new(end - width, y),
        NSSize::new(width, BADGE_HEIGHT),
    );
    NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(area, BADGE_RADIUS, BADGE_RADIUS)
        .fill();
    let text = text_width(&badge.text, &badge_font());
    let x = end - (width + text) / 2.0;
    let white = NSColor::whiteColor();
    draw_text(&badge.text, x, text, &white, &badge_font(), bounds);
    width
}

fn note_font() -> Retained<NSFont> {
    NSFont::menuFontOfSize(FONT_SIZE)
}

pub(super) fn note_width(note: &str) -> f64 {
    text_width(note, &note_font())
}

/// Draws it in the lower half of the row, whose upper one it returns for the label.
pub(super) fn draw_note(note: &str, x: f64, width: f64, color: &NSColor, bounds: NSRect) -> NSRect {
    let half = bounds.size.height / 2.0;
    let size = NSSize::new(bounds.size.width, half - NOTE_MARGIN);
    let lower = NSRect::new(NSPoint::new(0.0, half), size);
    draw_text(note, x, width, color, &note_font(), lower);
    NSRect::new(NSPoint::new(0.0, NOTE_MARGIN), size)
}

/// Gives the rows of `menu`, which is open, the badges of `items`. It keeps its rows
/// and their order, though the menu that replaces it may have others.
pub(super) fn renew_badges(menu: &NSMenu, items: &[TrayItem]) {
    let mut badges = HashMap::new();
    collect(items, &mut badges);
    renew(menu, &badges);
}

fn collect<'a>(items: &'a [TrayItem], badges: &mut HashMap<u32, &'a TrayBadge>) {
    for item in items {
        if let Some(badge) = item.extra.badge.as_ref().filter(|_| item.id != 0) {
            badges.insert(item.id, badge);
        }
        collect(&item.items, badges);
    }
}

fn renew(menu: &NSMenu, badges: &HashMap<u32, &TrayBadge>) {
    let tray = menu.downcast_ref::<TrayMenu>();
    for (index, item) in menu.itemArray().iter().enumerate() {
        if let Some(submenu) = item.submenu() {
            renew(&submenu, badges);
        }
        let Some(badge) = badges.get(&(item.tag() as u32)) else {
            continue;
        };
        match item
            .view()
            .as_deref()
            .and_then(|view| view.downcast_ref::<ItemView>())
        {
            Some(view) => view.set_badge(badge),
            None => {
                if let Some(tray) = tray {
                    tray.set_pending_badge(index, badge);
                }
            }
        }
    }
}
