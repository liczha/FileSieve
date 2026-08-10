# Architecture

## Layout

```
FileSieve/
├── src/                     React + TypeScript UI
│   ├── api.ts               typed wrappers over the Tauri command surface
│   ├── types.ts             mirror of src-tauri/src/model.rs
│   ├── i18n/                en.ts defines the key set; every locale is checked against it
│   └── components/          ScanPanel, DuplicatesView, SpaceView, ConfirmDialog
├── src-tauri/
│   ├── src/
│   │   ├── model.rs         serde types crossing the boundary
│   │   ├── scan.rs          directory walk + metadata
│   │   ├── hash.rs          BLAKE3 (exact) and dHash (perceptual)
│   │   ├── dedupe.rs        grouping across dimensions
│   │   ├── sizes.rs         space aggregation
│   │   ├── actions.rs       deletion, guards, logging, restore
│   │   └── lib.rs           Tauri commands and cached state
│   ├── tests/end_to_end.rs  full pipeline over a real directory tree
│   └── capabilities/        permission grants (deliberately tiny)
└── scripts/generate-icon.mjs  the icon, as code
```

## The boundary

The UI has **no filesystem permission at all**. `capabilities/default.json`
grants exactly `dialog:allow-open` (the folder picker) and
`opener:allow-open-path` (opening the log in the OS default handler). Every
read, hash and delete happens in Rust behind a typed command.

This is a deliberate blast-radius decision: a compromised npm dependency can
render whatever it likes, but it cannot enumerate or delete files.

"Open containing folder" follows the same rule. It could have been done by
granting the UI `opener:allow-reveal-item-in-dir`, which would let any script in
the page ask the OS to open any path. Instead the app calls
`tauri_plugin_opener::reveal_item_in_dir` from its own Rust command, so the
permission set is unchanged and the path still has to come from a scan result.

## Data flow

```
choose folder
     │
     ▼
scan_folder ──► Vec<FileEntry> cached in AppState (Arc, cheap to clone)
     │                    │
     │                    ├──► analyze_sizes ──► SizeReport
     │                    │
     │                    └──► find_duplicates ──► DuplicateReport (also cached)
     │                                                   │
     │                                                   ▼
     │                                          suggest_deletions(keep rule)
     │                                                   │
     └──────────────────────────────────────────► delete_files ──► DeleteReport
                                                          │
                                                          ▼
                                              operations.jsonl (append only)
```

One scan feeds every analysis. Changing dimensions, keep rules or tabs never
re-walks the disk — only an explicit rescan does.

## Duplicate detection

### The three-stage funnel

Content comparison is the expensive dimension, so it is staged:

| Stage | Cost | What it eliminates |
| --- | --- | --- |
| 1. Group by size | 0 I/O | Any file with a unique byte length. Typically most of the tree. |
| 2. Sample hash | 8 KiB per file | Same-size files that differ in their head or tail — almost all false pairs. |
| 3. Full BLAKE3 | Whole file | Nothing; this is the ground truth for the survivors. |

Stages 2 and 3 run under Rayon, so hashing scales with cores. The sample hash
mixes the file length into the digest so that a short file cannot collide with
a prefix of a longer one.

### Combining dimensions

Each dimension yields a **key** per file — content digest, file name,
normalised stem, size — except image similarity, which yields **pairs** because
"within 8 bits of Hamming distance" is not an equivalence relation.

- **`all` (intersection)** builds one composite key per file by concatenating every selected dimension's key, then groups on it. A file missing any component is dropped, which is correct: it cannot satisfy every dimension. If image similarity is also selected, each composite bucket is then refined by visual clustering.
- **`any` (union)** unions files into a [disjoint-set forest](https://en.wikipedia.org/wiki/Disjoint-set_data_structure) — same key on any dimension, or within the perceptual threshold, means same set.

Groups smaller than two files are discarded at the end of both paths.

### Name normalisation

`normalize_stem` lowercases and repeatedly strips copy markers: trailing `(n)`
and `（n）`, `copy` / `- Copy` / `_copy`, and the Chinese `副本` / `的副本` /
`复制` forms. It loops because file managers stack them (`foo copy (2)`).

It is deliberately conservative. A trailing `_2` or ` 2` is **not** stripped:
`chapter 2` is far more often a real name than a copy marker, and a
false merge here is worse than a missed one.

### Perceptual hashing

64-bit dHash: the image is resized to 9×8 greyscale and each pixel compared
with its right-hand neighbour, giving 64 gradient-direction bits. Robust to
re-encoding, rescaling and mild colour shifts.

Pair-finding is O(n²) over image files only, parallelised with Rayon. This is
comfortable into the tens of thousands of images; a BK-tree is the next step if
that stops being true.

## Safety model

Everything in `actions.rs` is built around the assumption that the user will
eventually select something they did not mean to.

- `refusal_reason` rejects directories, missing paths, filesystem roots, and a per-platform list of protected prefixes (`/System`, `/usr`, `C:\Windows`, …) before anything is touched.
- A single bad path never aborts the run; per-path results land in `outcomes` so a 500-file cleanup survives one unreadable file.
- The log is JSON Lines, appended: a crash mid-run still leaves a readable file, and the log can grow forever without rewriting.
- A failure to write the log is never reported as a failure to delete.
- Hard-linked group members are labelled and excluded from `suggest_deletions`.

## Cross-platform notes

| Concern | macOS | Windows | Linux |
| --- | --- | --- | --- |
| Hard-link detection | `dev`+`ino` via `MetadataExt` | not detected (needs an open handle per file — too expensive at scan time) | `dev`+`ino` |
| Restore from trash | not supported; Finder's "Put Back" is not scriptable | `trash::os_limited` | `trash::os_limited` |
| Bundle | `.app`, `.dmg` | `.exe` (NSIS) | `.deb`, `.rpm`, `.AppImage` |

Where a capability is missing, the code returns an explicit error rather than
silently doing nothing.

## Adding a dimension

1. Add a variant to `model::Dimension` and the matching string in `types.ts`.
2. Return a key for it from `dedupe::key_for` — or, if it is a similarity rather than an equality, produce pairs like `similar_image_pairs` does and union them.
3. Add a code to `dimension_code`.
4. Add label + help keys to `i18n/en.ts`; the type checker will demand them in every other locale.
5. Add an entry to the `DIMENSIONS` array in `DuplicatesView.tsx`.
