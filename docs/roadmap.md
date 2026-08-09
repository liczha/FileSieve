# Roadmap · 路线图

Nothing here is a promise. Items move up when someone opens an issue explaining
why they need it. / 这里没有任何承诺。有人开 Issue 说明为什么需要，条目就会往上提。

## v0.1 — shipped / 已完成

- Six comparison dimensions, union or intersection / 六个比对维度，可并集或交集组合
- Three-stage content funnel (size → sample → BLAKE3) / 三级内容漏斗
- Space analysis: largest files, folders, extensions / 空间分析：最大文件、文件夹、扩展名
- Trash-first deletion, dry run, keep rules, hard-link awareness / 回收站优先删除、试运行、保留策略、硬链接识别
- Operation log; restore from trash on Windows/Linux / 操作日志；Windows/Linux 回收站还原
- English + 简体中文 / 中英文双语
- macOS, Windows, Linux installers via CI / 三平台安装包由 CI 产出

## v0.2 — next / 下一步

- **Inline image previews** in duplicate groups. Judging visually similar images without seeing them is unreasonable. / 重复组内**图片缩略图预览**。看不到图却要判断图像相似度，不合理。
- **Treemap** for the space view, alongside the ranked bars. / 空间视图增加 **Treemap**，与排序条形图并存。
- **Folder-level duplicates** — detect whole directories with identical contents. / **文件夹级查重** —— 找出内容完全相同的整个目录。
- **Replace with hard link** as an alternative to deleting, for people who want both paths to keep working. / 用**替换为硬链接**作为删除的替代方案，让两个路径都继续可用。
- **Session persistence** so a large scan survives an app restart. / **会话持久化**，大目录扫描结果在重启后仍在。
- More locales — the type checker makes this a mechanical task. / 更多语言 —— 类型检查让这件事变成机械劳动。

## v0.3 and beyond / 之后

- **Audio fingerprinting** (chromaprint) — the same track at different bitrates. / **音频指纹**（chromaprint）—— 不同码率的同一首曲子。
- **Video similarity** via sampled frame hashes. / 基于抽帧哈希的**视频相似度**。
- **Text similarity** (SimHash) for documents that were edited after copying. / 面向"复制后又编辑过"的文档的**文本相似度**（SimHash）。
- **CLI companion** sharing the same engine crate, for servers and scripting. / 与引擎共用同一个 crate 的 **CLI 版本**，用于服务器和脚本。
- **Code signing and notarisation** so the first launch stops being a fight. / **代码签名与公证**，让首次启动不再需要绕过系统提示。

## Deliberately not planned / 明确不做

- Cloud storage integrations. Scanning someone's Dropbox means downloading it. / 云存储集成。扫描别人的网盘意味着要把它下载下来。
- Automatic or scheduled cleanup. A tool that deletes files unattended is a tool that deletes the wrong file unattended. / 自动或定时清理。会无人值守删文件的工具，就是会无人值守删错文件的工具。
- Telemetry of any kind. / 任何形式的遥测。
