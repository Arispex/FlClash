mod clients;
mod extra;
mod letter;
mod menu;
mod status;

use crate::desktop::tray::{TrayClient, TrayContent};
use block2::RcBlock;
use menu::TrayMenu;
use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::NSStatusItem;
use objc2_foundation::NSRunLoop;
use status::StatusItem;
use std::cell::RefCell;

thread_local! {
    static TRAY: RefCell<Option<Tray>> = const { RefCell::new(None) };
}

struct Tray {
    status: StatusItem,
    menu: Option<Retained<TrayMenu>>,
    clients: Vec<TrayClient>,
}

// Every entry point is called on the main thread; a call that is not is refused
// rather than sent across.
pub fn show(content: TrayContent) -> Result<(), String> {
    let mtm = MainThreadMarker::new().ok_or("called off the main thread")?;
    let image = status::image(&content.image).ok_or("none of the icon images decoded")?;
    TRAY.with(|cell| {
        let mut slot = cell
            .try_borrow_mut()
            .map_err(|_| "the status item is in use by another call")?;
        let tray = match slot.as_mut() {
            Some(tray) => tray,
            None => slot.insert(Tray {
                status: StatusItem::new(mtm)?,
                menu: None,
                clients: Vec::new(),
            }),
        };
        tray.status.set_image(&image, content.image.is_dim);
        tray.status.set_title(&content.title);
        // Set only while it is open.
        if let Some(open) = tray.status.item().menu(mtm) {
            extra::renew(&open, &content.menu);
        }
        let menu = TrayMenu::new(mtm, &content.menu, true);
        clients::show(&menu, &tray.clients);
        tray.menu = Some(menu);
        Ok(())
    })
}

pub fn set_clients(next: Vec<TrayClient>) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    TRAY.with(|cell| {
        if let Ok(Some(tray)) = cell.try_borrow_mut().as_deref_mut() {
            if let Some(open) = tray.status.item().menu(mtm) {
                clients::show(&open, &next);
            }
            if let Some(menu) = &tray.menu {
                clients::show(menu, &next);
            }
            tray.clients = next;
        }
    });
}

pub fn set_title(title: String) {
    if MainThreadMarker::new().is_none() {
        return;
    }
    TRAY.with(|cell| {
        if let Ok(Some(tray)) = cell.try_borrow().as_deref() {
            tray.status.set_title(&title);
        }
    });
}

pub fn hide() {
    if MainThreadMarker::new().is_none() {
        return;
    }
    let tray = TRAY.with(|cell| cell.try_borrow_mut().ok().and_then(|mut slot| slot.take()));
    if let Some(tray) = tray {
        tray.status.remove();
    }
}

pub fn open_menu() {
    if MainThreadMarker::new().is_none() {
        return;
    }
    let has_menu = TRAY.with(|cell| {
        cell.try_borrow()
            .is_ok_and(|slot| slot.as_ref().is_some_and(|tray| tray.menu.is_some()))
    });
    // Tracking a menu runs a nested event loop, which inside this call would
    // keep the caller waiting until the menu closes.
    if has_menu {
        unsafe { NSRunLoop::mainRunLoop().performBlock(&RcBlock::new(track_menu)) };
    }
}

fn track_menu() {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let target = TRAY.with(|cell| {
        let slot = cell.try_borrow().ok()?;
        let tray = slot.as_ref()?;
        Some((tray.status.item().clone(), tray.menu.clone()?))
    });
    let Some((item, menu)) = target else {
        return;
    };
    item.setMenu(Some(&menu));
    if let Some(button) = item.button(mtm) {
        unsafe { button.performClick(None) };
    }
}

fn close_menu() {
    let item: Option<Retained<NSStatusItem>> = TRAY.with(|cell| {
        cell.try_borrow()
            .ok()
            .and_then(|slot| slot.as_ref().map(|tray| tray.status.item().clone()))
    });
    if let Some(item) = item {
        item.setMenu(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop::tray::{TrayImage, TrayStatus};

    #[test]
    fn a_letter_widens_the_icon_at_every_scale() {
        let image = |letter| {
            status::image(&TrayImage {
                status: TrayStatus::Running,
                template: true,
                letter,
                is_dim: false,
            })
            .unwrap()
        };
        let (plain, lettered) = (image(None), image(Some('R')));
        assert!(lettered.size().width > plain.size().width);
        let sizes = lettered.representations();
        assert!(sizes.iter().all(|rep| rep.size() == lettered.size()));
        assert_eq!(sizes.count(), plain.representations().count());
    }

    #[test]
    fn a_show_off_the_main_thread_says_so() {
        let content = TrayContent {
            id: String::new(),
            image: TrayImage {
                status: TrayStatus::Stopped,
                template: true,
                letter: None,
                is_dim: false,
            },
            tool_tip: String::new(),
            title: String::new(),
            menu: Vec::new(),
        };
        assert_eq!(show(content), Err("called off the main thread".into()));
    }
}
