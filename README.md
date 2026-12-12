# ZenPad

An independent native Windows text editor inspired by modern Windows 11 Notepad. Rust + Win32, no Electron, WebView, .NET runtime, telemetry; release checks use GitHub. This is an **experimental first source preview**, not a claim of full Notepad parity.

## Features in source

- Dark/light editor, integrated native tab/title bar, compact formatting controls, custom caption buttons, status bar and native dialogs.
- Original multi-resolution ZenPad icon embedded in the executable, window and setup program; vector reference in `assets/ZenPad.svg`.
- Multiple documents, tab scrolling, keyboard/menu reordering, unsaved indicators, new/open/save/save as/close, drop files, and command-line file opening.
- Native text selection, clipboard, undo, wrap, zoom, monospace/Segoe UI font, case-sensitive find/replace and go-to-line.
- Markdown **source** formatting: headings, bullets, bold, italic, strike, links, table template.
- UTF-8, UTF-8 BOM, UTF-16 LE/BE with BOM, Windows-1252 fallback. CRLF/LF/CR selection. Mixed endings are detected and must be explicitly converted before saving.
- Bounded local session recovery, UTF-16 selection offsets, per-tab text controls, single-instance guard, atomic saves and warning on detected external change.
- Explorer file associations and optional Open with ZenPad right-click verb for supported text formats; second launches forward paths to the existing tabbed instance.
- Portable binary and optional per-user Inno Setup installer build workflow. The main branch publishes a numbered experimental public release marked Latest after successful CI. Earlier preview releases remain available. Existing release assets are not overwritten.

## Build

On Windows x64 with Rust 1.85.1 and MSVC Build Tools installed:

```powershell
cargo +1.85.1 test --locked
cargo +1.85.1 build --release --locked
Start-Process .\target\release\zenpad.exe -Wait
```

GitHub Actions runs core tests on Windows and Ubuntu, compiles Windows native code, invokes a noninteractive executable self-test, and prepares installer/portable artifacts when successful. No compiler was available when the source was authored. Do not treat this as a verified release; inspect the actual CI run and perform Windows manual tests first.

## Settings and Notepad migration

The gear opens a dedicated settings view. It supports system/light/dark appearance, Mica, Consolas/Segoe UI, four font styles, size, word wrap, formatting toolbar visibility and startup recovery. Tabs have individual close buttons. File includes New Markdown tab and Save all.

On the first launch after installation or upgrade to a migration-capable version, ZenPad automatically attempts to import all supported active Notepad windows into a single tabbed session. It records completion only after a successful migration; if no supported records are available, it retries on a future launch. For the most recent edits, close Notepad normally first. You can manually repeat migration using **Settings → Import from Windows Notepad** or **File → Import from Windows Notepad**. It does not continually synchronize or reopen closed imported tabs after a successful migration. ZenPad reads current-user active WindowState records and matching TabState records only, validates CRC32 and bounded UTF-16 edits, and imports supported documents in window/tab order. Existing documents are retained; identical open documents are skipped and conflicting paths are recovered as unsaved copies. Before importing, ZenPad writes a local backup of its own session to `before-notepad-import.bin`. Original Notepad data is never changed. Imported saved-file edits require confirmation before overwriting. Import preserves the existing ZenPad wrap setting and skips documents that cannot be loaded into a native edit control. An in-progress marker prevents automatic crash/retry loops; manual import remains available.

