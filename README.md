<div align="center">

<img src="assets/icon.png" width="112" alt="FileSieve">

# FileSieve

**Find duplicates. Reclaim space. Delete nothing by accident.**

A cross-platform desktop app that compares every file in a folder across several
independent dimensions — exact content, file name, size, visual similarity — and
helps you remove the copies you do not need.

[简体中文](README.zh-CN.md) · [Product spec](docs/product-spec.md) · [Architecture](docs/architecture.md) · [Roadmap](docs/roadmap.md)

[![CI](https://github.com/liczha/FileSieve/actions/workflows/ci.yml/badge.svg)](https://github.com/liczha/FileSieve/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

<img src="assets/screenshot-en.png" width="820" alt="The comparison dimensions FileSieve can group files by">

</div>

---

## Why another duplicate finder

Most of them answer one question: *are these two files byte-identical?* That is
the easy case. The files that actually clutter a disk are the near-misses —
`report.pdf` and `Report (1).pdf`, the same photo exported twice at different
quality, a song ripped as both WAV and MP3.

FileSieve lets you pick which notion of "the same" you mean, combine several,
and see exactly what each one matched before anything is deleted.

## What it does

### Duplicate detection, on your terms

| Dimension | What it matches | Notes |
| --- | --- | --- |
| **Identical content** | Byte-for-byte identical files | Size → 8 KiB sample → full BLAKE3. The only dimension that is always safe to trust. |
| **Similar name** | `report.pdf` = `Report (1).pdf` = `report copy.pdf` | Ignores case, `(n)` suffixes, and `copy` / `副本` markers. |
| **Identical name** | Same file name, case sensitive | Finds the same file scattered across folders. |
| **Same name, any extension** | `song.wav` and `song.mp3` | Useful for re-encoded media. |
| **Identical size** | Same byte length | Weak alone; pair it with a name dimension. |
| **Visually similar images** | The same photo re-encoded, resized or recompressed | 64-bit perceptual hash (dHash) with an adjustable tolerance. |

Combine them with **any** (union — cast a wide net) or **all** (intersection —
only files that satisfy every selected dimension).

### Space analysis

Largest files, largest folders and a breakdown by file type, each with a
proportional bar. Select anything from the list and clean it up in the same
flow as duplicates.

### Checking a file before you delete it

Right-click any file or folder in either view to **open its containing folder**
in Finder / Explorer / your Linux file manager, with the item already selected —
or to copy its full path. Deciding which of three identical-looking files to
keep usually means looking at where it lives.

### Safety, because this app deletes things

- **System trash by default.** Permanent deletion is opt-in and requires typing `DELETE`.
- **Dry run.** Get the full report with nothing removed.
- **Hard-link aware.** Files sharing storage via a hard link are labelled and never auto-selected — deleting them frees nothing.
- **Keep rules.** Auto-select everything except the newest / oldest / shallowest / alphabetically first file in each group.
- **Protected locations.** `/System`, `/usr`, `C:\Windows` and friends are refused outright.
- **Operation log.** Every run appends JSON Lines to the app data directory, openable from the app.
- **Restore.** One click back out of the trash on Windows and Linux. (macOS has no scriptable "Put Back"; use Finder.)

## Install

Download the installer for your platform from the
[latest release](https://github.com/liczha/FileSieve/releases/latest):

| Platform | File | Size |
| --- | --- | --- |
| macOS (Apple Silicon) | `FileSieve_0.1.2_aarch64.dmg` | 2.4 MB |
| macOS (Intel) | `FileSieve_0.1.2_x64.dmg` | 2.6 MB |
| Windows | `FileSieve_0.1.2_x64-setup.exe` | 1.8 MB |
| Linux (Debian/Ubuntu) | `FileSieve_0.1.2_amd64.deb` | 2.9 MB |
| Linux (Fedora/RHEL) | `FileSieve-0.1.2-1.x86_64.rpm` | 2.9 MB |
| Linux (any) | `FileSieve_0.1.2_amd64.AppImage` | 80 MB |

The AppImage is large because it carries its own WebKit runtime. Prefer the
`.deb` or `.rpm` if your distribution takes one — they use the system WebKit.

Releases are ad-hoc signed but **not notarized**, so Gatekeeper blocks the
first launch:

- **macOS** — drag the app to Applications, then run:

  ```bash
  xattr -cr /Applications/FileSieve.app
  ```

  Or open it once, then go to *System Settings → Privacy & Security* and click
  **Open Anyway**. On macOS 15 and later, right-click → *Open* no longer
  bypasses Gatekeeper.

- **Windows** — SmartScreen → *More info* → *Run anyway*.

Notarization needs a paid Apple Developer account; see the
[roadmap](docs/roadmap.md).

## Build from source

Requires [Node.js 20+](https://nodejs.org), [Rust](https://rustup.rs) and the
[Tauri system dependencies](https://tauri.app/start/prerequisites/) for your OS.

```bash
git clone https://github.com/liczha/FileSieve.git
cd FileSieve
npm install
npm run tauri dev     # run in development
npm run tauri build   # produce an installer in src-tauri/target/release/bundle
```

Tests and lints:

```bash
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
npm run typecheck
```

## How it works

The UI is React + TypeScript; everything that touches the filesystem is Rust.
Duplicate detection runs a three-stage funnel so that a folder of large files
does not mean reading every byte:

1. **Group by size.** A file with a unique length cannot have a content duplicate, and costs zero I/O to rule out.
2. **Sample hash.** Survivors are fingerprinted on their first and last 4 KiB plus their length.
3. **Full hash.** Only the remaining candidates are read end to end (BLAKE3, parallelised across cores with Rayon).

Grouping across multiple dimensions uses a disjoint-set forest for *any* and a
composite key for *all*. See [docs/architecture.md](docs/architecture.md).

## Privacy

FileSieve makes no network requests. It has no telemetry, no analytics and no
update check. File paths never leave your machine; the only thing it writes
outside the folder you point it at is its own operation log.

## Contributing

Issues and pull requests are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md).
Translations are especially welcome: add one file under `src/i18n/`, and the
type checker will tell you exactly which keys are missing.

## License

[MIT](LICENSE)
