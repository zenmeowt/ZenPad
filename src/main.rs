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
mod text_offsets;
#[cfg(any(windows,test))]
mod recovery;
#[cfg(any(windows,test))]
mod markdown;
#[cfg(any(windows,test))]
mod recent;
#[cfg(windows)]
mod spelling;

fn main() {
    if std::env::args_os().any(|arg| arg=="--benchmark"){
        let sample="ZenPad Unicode 😀 sample line\r\n".repeat(100_000);
        let start=std::time::Instant::now();let index=text_offsets::LineIndex::new(&sample);let build=start.elapsed();
        let start=std::time::Instant::now();for n in 0..100_000{std::hint::black_box(index.position(n*19));}let lookup=start.elapsed();
        let report=format!("document_bytes={}\nline_index_build_us={}\n100k_cursor_lookups_us={}\n",sample.len(),build.as_micros(),lookup.as_micros());
        if let Err(e)=std::fs::write("zenpad-benchmark.txt",report){eprintln!("{e}");std::process::exit(1);}return;
    }
    #[cfg(windows)]
    if std::env::args_os().any(|arg| arg == "--ui-benchmark") { win::ui_benchmark(); return; }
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
