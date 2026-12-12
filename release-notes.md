# What's new in ZenPad v0.1.14

- Automatically remove updater-owned installers and checksum files after the installer exits.
- Clean older recognized update caches on startup and abandoned newer downloads after a 24-hour grace period.
- Clean failed downloads and cancelled updates without touching documents, settings or recovery data.
- Skip unknown files, linked directories and locked files; keep in-place upgrades.
- Add Windows tests for cache cleanup and session preservation.

Experimental release. Unsigned binaries. Live update installation requires manual verification.
