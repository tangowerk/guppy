//! Guppy addition: the clipboard with any mime types, through the app's own
//! `wl_data_device`. Used where the compositor keeps the data-control protocols
//! (which wl-clipboard-rs needs) from ordinary apps, or lacks them (GNOME).
//! Like every `wl_data_device` selection, it works only while the window has
//! keyboard focus.

use std::sync::mpsc;
use std::time::Duration;

use crate::worker::Command;

/// Puts `offers` (mime type, contents) on the clipboard, in the order given.
/// Returns false when there is no Wayland clipboard to do it.
pub fn store_offers(offers: Vec<(String, Vec<u8>)>) -> bool {
    crate::dnd::send(Command::StoreOffers(offers))
}

/// The clipboard's contents in the first of `mimes` it offers, or `None` if it
/// offers none of them, the window has no focus or nothing answers in time.
pub fn load_mime(mimes: &[&str], timeout: Duration) -> Option<(String, Vec<u8>)> {
    let (tx, rx) = mpsc::channel();
    let mimes = mimes.iter().map(|m| m.to_string()).collect();
    if !crate::dnd::send(Command::LoadMime(mimes, tx)) {
        return None;
    }
    rx.recv_timeout(timeout).ok().flatten()
}
