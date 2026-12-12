# What's new in ZenPad v0.1.22

- Coalesce native text-change notifications instead of copying entire documents per keystroke.
- Flush pending edits before recovery and document operations; reuse status fonts and cache line metrics.
- Keep one validated previous recovery snapshot per workspace, quarantine malformed snapshots, and restore from the previous snapshot when needed.
- Add an isolated Windows UI benchmark for startup, idle CPU and memory, large-document loading and typing/synchronization.
- Preserve document formats, RichEdit, existing workflows and no-AI/no-telemetry design.

Recovery rotation adds one bounded snapshot per workspace. Physical UI responsiveness and end-to-end update behavior still require desktop testing. Experimental release; unsigned binaries.
