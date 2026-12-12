#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod win;
#[cfg(any(windows, test))]
mod scroll;
#[cfg(any(windows,test))]
mod notepad;
#[cfg(any(windows,test))]
mod search;
#[cfg(windows)]
mod update;
#[cfg(any(windows,test))]
mod writing;
#[cfg(any(windows,test))]
mod text_offsets;
#[cfg(any(windows,test))]
mod recent;
#[cfg(windows)]
mod spelling;

fn main() {
    #[cfg(windows)]
    if std::env::args_os().any(|arg| arg == "--ui-self-test") { win::ui_self_test(); return; }
    if std::env::args_os().any(|arg| arg == "--self-test") {
        let mut session = zenpad::Session::default();
        session.docs[0].text = "ZenPad\r\nUnicode: 日本".into();
        let ok = session.serialize().ok().and_then(|bytes| zenpad::Session::deserialize(&bytes).ok()).as_ref() == Some(&session);
        #[cfg(windows)]
        let ok = ok && win::icon_available();
        std::process::exit(if ok { 0 } else { 1 });
    }
    #[cfg(windows)]
    win::run();
    #[cfg(not(windows))]
    eprintln!("ZenPad's native UI requires Windows. Run cargo test for the portable document core.");
}
