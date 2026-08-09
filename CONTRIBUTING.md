# Contributing · 贡献指南

Thanks for taking the time. / 感谢你花时间参与。

English below is mirrored in 简体中文 after each section.

## Getting set up

You need [Node.js 20+](https://nodejs.org), [Rust](https://rustup.rs) and the
[Tauri system dependencies](https://tauri.app/start/prerequisites/) for your OS.

```bash
npm install
npm run tauri dev
```

Before opening a pull request:

```bash
cargo test   --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo fmt    --manifest-path src-tauri/Cargo.toml --check
npm run typecheck
```

CI runs exactly these on macOS, Windows and Linux.

> **环境准备**：需要 Node.js 20+、Rust，以及对应系统的 Tauri 环境依赖。
> 提 PR 之前请跑上面四条命令；CI 在三个平台上跑的就是它们。

## The one rule that matters

**This app deletes files.** Any change to `src-tauri/src/actions.rs`, to
`suggest_deletions`, or to anything that decides which files are selected,
needs a test that demonstrates the safe behaviour. Pull requests that widen
what gets auto-selected without a test will be asked for one.

If you are unsure whether a change affects deletion safety, it does. Add the
test.

> **唯一一条硬性规则**：这是个会删文件的应用。
> 任何改动到 `src-tauri/src/actions.rs`、`suggest_deletions`，
> 或者任何决定"哪些文件被勾选"的逻辑，都必须附带一个证明其安全行为的测试。
> 扩大自动勾选范围却没有测试的 PR，会被要求补上。
> 如果你拿不准某个改动会不会影响删除安全性——它会。请加测试。

## Adding a translation

1. Copy `src/i18n/en.ts` to `src/i18n/<locale>.ts` and translate the values.
2. Register it in the `DICTIONARIES` map in `src/i18n/index.tsx` and add an `<option>` in `src/App.tsx`.
3. Run `npm run typecheck` — it will list every key you missed. An incomplete translation fails the build rather than silently falling back to English, which is deliberate.

Translate meaning, not words. `deleteDoneDry` in particular reads badly if
translated literally.

> **添加翻译**：把 `src/i18n/en.ts` 复制为 `src/i18n/<语言>.ts` 并翻译值，
> 在 `src/i18n/index.tsx` 的 `DICTIONARIES` 里注册，再在 `src/App.tsx` 加一个 `<option>`。
> 然后跑 `npm run typecheck`，它会列出你漏掉的每一个键。
> 翻译不完整会导致构建失败而不是静默回退英文——这是有意为之。
> 请翻译意思而不是字面，尤其 `deleteDoneDry` 直译会很别扭。

## Adding a comparison dimension

See [docs/architecture.md](docs/architecture.md#adding-a-dimension) — it is a
five-step checklist.

New dimensions should default to **off**. Only "identical content" is on by
default, because it is the only one that cannot produce a false positive.

> **添加比对维度**：见 [docs/architecture.md](docs/architecture.md#adding-a-dimension) 的五步清单。
> 新维度默认应为**关闭**。只有"内容完全相同"默认开启，因为只有它不可能误判。

## Style

- Rust: `cargo fmt`, and clippy clean at `-D warnings`.
- TypeScript: strict mode, no `any`, no non-null assertions outside `main.tsx`.
- Comments explain *why*, not *what*. If a line needs a comment to say what it does, rename something instead.
- Commit messages: imperative mood, one logical change per commit.

> **代码风格**：Rust 用 `cargo fmt`，clippy 在 `-D warnings` 下无告警；
> TypeScript 严格模式，不用 `any`；注释解释**为什么**而不是**是什么**；
> 提交信息用祈使句，一个提交只做一件事。

## Reporting a bug

Include your OS and version, the FileSieve version, what you scanned (roughly —
never paste real paths you would rather not publish), what you expected and
what happened.

If a file was deleted that should not have been, that is a **security-level
bug**. Say so in the title and include the relevant lines from
`operations.jsonl`.

> **报告缺陷**：写清系统与版本、FileSieve 版本、扫描的大致内容
> （不要贴你不想公开的真实路径）、预期行为和实际行为。
> 如果发生了不该发生的删除，这属于**安全级缺陷**，请在标题中注明，
> 并附上 `operations.jsonl` 中的相关行。

## Releasing (maintainers)

The version lives in three files that must agree — `package.json`,
`src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`. One script sets all
three:

```bash
npm run set-version 0.2.0
npm install --package-lock-only
# write the release notes into CHANGELOG.md
git commit -am "Release v0.2.0"
git tag v0.2.0 && git push origin main --tags
```

Pushing the tag triggers [`.github/workflows/release.yml`](.github/workflows/release.yml),
which builds macOS (Apple Silicon and Intel), Windows and Linux installers in
parallel and attaches them to a **draft** release. Review the assets, then
publish it by hand — a release is the one thing that should not happen
automatically.

> **发版（维护者）**：版本号分布在 `package.json`、`src-tauri/Cargo.toml`、
> `src-tauri/tauri.conf.json` 三个文件里，必须保持一致，用上面的脚本一次性设置。
> 推送 tag 会触发 release workflow，并行构建 macOS（Apple 芯片 / Intel）、
> Windows、Linux 的安装包，并挂到一个**草稿** Release 上。
> 检查产物后手动发布——发版是唯一不应该自动发生的事。

## Code of conduct

By participating you agree to the [Code of Conduct](CODE_OF_CONDUCT.md).

> 参与本项目即表示你同意遵守 [行为准则](CODE_OF_CONDUCT.md)。
