<div align="center">

<img src="assets/ZenPad.svg" width="112" alt="ZenPad logo">

# ZenPad

**A native, tabbed text editor for Windows. Built with Rust.**

Inspired by Windows 11 Notepad, with a focus on a compact interface, local document recovery and familiar editing workflows.

[![Latest release](https://img.shields.io/github/v/release/zenmeowt/ZenPad?style=flat-square&color=358ad1)](https://github.com/zenmeowt/ZenPad/releases/latest)
[![Build](https://github.com/zenmeowt/ZenPad/actions/workflows/build.yml/badge.svg)](https://github.com/zenmeowt/ZenPad/actions/workflows/build.yml)
[![Rust](https://img.shields.io/badge/Rust-1.85.1-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Windows](https://img.shields.io/badge/Windows-x64-0078d4?style=flat-square&logo=windows)](https://github.com/zenmeowt/ZenPad/releases/latest)
[![MIT](https://img.shields.io/badge/License-MIT-green?style=flat-square)](LICENSE)

[**Download latest release**](https://github.com/zenmeowt/ZenPad/releases/latest) · [Features](#features) · [Build from source](#build-from-source) · [Report an issue](https://github.com/zenmeowt/ZenPad/issues)

<img src="assets/readme-editor.svg" width="100%" alt="Illustration of ZenPad's dark tabbed editor">

<sub>Interface illustration, not a captured application screenshot.</sub>

</div>

> **Early development:** ZenPad is an independent experimental editor, not an official Microsoft product or a complete Notepad replacement. Keep backups of important documents.

## Features

| | Feature | Description |
| :--: | --- | --- |
| <img src="assets/icons/tabs.svg" width="24" alt=""> | **Tabbed workspace** | Multiple documents, individual close controls, unsaved indicators, scrollable, drag-reorderable tabs and a subtle new-tab animation with a persistent active-tab accent. |
| <img src="assets/icons/theme.svg" width="24" alt=""> | **Native appearance** | Light, dark and system themes, layered glass-inspired colors and custom scrollbars. |
| <img src="assets/icons/search.svg" width="24" alt=""> | **Editing tools** | Find, replace, go to line, clipboard, undo/redo, match-case and whole-word options, zoom, word wrap and Markdown source formatting. |
| <img src="assets/icons/recovery.svg" width="24" alt=""> | **Local recovery** | Restore supported open documents and unsaved edits between launches. |
| <img src="assets/icons/import.svg" width="24" alt=""> | **Notepad migration** | Read supported Windows Notepad sessions without modifying the originals. |
| <img src="assets/icons/update.svg" width="24" alt=""> | **Release updates** | GitHub release checking, release notes and opt-in installer updates. |

Rust + Win32. No Electron, WebView2, .NET runtime, account or cloud synchronization. Performance targets have not yet been benchmarked.

## Download and install

| Package | Use |
| --- | --- |
| [ZenPad-Setup-x64.exe](https://github.com/zenmeowt/ZenPad/releases/latest/download/ZenPad-Setup-x64.exe) | Recommended: per-user installation, Explorer integration and built-in installer updates. |
| [ZenPad.exe](https://github.com/zenmeowt/ZenPad/releases/latest/download/ZenPad.exe) | Portable executable; updates are downloaded manually. |
| [SHA256SUMS.txt](https://github.com/zenmeowt/ZenPad/releases/latest/download/SHA256SUMS.txt) | Check release file integrity. |

Windows x64. The installer is unsigned; verify the downloaded file against the published checksum. A checksum from the same repository is not equivalent to an independent publisher signature.

To use ZenPad as your default editor, install it and choose **Open with → Choose another app → ZenPad → Always** on a text file. You can also select it under Windows **Settings → Apps → Default apps**. The optional **Open with ZenPad** context menu is available for supported text formats, sometimes under **Show more options**. ZenPad never forcibly changes your default apps.

## Workspace and settings

<img src="assets/readme-settings.svg" width="100%" alt="Illustration of ZenPad settings and update notification">

<sub>Illustrated feature overview; actual layout may differ.</sub>

The gear opens settings for theme, native font selection, word wrap, formatting visibility, previous-session recovery and import. ZenPad checks GitHub for new releases at startup; **Update now** downloads and checks the installer, saves session recovery and launches the installer after the editor exits. **Later** keeps the current version. The portable version opens the release page instead. Windows PowerShell is required for the updater. Updates install in place, remove their temporary installer and checksum after the installer exits, and clean recognized older caches on startup. Abandoned newer caches are eligible after 24 hours without changes. Failed or cancelled downloads are cleaned when possible; locked files are retried at startup. Unknown files, linked directories, document data and recovery files are excluded. End-to-end live updating still requires manual verification.

### Writing and proofing

Right-click document text (or press Shift+F10) to open a themed context menu with undo/redo, cut/copy/paste, delete, select all and dictionary suggestions for a single misspelled word. Use **Writing tools** or F7 to check the selected text or the next bounded region from the cursor, with suggestions from the installed Windows spelling dictionary. Settings includes Spell check, Autocorrect (off by default) and spelling language (System, English US, English UK). Autocorrect is conservative, operates on supported lowercase words when typing a space, and can be undone. Large documents, code-like tokens, paste and unavailable dictionaries are skipped. No text is sent to an AI service. The writing menu provides word/character/line counts, uppercase/lowercase, sentence capitalization and trailing-space trimming. The system RichEdit engine enables native live spelling underlines for plain-text tabs; availability and language follow Windows typing services. The dictionary language setting applies to explicit spelling review and ZenPad's conservative autocorrect. AI Rewrite/Summarize are intentionally excluded. Native spelling availability depends on installed Windows typing features.

### Independent windows and performance

File → New window (Ctrl+Shift+N) creates an independent workspace. Move tab to new window saves a recovery snapshot before transferring the tab; native undo history is not transferable between processes. Open saved window reopens a separate workspace, which is stored under `%LOCALAPPDATA%\\ZenPad\\workspaces`. Secondary workspaces reopen explicitly rather than all at startup. Close secondary windows before updating; settings are shared on disk, and may require a restart to synchronize. The primary session remains unchanged by opening a new window. Cursor status uses a cached logical-line index, eliminating full-document reads on idle status refresh. F6 cycles editor, tab strip and menu; Tab navigates native controls outside the editor. DPI changes rebuild fonts and layout. Run `zenpad.exe --benchmark` from a writable directory to generate `zenpad-benchmark.txt` with synthetic line-index timings. This is not a full startup or memory benchmark.

### Tab organization

Drag a tab by its title to reorder it. A blue insertion marker indicates its destination. Hold the pointer over an overflow arrow to scroll through hidden tabs during the drag; release to drop, or press Escape to cancel. Ctrl+Tab and Ctrl+Shift+Tab cycle through the workspace. Tab order, document identity and existing editor undo history are preserved during reordering.

### Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N / Ctrl+O | New tab / Open |
| Ctrl+Z / Ctrl+Y | Undo / Redo |
| Ctrl+P | Print |
| Ctrl+S / Ctrl+Shift+S | Save / Save as |
| Ctrl+Alt+S | Save all |
| Ctrl+W / Ctrl+Shift+W | Close tab / Close window |
| Ctrl+Tab / Ctrl+Shift+Tab | Next / Previous tab |
| Ctrl+F / Ctrl+H / Ctrl+G | Find / Replace / Go to line |
| F3 / Shift+F3 | Next / Previous match |
| F7 | Check spelling |
| Esc | Close search panel or return from Settings |
| Ctrl++ / Ctrl+- | Zoom |
| Alt+F4 | Close window |

### Recent files and printing

The File menu includes a bounded local list of up to eight recently opened or saved files. Clear it from Recent files, or turn history off in Settings. Font family opens the Windows font chooser (8–36 pt), and Ctrl+P opens the Windows printer dialog. Printing uses a separate black-text RichEdit snapshot; it supports the whole document or a selected range. File → Page setup configures paper, orientation and margins using Windows' native dialog; printer selections stay in the current window and margins persist locally. Print preview paginates using the selected or default printer and shows a read-only printable-area preview. Page-range printing and physical printer testing remain outstanding.

## Import from Windows Notepad

ZenPad attempts migration on first launch, merging supported open tabs into one window. Close Notepad normally first so recent edits are flushed. You can repeat the operation from **File → Import from Windows Notepad** or Settings.

Existing documents are retained, identical open documents skipped, and a local pre-import backup is written before merging. If window records are unsupported, manual import offers recovery of checksum-valid cached tabs as unsaved copies. This may include older cached tabs. Unsupported or oversized records are skipped. Notepad's undocumented formats can change; full compatibility and global settings migration are not guaranteed.

## Data and privacy

Document contents and recovery snapshots stay on your device. Startup update checks contact GitHub for release metadata; opted-in updates download release assets. No document content is uploaded by ZenPad.

- Recovery: `%LOCALAPPDATA%\ZenPad\session.bin`
- Pre-import backup: `%LOCALAPPDATA%\ZenPad\before-notepad-import.bin`
- Import diagnostics: `%LOCALAPPDATA%\ZenPad\notepad-import-report.txt`
- Panic diagnostics: `%LOCALAPPDATA%\ZenPad\crash.log`

Limits: 16 MiB per document, 64 MiB per session, 64 tabs. Recovery contains document text; disable restoration on shared accounts if needed. Saved-file edits use atomic replacement and external-change warnings, but concurrent writes remain a possible race. Encoding support includes UTF-8, UTF-8 BOM, UTF-16 LE/BE with BOM and Windows-1252 fallback. CRLF, LF and CR conversion is available; mixed endings require explicit conversion.

## Build from source

Windows x64, Rust 1.85.1, MSVC build tools and Windows SDK:

```powershell
git clone https://github.com/zenmeowt/ZenPad.git
cd ZenPad
rustup toolchain install 1.85.1 --profile minimal
cargo +1.85.1 test --locked
cargo +1.85.1 build --release --locked
.\target\release\zenpad.exe
```

For a local isolated GUI smoke test:

```powershell
Start-Process .\target\release\zenpad.exe -ArgumentList '--ui-self-test' -Wait
```

The [CI workflow](.github/workflows/build.yml) runs Linux and Windows core tests, Windows release compilation, GUI smoke tests, executable icon checks and silent installer registration/cleanup tests before publishing numbered releases. See [GitHub Actions](https://github.com/zenmeowt/ZenPad/actions) for actual results. Installer packaging uses Inno Setup.

## Performance and reliability

Text changes are coalesced into the existing 250 ms refresh cycle rather than reading the entire editor after every keystroke. Save, close, and tab-switch operations reconcile pending changes; recovery checkpoints remain periodic (approximately five seconds) and atomic. The status bar reuses the UI font and caches line metrics; minimized windows skip status refresh work. This reduces unnecessary work, but does not eliminate the cost of copying or laying out a large document.

Recovery keeps one validated previous snapshot per workspace, rotated on the first checkpoint, at most once per minute during editing, and on normal close. If the current snapshot is missing or malformed, ZenPad attempts to restore the previous one and quarantines malformed files with unique .bak names. Unreadable recovery files stop startup rather than being silently replaced. Disabling session restoration clears the current and previous snapshot on a successful checkpoint. Existing quarantined and pre-import backups remain untouched. Recovery snapshots contain document contents and can use up to twice the existing 64 MiB session budget per workspace (excluding manual backups and quarantined files). The original ZP01 format is unchanged.

From a writable directory, run `zenpad.exe --ui-benchmark` to produce `zenpad-ui-benchmark.txt`. It uses a fresh synthetic workspace, samples startup-to-first-paint, one-second idle CPU/working set/private bytes, and document load and 32 native insertions with coalesced synchronization. No actual documents are opened, no network request is made and the synthetic workspace is removed on normal exit. CI runs this benchmark and prints the report. Timings are environment-dependent and not claimed as performance guarantees.

## Current limitations

ZenPad uses the system RichEdit engine (msftedit.dll) in plain-text mode, keeping file and recovery formats intact. Word wrap changes in place, and undo/redo is multi-level. Horizontal scrollbar extent is measured and very long lines still need verification. Markdown source editing is unchanged; View → Markdown preview shows a read-only rendering of headings, basic emphasis, lists, quotes and code in a native RichEdit view. Unsupported syntax stays literal; no HTML, external images, or executable links are loaded. Search is literal with optional case matching and whole-word filters (Unicode lowercase comparison, not full Unicode case folding or regex). The default custom title bar uses an opaque layered tint. Enable Settings → System title bar and restart the window for native Windows caption controls and system Mica backdrop requests on supported Windows 11 versions. The client editor remains opaque. Full Notepad parity, AI-powered rewriting (intentionally omitted), round-trip visual Markdown editing and Snap Layout hover on the custom caption are not implemented. Native-frame Snap Layout and Mica appearance depend on Windows support and settings. System file pickers use native Windows UI. Physical UI testing and live updates remain outstanding. The document index benchmark is available with --benchmark; the isolated Windows UI benchmark is available with --ui-benchmark.

## Contributing

Report reproducible bugs via [Issues](https://github.com/zenmeowt/ZenPad/issues). Include ZenPad version, Windows build and steps to reproduce. Screenshots and counts-only diagnostics are helpful; remove private document content before sharing. Pull requests are welcome.

## Credits and license

Original ZenPad icon and interface illustrations are included in this repository. Notepad cache-format reference: [Notepad State Library](https://github.com/ogmini/Notepad-State-Library#information). Licensed under the [MIT License](LICENSE). Not affiliated with Microsoft.
