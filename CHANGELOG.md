# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.2] — 2026-08-10

### Added

- **Right-click a file or folder in any result list to open its containing folder** in the system file manager, with the item selected. The menu also offers "Copy full path". Implemented against the opener plugin's Rust API rather than by granting the frontend the plugin's command, so the UI still holds no permission that reaches the filesystem on its own.
- The webview's built-in context menu (Reload, Inspect) no longer appears anywhere in the app.

## [0.1.1] — 2026-08-09

### Fixed

- **macOS builds reported as "damaged" and refusing to open.** The bundle shipped with only the linker's executable-level ad-hoc signature and no bundle seal, so `codesign --verify` failed with "code has no resources but signature indicates they must be present" and Gatekeeper rejected the app outright. Release builds are now ad-hoc signed at the bundle level, which turns this into an ordinary unsigned-app prompt that can be dismissed.
- Install instructions said to right-click → *Open* on macOS. That has not bypassed Gatekeeper since macOS 15; the documented path is now `xattr -cr` or *System Settings → Privacy & Security → Open Anyway*.
- The download table listed bundle names guessed from the crate name (`file-sieve_*`). Tauri names them after `productName`, so they are `FileSieve_*`.

## [0.1.0] — 2026-08-09

First release.

### Added

- Duplicate detection across six dimensions: identical content, identical name, similar name, same name with any extension, identical size, and visually similar images.
- `any` / `all` combination semantics for those dimensions.
- Three-stage content comparison — group by size, 8 KiB sample hash, then full BLAKE3 on survivors — parallelised with Rayon.
- Perceptual image matching (64-bit dHash) with an adjustable Hamming-distance tolerance.
- Space analysis: largest files, folder sizes aggregated up the tree, and a breakdown by extension.
- Deletion to the system trash by default, with a dry-run mode and a typed confirmation for permanent deletion.
- Five keep rules (newest, oldest, shallowest path, deepest path, first alphabetically) for auto-selecting everything but one file per group.
- Hard-link detection on Unix; linked files are labelled and excluded from auto-selection.
- Protected system paths that are refused outright.
- JSON Lines operation log in the app data directory, openable from the app.
- Restore-from-trash on Windows and Linux.
- Scan filters: hidden files, symlink following, min/max size, max depth, glob excludes, extension allowlist.
- English and 简体中文 interfaces, auto-detected and switchable at runtime.
- Installers for macOS (dmg), Windows (NSIS) and Linux (deb, rpm, AppImage), built in CI.

[Unreleased]: https://github.com/liczha/FileSieve/compare/v0.1.2...HEAD
[0.1.2]: https://github.com/liczha/FileSieve/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/liczha/FileSieve/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/liczha/FileSieve/releases/tag/v0.1.0
