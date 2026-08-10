<div align="center">

<img src="assets/icon.png" width="112" alt="文件筛">

# FileSieve · 文件筛

**找出重复文件，腾出磁盘空间，绝不误删。**

一个跨平台桌面应用：从内容、文件名、体积、视觉相似度等多个维度比对文件夹内的所有文件，
再帮你安全地删掉多余的副本。

[English](README.md) · [产品设计](docs/product-spec.zh-CN.md) · [架构说明](docs/architecture.md) · [路线图](docs/roadmap.md)

[![CI](https://github.com/liczha/FileSieve/actions/workflows/ci.yml/badge.svg)](https://github.com/liczha/FileSieve/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

<img src="assets/screenshot-zh.png" width="820" alt="FileSieve 的比对维度选择界面">

</div>

---

## 为什么还要再做一个查重工具

大部分查重工具只回答一个问题：*这两个文件是不是逐字节一样？* 这是最简单的情况。
真正把磁盘塞满的，往往是那些"差一点"的文件——`report.pdf` 和 `报告 (1).pdf`、
同一张照片导出两次质量不同、同一首歌同时存了 WAV 和 MP3。

FileSieve 让你自己决定"相同"是什么意思，可以多个维度组合，
并且在删除任何东西之前，清清楚楚地告诉你每一组是靠哪个维度命中的。

## 功能

### 多维度查重

| 维度 | 匹配什么 | 说明 |
| --- | --- | --- |
| **内容完全相同** | 逐字节一致 | 体积预筛 → 8 KiB 采样 → 全量 BLAKE3。唯一可以完全信赖的维度。 |
| **文件名相近** | `report.pdf` = `Report (1).pdf` = `报告 的副本.pdf` | 忽略大小写、`(n)` 后缀，以及 `copy` / `副本` 等复制标记。 |
| **文件名相同** | 文件名完全一致，区分大小写 | 用来找散落在各个目录里的同一份文件。 |
| **主名相同，扩展名不限** | `song.wav` 与 `song.mp3` | 适合找重新编码过的媒体文件。 |
| **体积相同** | 字节数一致 | 单用意义不大，配合文件名维度才有价值。 |
| **图片视觉相似** | 同一张照片重新压缩、缩放后的版本 | 64 位感知哈希（dHash），容差可调。 |

组合方式有两种：**任意命中**（并集，撒网式）和 **全部命中**（交集，只保留同时满足所有维度的文件）。

### 空间占用分析

最大的文件、最大的文件夹、按类型的体积分布，每一行都带占比条。
列表里勾选的文件，走的是和查重完全一样的清理流程。

### 删之前先看一眼

在任一视图里**右键点击文件或文件夹**，可以直接**打开它所在的文件夹**
（访达 / 资源管理器 / Linux 文件管理器，并自动选中该项），也可以复制完整路径。
要判断三个长得一样的文件该留哪个，通常得看它在什么位置。

### 安全设计——因为这是个会删东西的工具

- **默认移到系统回收站。** 永久删除需要主动切换，并且要手动输入 `DELETE` 才能确认。
- **试运行。** 生成完整报告，但不动任何文件。
- **识别硬链接。** 通过硬链接共用同一份存储的文件会被标记出来，且永不参与自动勾选——删了它并不会释放空间。
- **保留策略。** 一键勾选每组中除"最新 / 最旧 / 路径最浅 / 字母序最前"之外的所有文件。
- **系统目录保护。** `/System`、`/usr`、`C:\Windows` 等路径直接拒绝操作。
- **操作日志。** 每次操作都以 JSON Lines 追加写入应用数据目录，可在应用内直接打开。
- **恢复。** Windows 和 Linux 上可一键从回收站还原。（macOS 没有可脚本调用的"放回原处"，需在访达中手动操作。）

## 安装

从 [最新 Release](https://github.com/liczha/FileSieve/releases/latest) 下载对应平台的安装包：

| 平台 | 文件 | 体积 |
| --- | --- | --- |
| macOS（Apple 芯片） | `FileSieve_0.1.2_aarch64.dmg` | 2.4 MB |
| macOS（Intel） | `FileSieve_0.1.2_x64.dmg` | 2.6 MB |
| Windows | `FileSieve_0.1.2_x64-setup.exe` | 1.8 MB |
| Linux（Debian/Ubuntu） | `FileSieve_0.1.2_amd64.deb` | 2.9 MB |
| Linux（Fedora/RHEL） | `FileSieve-0.1.2-1.x86_64.rpm` | 2.9 MB |
| Linux（通用） | `FileSieve_0.1.2_amd64.AppImage` | 80 MB |

AppImage 体积大是因为它自带了一份 WebKit 运行时。
如果你的发行版能用 `.deb` 或 `.rpm`，优先用它们——那两个用的是系统自带的 WebKit。

安装包做了 ad-hoc 签名，但**未做公证（notarization）**，首次启动会被 Gatekeeper 拦下：

- **macOS** —— 把应用拖进「应用程序」，然后执行：

  ```bash
  xattr -cr /Applications/FileSieve.app
  ```

  或者先尝试打开一次，再到「系统设置 → 隐私与安全性」点「仍要打开」。
  注意：macOS 15 起，右键「打开」已经不能绕过 Gatekeeper 了。

- **Windows** —— SmartScreen 提示时选择「更多信息」→「仍要运行」。

公证需要付费的 Apple Developer 账号，见 [路线图](docs/roadmap.md)。

## 从源码构建

需要 [Node.js 20+](https://nodejs.org)、[Rust](https://rustup.rs)，以及对应系统的
[Tauri 环境依赖](https://tauri.app/start/prerequisites/)。

```bash
git clone https://github.com/liczha/FileSieve.git
cd FileSieve
npm install
npm run tauri dev     # 开发模式运行
npm run tauri build   # 打包到 src-tauri/target/release/bundle
```

测试与静态检查：

```bash
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
npm run typecheck
```

## 实现原理

界面是 React + TypeScript，所有碰文件系统的操作都在 Rust 侧。
查重走的是三级漏斗，这样即使目录里全是大文件，也不需要把每个字节都读一遍：

1. **按体积分组。** 体积独一无二的文件不可能有内容重复项，零 I/O 就能排除。
2. **采样哈希。** 幸存者按「首 4 KiB + 尾 4 KiB + 长度」算一个指纹。
3. **全量哈希。** 只有仍然撞在一起的候选才被完整读取（BLAKE3，用 Rayon 多核并行）。

多维度合并时，「任意命中」用并查集，「全部命中」用复合键。详见
[docs/architecture.md](docs/architecture.md)。

## 隐私

FileSieve 不发起任何网络请求，没有遥测、没有统计、没有更新检查。
文件路径不会离开你的电脑；除了你指定的文件夹，它唯一会写入的地方是自己的操作日志。

## 参与贡献

欢迎提 Issue 和 PR，请先看 [CONTRIBUTING.md](CONTRIBUTING.md)。
特别欢迎翻译：在 `src/i18n/` 下加一个文件即可，类型检查会明确告诉你还缺哪些键。

## 许可证

[MIT](LICENSE)
