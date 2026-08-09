# Security Policy

## Supported versions

Only the latest release receives fixes.

## What counts as a security issue here

FileSieve deletes files. The threat model is narrower than a networked
application's, but the consequences of a bug are permanent. Please report the
following privately rather than in a public issue:

- Any path by which FileSieve deletes a file the user did not select.
- Any way to make the protected-path guard in `src-tauri/src/actions.rs` pass for a system location.
- Any escape from the Tauri capability set — the UI is granted only the folder picker and `opener:allow-open-path`, and should not be able to reach the filesystem directly.
- Any code path that makes a network request. There should be none.

Ordinary false positives in duplicate detection are **not** security issues —
grouping two files that differ is a correctness bug, and a normal issue is the
right place for it. It becomes a security issue only if something is deleted
without the user selecting it.

## How to report

Use GitHub's private reporting:
[Report a vulnerability](https://github.com/liczha/FileSieve/security/advisories/new).

Please include the OS, the FileSieve version, and the relevant lines from
`operations.jsonl` if a deletion was involved. Expect a first response within a
week.

## What to expect

Confirmed reports get a fix and a release. You will be credited in the
changelog unless you would rather not be.

---

## 安全策略（中文）

FileSieve 会删除文件。它的威胁模型比联网应用窄，但缺陷的后果是不可逆的。
以下情况请**私下**报告，不要开公开 Issue：

- 任何导致 FileSieve 删除了用户并未勾选的文件的路径。
- 任何能让 `src-tauri/src/actions.rs` 中的系统路径保护对系统位置放行的方法。
- 任何绕过 Tauri 权限集合的方式——界面只被授予文件夹选择器和 `opener:allow-open-path`，不应能直接触及文件系统。
- 任何会发起网络请求的代码路径。本项目不应有任何网络请求。

查重的普通误判**不算**安全问题：把两个不同的文件归为一组是正确性缺陷，
开普通 Issue 即可。只有在用户没有勾选的情况下发生了删除，才升级为安全问题。

**报告方式**：使用 GitHub 私密报告通道
[Report a vulnerability](https://github.com/liczha/FileSieve/security/advisories/new)。
请附上系统、FileSieve 版本；若涉及删除，请附上 `operations.jsonl` 的相关行。
一般会在一周内首次回复。确认的问题会修复并发版，并在 changelog 中致谢（除非你不希望署名）。