Format reference: [Notepad State Library](https://github.com/ogmini/Notepad-State-Library#information). The parser is independently implemented from the documented format. Notepad uses undocumented and changing formats; unsupported, invalid or oversized records are skipped. Notepad 11.2609.11.0 has not been tested with actual user records. Global application-hive settings, recent history, spellcheck, autocorrect, AI writing tools, multiple independent windows, printing and full rich Markdown editing remain unsupported. No deleted-tab recovery is attempted.

## Glass appearance and scrolling

ZenPad uses a cool-tinted layered interface, not true desktop blur. Native DWM backdrop and extended caption drawing are disabled to prevent duplicate controls. Toggle **Settings → Glass appearance** for a solid or layered tint. The document stays opaque. Local Rust panic source locations (not document text) are recorded in `%LOCALAPPDATA%\ZenPad\crash.log` when possible. Native UI smoke testing uses only synthetic documents in an isolated temporary directory.

The vertical scrollbar uses a slim rounded thumb that expands on hover, supports dragging and page clicks, and follows the native EDIT control's scroll position. It is hidden visually when the document fits. The horizontal scrollbar remains the native Windows scrollbar when word wrap is disabled. Status text and editor color handling use a separate paint palette to prevent reentrant updates from falling back to light system colors.

## Windows file associations

Install with `ZenPad-Setup-x64.exe`. To make it the default editor for a file type, right-click a file, choose **Open with → Choose another app → ZenPad → Always**, or use **Settings → Apps → Default apps → ZenPad**. Choose each extension individually. The optional **Open with ZenPad** context-menu command is registered for text formats; on Windows 11 it may appear under **Show more options**. No default app is overwritten automatically. The portable executable can be selected manually with Open with but does not register the installer integration. The installer removes its own registrations on uninstall.

## Recovery and data protection

Recovery snapshots are local in `%LOCALAPPDATA%\ZenPad\session.bin`, including open document contents; do not enable restoration on a shared account if those contents are sensitive. Turning restoration off stores settings only and prompts before closing unsaved tabs at exit. Document contents never leave the app. The optional update workflow contacts GitHub for release metadata and binaries. Files are limited to 16 MiB, recovery to 64 MiB and tabs to 64. If recovery cannot be saved, the app warns before closing. Temporary save files are created beside the destination and atomically renamed. External edits are checked before overwriting, but simultaneous writes by another program remain a possible race. A recovered dirty document prompts before overwriting an existing file.

## Known gaps / manual verification

The screenshot is a layout reference, not a pixel-identical reproduction. The integrated custom native title bar intentionally omits Windows 11 Snap Layout hover integration; native popup menus may not fully match dark mode. Formatting controls edit Markdown source, not visual rich text. No drag-to-reorder, multi-window drag, visual rich Markdown editing, redo stack, spellcheck, line-number gutter, automatic system-theme following, arbitrary font picker, full ANSI code-page selection, search regex/case-insensitive mode, or unlimited/virtualized large-file editing. No Copilot/account/cloud features. Native edit controls may normalize line endings internally; selection column is based on control offsets, including wrapping. Changing word wrap recreates the editor and loses undo history. Windows CI checks compilation, core tests, the embedded icon and silent installer registration/cleanup. Interactive GUI, multi-launch handoff, default selection, Mica composition, scroll interactions and actual appearance remain manual verification items. Scrollbar geometry has portable unit tests. RAM/startup goals are not measured.

### Manual acceptance checks

1. Launch with no files, open two text documents and switch tabs; check dirty labels, Unicode, selection, copy/paste and save cancellation.
2. Check all supported encodings and line ending conversions with a hex editor; confirm mixed endings require confirmation and external changes warn.
3. Change themes, zoom, wrap and fonts; check tabs, keyboard shortcuts, find/replace, go-to-line, narrow windows and high DPI.
4. Kill the application after a snapshot and reopen; verify recovery, restoration-off behavior, and no loss on save errors.
5. Inspect Task Manager while idle and editing a large document. Check release size, startup, RAM and CPU. Test installer and uninstall under a standard user account.

License: MIT. ZenPad is not affiliated with Microsoft.

## Theme-consistent popups and import fallback (0.1.6)

File/Edit/View and status menus and normal application-owned confirmations use a custom native themed popup. System file picker dialogs and emergency startup errors can still use Windows UI. The frame suppresses legacy nonclient painting, and status text is rendered directly. If active window records cannot be decoded, manual import can explicitly recover checksum-valid tab-cache records as unsaved copies; this may include older cached tabs. Automatic import does not use this fallback. A counts-only report is written to `%LOCALAPPDATA%\\ZenPad\\notepad-import-report.txt` when the cache directory is readable. The current Notepad version is not guaranteed compatible.

## Mouse-wheel routing (0.1.7)

Vertical wheel messages targeted at the main window or its children are routed once to the active editor or Settings. The editor uses its native line-scroll operation, respecting the Windows wheel-lines preference (including page scrolling and zero lines). Partial wheel deltas accumulate by target. The smoke test posts wheel messages to the editor, custom scrollbar and Settings row and asserts that scroll positions actually change. Horizontal wheel/gesture support is not changed.

## Tab overflow and resize (0.1.8)

The tab-strip arrows and mouse wheel browse hidden tabs independently of selection. Selecting a tab or using keyboard tab navigation reveals the active tab. Window resize events coalesce into deferred layouts; minimized windows do not reposition children, and restored layouts invalidate the complete client area and child controls without copying old pixels. The Windows smoke test exercises overflow browsing, maximize, restore and minimize transitions; pixel-level appearance still needs desktop verification.

## Rendering and wrapping (0.1.9)

Tab scrolling only lays out the tab strip. Custom parent and button painting uses bounded offscreen GDI buffers, and child moves invalidate changed regions rather than copying stale pixels. The vertical scrollbar has its own gutter instead of covering a system scrollbar. The unwrapped horizontal scrollbar remains a Windows control, with best-effort theme styling. Window edge hit testing extends through custom buttons; minimum size is 640×360 logical pixels. Word wrap preserves text, selection and a top-visible character anchor when recreating native EDIT controls, and line/column status counts document lines rather than visual wrap lines. Native EDIT wrapping still differs from Notepad's RichEdit engine, and rebuilding controls clears native undo history. Smoke tests check reflow and text/selection invariance; pixel-level appearance requires desktop verification.

## Unified tab strip and scrollbars (0.1.10)

The tab strip is one double-buffered native child surface; wheel scrolling changes the visible tab snapshot without moving per-tab controls. Close buttons, overflow arrows, new tab and hover states are drawn in that surface. Existing keyboard shortcuts remain available. Both document scrollbars are custom rounded controls, with native horizontal and vertical scrollbar styles removed. Unwrapped horizontal movement uses the classic EDIT control's native character scrolling and measured line widths; exact proportional-font and very long line behavior remains limited by EDIT. A Windows smoke test checks real tab close clicks, wheel navigation, absence of native scrollbar styles, ordinary word wrapping and horizontal movement. The preceding 0.1.9 release did not publish because the Windows long-line wrapping test failed.

## Search panels and updates (0.1.11)

Find, Replace and Go to Line have separate labeled, theme-aware layouts, keyboard actions and inline feedback. Go to Line addresses logical document lines. View and Settings include Check for updates; startup checks GitHub once asynchronously. New releases display a plain-text summary and Update now/Later. Installer copies download the versioned setup and SHA256SUMS, verify the installer, save recovery and restart via the installer. Portable copies open the release page. Release assets are unsigned: checksums from the same repository detect corruption but do not establish independent publisher identity. Automatic checks fail quietly; no text contents are uploaded. The updater requires Windows PowerShell and does not force close the running editor. End-to-end installation and visual parity require manual verification.
