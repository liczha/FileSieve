# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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

[Unreleased]: https://github.com/liczha/FileSieve/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/liczha/FileSieve/releases/tag/v0.1.0
