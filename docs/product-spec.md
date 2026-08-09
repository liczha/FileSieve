# FileSieve — Product Spec

Status: v0.1 (MVP shipped) · Last updated: 2026-08-09

## 1. The problem

Disks fill up with two kinds of waste, and existing tools handle only one well.

**Redundant copies.** People duplicate files by downloading twice, by copying a
folder "just in case", by exporting the same photo at two qualities, by syncing
the same directory through two different services. Classic duplicate finders
detect only byte-identical files, so they miss most of this: a re-encoded photo
is not byte-identical to its original, and `Report (1).pdf` is a different
sequence of bytes the moment anyone edits it.

**Unknown bulk.** The user knows the disk is full but not what filled it. Disk
usage analysers answer this, but they live in a separate app from the duplicate
finder, so cleaning up means switching tools mid-task.

**And the thing both categories get wrong:** they make deletion easy and
reversal hard. A cleanup tool that loses one irreplaceable file has done more
damage than the disk space was worth.

## 2. Who it is for

| Persona | Situation | What they need |
| --- | --- | --- |
| **Photographer / creator** | 500 GB of exports, many near-identical | Perceptual matching, keep-the-largest, per-group review |
| **Developer** | Repos, build artefacts, container layers | Glob excludes, extension filters, folder-size ranking |
| **Ordinary user with a full laptop** | Downloads folder from 2019 onward | One button, sane defaults, an obvious undo |

The common thread: they all want to be *shown* what will happen before it does.

## 3. Product principles

1. **Never destroy by default.** Trash, not `unlink`. Dry run available everywhere. Permanent deletion is a deliberate, typed-confirmation act.
2. **Explain every match.** Each group states which dimension matched it. A user who cannot tell why two files were grouped cannot judge whether deleting one is safe.
3. **The user defines "same".** Six dimensions, freely combined, rather than one hardcoded definition.
4. **Fast on real data.** A 100 GB folder must not mean reading 100 GB.
5. **No network, ever.** No telemetry, no update pings. Verifiable in the source.
6. **Bilingual from day one.** Chinese and English are both first-class, not one translated after the fact.

## 4. Scope

### Shipped in v0.1

**Scanning** — recursive walk with filters: hidden files, symlink following,
min/max size, max depth, glob excludes, extension allowlist. Errors (permission
denied, broken links) are surfaced rather than swallowed. Zero-byte files are
always excluded from duplicate analysis, since every empty file "matches" every
other one.

**Duplicate detection** — six dimensions (see the README table), combined with
union or intersection semantics. Content hashing runs a three-stage funnel:
group by size, then an 8 KiB head+tail sample hash, then full BLAKE3 on
survivors only, parallelised across cores.

**Space analysis** — top 100 files, folder sizes aggregated up the tree to a
depth of 3, and a breakdown by extension, each with proportional bars.

**Safe deletion** — trash by default; dry run; hard-link detection; five keep
rules for auto-selection; protected system paths; JSON Lines operation log;
restore-from-trash on Windows and Linux.

**Bilingual UI** — English and 简体中文, auto-detected from the OS locale,
switchable at runtime. The key set is type-enforced, so an incomplete
translation fails the build rather than silently showing English.

### Explicitly out of scope for v0.1

- Deleting or moving **folders** (only files). Folder operations need their own confirmation model.
- Moving/renaming files. Delete is the only mutation.
- Cloud storage, network drives as a first-class target (they work, but are untested and slow).
- Scheduled or background scanning.
- Audio/video perceptual matching (see roadmap).

## 5. Key design decisions

### Why "reclaimable" is a conservative number

For a group of *n* files, the reported reclaimable size is
`total − largest`, i.e. what you free if you keep the biggest file. For exact
content duplicates all sizes are equal so this is exact; for name-based groups
where sizes differ, it is the floor. Reporting the optimistic number
(`total − smallest`) would overstate the benefit of the risky dimensions, which
is exactly the wrong bias for a deletion tool.

### Why hard links are excluded from auto-selection

Two paths sharing an inode are one file with two names. Deleting one frees
nothing, and the user probably created the link on purpose. Hard-linked members
are labelled in the UI and permanently excluded from keep-rule selection —
though the user can still tick them manually.

### Why the perceptual hash is dHash, not pHash

dHash (gradient direction across a 9×8 greyscale reduction) is ~20× cheaper
than a DCT-based pHash and empirically just as good at the case that actually
matters here: the same image re-encoded or rescaled. The default tolerance of 8
bits out of 64 was chosen to catch re-exports at a different quality without
pulling in merely similar photos; above ~16 the false-positive rate climbs
sharply.

### Why the frontend never touches the filesystem

The Tauri capability set grants exactly two permissions: open a folder picker,
and open a path in the OS default handler. There is no JS filesystem
permission at all. Every read, hash and delete happens in Rust behind a typed
command. This means a supply-chain compromise of an npm dependency cannot
delete the user's files.

## 6. Success criteria

| Metric | Target for v1.0 |
| --- | --- |
| Scan throughput | ≥ 20k files/s metadata walk on SSD |
| Content dedup on 50k files / 100 GB | < 60 s when < 10% are size-collision candidates |
| Reported false deletions | Zero. Any single confirmed case is a release blocker. |
| Cold start to first result | < 5 s for a typical Downloads folder |
| Install size | < 15 MB per platform |

## 7. Competitive positioning

| Tool | Strength | What FileSieve does differently |
| --- | --- | --- |
| dupeGuru | Mature, fuzzy name matching | Actively maintained; native perf; space analysis in the same app |
| Czkawka | Very fast, Rust, many modes | Simpler, opinionated safety model; bilingual; smaller surface |
| DaisyDisk / WizTree | Excellent space visualisation | Adds duplicate detection and actual cleanup |
| macOS "Optimize Storage" | Zero setup | Cross-platform, transparent about what it will delete |

The gap FileSieve targets: **multi-dimensional matching plus space analysis in
one app, with a safety model you can audit.**

## 8. Open questions

- Should "same name, any extension" default to off? It is the highest-noise dimension. (Currently off; only "identical content" is on by default.)
- Is a treemap worth the complexity over ranked bars, or is it decoration?
- Should the operation log support a true `undo` that re-links from trash on macOS via a shim, or is "open Finder" honest enough?
