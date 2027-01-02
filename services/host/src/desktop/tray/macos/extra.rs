//! How a row shows its `TrayExtra`, and how an open menu takes new badges.

use std::collections::HashMap;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::AllocAnyThread;
use objc2_app_kit::{
    NSAttributedStringNSExtendedStringDrawing, NSBezierPath, NSColor, NSFont, NSFontAttributeName,
    NSFontWeightMedium, NSForegroundColorAttributeName, NSMenu, NSStringDrawingOptions,
};
use objc2_foundation::{NSAttributedString, NSDictionary, NSPoint, NSRect, NSSize, NSString};

use super::menu::{draw_text, text_width, ItemView, TrayMenu};
use crate::desktop::tray::{TrayBadge, TrayItem, TrayTone};

const BADGE_HEIGHT: f64 = 16.0;
const LETTER_BOX: f64 = 15.0;
const BADGE_PADDING: f64 = 5.0;
const BADGE_RADIUS: f64 = 3.0;
const BADGE_FONT_SIZE: f64 = 10.0;
const WAITING_WIDTH: f64 = 20.0;
/// As wide as a delay gets, for the row of a node that has none yet.
const WIDEST: &str = "0000 ms";
const NOTE_FONT_SIZE: f64 = 11.0;
pub(super) const NOTE_HEIGHT: f64 = 18.0;
const NOTE_MARGIN: f64 = 2.0;

fn badge_font() -> Retained<NSFont> {
    NSFont::systemFontOfSize(BADGE_FONT_SIZE)
}

fn width(badge: &TrayBadge) -> f64 {
    match badge.tone {
        TrayTone::Gray => WAITING_WIDTH,
        TrayTone::Blue => LETTER_BOX,
        _ => width_of(&badge.text),
    }
}

fn width_of(text: &str) -> f64 {
    (text_width(text, &badge_font()) + 2.0 * BADGE_PADDING).max(BADGE_HEIGHT)
}

pub(super) fn badge_place(badge: &TrayBadge) -> f64 {
    match badge.tone {
        TrayTone::Blue => width(badge),
        _ => width(badge).max(width_of(WIDEST)),
    }
}

pub(super) fn draw_badge(badge: &TrayBadge, end: f64, bounds: NSRect) -> f64 {
    if badge.text.is_empty() {
        return 0.0;
    }
    let width = width(badge);
    let fill = match badge.tone {
        TrayTone::Blue => NSColor::systemBlueColor(),
        TrayTone::Gray => NSColor::colorWithWhite_alpha(0.65, 1.0),
        TrayTone::Green => NSColor::systemGreenColor(),
        TrayTone::Orange => NSColor::systemOrangeColor(),
        TrayTone::Red => NSColor::systemRedColor(),
    };
    fill.setFill();
    let height = match badge.tone {
        TrayTone::Blue => LETTER_BOX,
        _ => BADGE_HEIGHT,
    };
    let y = (bounds.size.height - height) / 2.0;
    let area = NSRect::new(NSPoint::new(end - width, y), NSSize::new(width, height));
    NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(area, BADGE_RADIUS, BADGE_RADIUS)
        .fill();
    let font = match badge.tone {
        TrayTone::Gray => {
            NSFont::systemFontOfSize_weight(BADGE_FONT_SIZE, unsafe { NSFontWeightMedium })
        }
        _ => badge_font(),
    };
    draw_centered(&badge.text, &font, area);
    width
}

/// Across by its ink, and on the line that centers a capital, which every badge shares.
fn draw_centered(text: &str, font: &NSFont, area: NSRect) {
    let (white, font): (&AnyObject, &AnyObject) = (&NSColor::whiteColor(), font);
    let keys = unsafe { [NSFontAttributeName, NSForegroundColorAttributeName] };
    let text = unsafe {
        NSAttributedString::initWithString_attributes(
            NSAttributedString::alloc(),
            &NSString::from_str(text),
            Some(&NSDictionary::from_slices(&keys, &[font, white])),
        )
    };
    let by_ink = NSStringDrawingOptions::UsesDeviceMetrics;
    let ink = text.boundingRectWithSize_options_context(NSSize::ZERO, by_ink, None);
    let line = NSPoint::new(
        area.origin.x + (area.size.width - ink.size.width) / 2.0 - ink.origin.x,
        area.origin.y + (area.size.height + badge_font().capHeight()) / 2.0,
    );
    text.drawWithRect_options_context(
        NSRect::new(line, NSSize::ZERO),
        NSStringDrawingOptions::empty(),
        None,
    );
}

fn note_font() -> Retained<NSFont> {
    NSFont::menuFontOfSize(NOTE_FONT_SIZE)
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

/// Of a menu that is open, whose rows stay as they are, whatever the next one has.
pub(super) fn renew(menu: &NSMenu, items: &[TrayItem]) {
    let mut by_id = HashMap::new();
    collect(items, &mut by_id);
    renew_rows(menu, &by_id);
}

fn collect<'a>(items: &'a [TrayItem], by_id: &mut HashMap<u32, &'a TrayItem>) {
    for item in items {
        if item.id != 0 {
            by_id.insert(item.id, item);
        }
        collect(&item.items, by_id);
    }
}

fn renew_rows(menu: &NSMenu, by_id: &HashMap<u32, &TrayItem>) {
    let tray = menu.downcast_ref::<TrayMenu>();
    for (index, item) in menu.itemArray().iter().enumerate() {
        if let Some(submenu) = item.submenu() {
            renew_rows(&submenu, by_id);
        }
        let Some(entry) = by_id.get(&(item.tag() as u32)) else {
            continue;
        };
        item.setHidden(entry.extra.is_hidden);
        let view = item.view();
        match view
            .as_deref()
            .and_then(|view| view.downcast_ref::<ItemView>())
        {
            Some(view) => view.renew(entry),
            None => {
                if let Some(tray) = tray {
                    tray.renew_pending(index, entry);
                }
            }
        }
    }
    hide_spare_separators(menu);
}

pub(super) fn hide_spare_separators(menu: &NSMenu) {
    let mut follows_one = true;
    for item in menu.itemArray().iter() {
        if item.isSeparatorItem() {
            item.setHidden(follows_one);
            follows_one = true;
        } else if !item.isHidden() {
            follows_one = false;
        }
    }
}
