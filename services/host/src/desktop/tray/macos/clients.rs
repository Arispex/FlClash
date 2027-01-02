//! The rows of who uses the proxy, which change places while the menu is open.

use std::cell::RefCell;
use std::collections::HashMap;

use objc2::rc::Retained;
use objc2::{define_class, msg_send, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityMenuItemRole, NSAutoresizingMaskOptions, NSColor,
    NSCompositingOperation, NSImage, NSMenu, NSMenuItem, NSResponder, NSView, NSWorkspace,
};
use objc2_foundation::{NSFileManager, NSObject, NSPoint, NSRect, NSSize, NSString};

use super::extra::hide_spare_separators;
use super::menu::{draw_symbol, draw_text, text_width, with_style, DETAIL_GAP, ROOT_WIDTH};
use crate::desktop::tray::{TrayClient, TrayItem, TraySource};

const ICON_SIZE: f64 = 18.0;
const ICON_GAP: f64 = 6.0;
const MOST_FACES: usize = 64;

#[derive(Clone)]
struct Face {
    name: String,
    icon: Retained<NSImage>,
    is_symbol: bool,
}

thread_local! {
    static FACES: RefCell<HashMap<TraySource, Face>> = RefCell::default();
}

fn face(source: &TraySource) -> Face {
    FACES.with_borrow_mut(|faces| {
        if let Some(face) = faces.get(source) {
            return face.clone();
        }
        if faces.len() == MOST_FACES {
            faces.clear();
        }
        let face = look_up(source);
        faces.insert(source.clone(), face.clone());
        face
    })
}

fn look_up(source: &TraySource) -> Face {
    let symbol = |name: &str, symbol: &str| Face {
        name: name.into(),
        icon: NSImage::imageWithSystemSymbolName_accessibilityDescription(
            &NSString::from_str(symbol),
            None,
        )
        .unwrap_or_default(),
        is_symbol: true,
    };
    let path = match source {
        TraySource::App(path) => path,
        TraySource::Process(name) => return symbol(name, "gearshape"),
        TraySource::Device(address) => return symbol(address, "desktopcomputer"),
    };
    let path = NSString::from_str(&path.to_string_lossy());
    let name = NSFileManager::defaultManager().displayNameAtPath(&path);
    let name = name.to_string();
    Face {
        name: name.strip_suffix(".app").unwrap_or(&name).into(),
        icon: NSWorkspace::sharedWorkspace().iconForFile(&path),
        is_symbol: false,
    }
}

pub(super) struct ClientIvars {
    /// Of the header alone.
    title: Option<String>,
    shown: RefCell<Option<(TrayClient, Face)>>,
}

define_class!(
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "FlClashTrayClientView"]
    #[ivars = ClientIvars]
    pub(super) struct ClientView;

    impl ClientView {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty: NSRect) {
            self.draw();
        }
    }
);

pub(super) fn item(mtm: MainThreadMarker, entry: &TrayItem) -> Retained<NSMenuItem> {
    let title = Some(entry.label.clone()).filter(|label| !label.is_empty());
    let view = ClientView::new(mtm, title);
    let item = NSMenuItem::new(mtm);
    item.setEnabled(false);
    item.setHidden(true);
    item.setView(Some(&view));
    item
}

pub(super) fn show(menu: &NSMenu, clients: &[TrayClient]) {
    let mut clients = clients.iter().peekable();
    for item in menu.itemArray().iter() {
        let view = item.view();
        let view = view.as_deref().and_then(|view| view.downcast_ref());
        let Some(view): Option<&ClientView> = view else {
            continue;
        };
        let is_shown = match view.ivars().title {
            Some(_) => clients.peek().is_some(),
            None => view.take(clients.next()),
        };
        if item.isHidden() == is_shown {
            item.setHidden(!is_shown);
        }
    }
    hide_spare_separators(menu);
}

impl ClientView {
    fn new(mtm: MainThreadMarker, title: Option<String>) -> Retained<Self> {
        let label = title.clone().unwrap_or_default();
        let this = Self::alloc(mtm).set_ivars(ClientIvars {
            title,
            shown: RefCell::new(None),
        });
        let size = NSSize::new(ROOT_WIDTH, with_style(|style| style.height));
        let frame = NSRect::new(NSPoint::ZERO, size);
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        view.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable);
        unsafe {
            view.setAccessibilityElement(true);
            view.setAccessibilityRole(Some(NSAccessibilityMenuItemRole));
            view.setAccessibilityLabel(Some(&NSString::from_str(&label)));
        }
        view
    }

    fn take(&self, client: Option<&TrayClient>) -> bool {
        let shown = &self.ivars().shown;
        if shown.borrow().as_ref().map(|(held, _)| held) != client {
            let next = client.map(|client| (client.clone(), face(&client.source)));
            if let Some((client, face)) = &next {
                let spoken = format!("{}, {}", face.name, client.speed);
                self.setAccessibilityLabel(Some(&NSString::from_str(&spoken)));
            }
            shown.replace(next);
            self.setNeedsDisplay(true);
        }
        client.is_some()
    }

    fn draw(&self) {
        let (ivars, bounds) = (self.ivars(), self.bounds());
        let secondary = NSColor::secondaryLabelColor();
        with_style(|style| {
            let end = bounds.size.width - style.trailing;
            if let Some(title) = &ivars.title {
                let (x, font) = (style.title_x, &style.font);
                return draw_text(title, x, end - x, &secondary, font, bounds);
            }
            let shown = ivars.shown.borrow();
            let Some((client, face)) = shown.as_ref() else {
                return;
            };
            draw_face(face, style.title_x, &secondary, bounds);
            let font = &style.detail_font;
            let speed = text_width(&client.speed, font);
            draw_text(&client.speed, end - speed, speed, &secondary, font, bounds);
            let x = style.title_x + ICON_SIZE + ICON_GAP;
            let width = end - speed - DETAIL_GAP - x;
            let primary = NSColor::labelColor();
            draw_text(&face.name, x, width, &primary, &style.font, bounds);
        });
    }
}

fn draw_face(face: &Face, x: f64, color: &NSColor, bounds: NSRect) {
    if face.is_symbol {
        let x = x + (ICON_SIZE - face.icon.size().width).max(0.0) / 2.0;
        return draw_symbol(&face.icon, x, color, ICON_SIZE, bounds);
    }
    let y = (bounds.size.height - ICON_SIZE) / 2.0;
    let area = NSRect::new(NSPoint::new(x, y), NSSize::new(ICON_SIZE, ICON_SIZE));
    unsafe {
        face.icon
            .drawInRect_fromRect_operation_fraction_respectFlipped_hints(
                area,
                NSRect::ZERO,
                NSCompositingOperation::SourceOver,
                1.0,
                true,
                None,
            );
    }
}
