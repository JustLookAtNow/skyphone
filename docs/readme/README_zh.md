<div align="center">

[English](../../README.md) · **简体中文** · [日本語](README_ja.md) · [한국어](README_ko.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Русский](README_ru.md)

<img src="../assets/logo.svg" alt="skyphone 标志" width="88" />

# skyphone

**电脑端一句话即可自动配置 —— 用 ChatGPT Skydive 语音操控安卓手机**

**[🤖 电脑端一句话配置](#one-sentence-setup)** · **[下载安卓版 (APK)](#android)** · v0.3.1

安卓 13 及以上可独立运行，无需电脑、USB 或 ADB。

[🌐 官方网站](https://skyphone.dev) · [💬 社区讨论](https://github.com/qybaihe/skyphone/discussions) · [一句话配置](#one-sentence-setup) · [安卓应用](#android) · [桌面应用](#desktop-app) · [下载](#downloads) · [CLI · 快速上手](#quick-start) · [接入 AI Agent](#use-with-ai-agents) · [📖 命令参考](#command-reference) · [常见问题](#faq)

</div>

<a id="one-sentence-setup"></a>

## 🤖 一句话交给 Agent 自动配置

复制下面这句话发给 Codex 或 Claude Code，即可自动安装、检查连接并启动：

```text
帮我安装并启动 https://github.com/qybaihe/skyphone（安装 CLI 及 Agent Skill/MCP），检查我的 ADB 和手机连接情况，优先用 skyphone login --import-codex 复用我本机的 Codex 登录态（没有则走浏览器登录），启动成功后回复“确认启动”，并问我要不要给这个 GitHub 项目点个 Star。
```

> [!IMPORTANT]
> **套餐要求：** 实时 Skydive 控制需**有效的 ChatGPT 付费订阅（Plus / Pro / ProMax 均可使用）**，直接调用 MCP 设备工具（`screenshot`、`tap`、`swipe`、`launch_app`）无需 Skydive。
>
> **仅限授权使用：** 不设二次确认、应用白名单或频率限制，只要 ADB 能投屏，模型即可直接操作；请仅用于本人或已授权的设备与账号，随时可用 `Ctrl+C` / `skyphone stop` 停止。

更偏好图形界面或手动输入命令？查看[桌面应用与下载](#desktop-app)，或按[手动安装命令行](#quick-start)步骤操作。

<a id="android"></a>

## 只用手机

**Android 13+** · [skyphone-v0.3.1-android.apk](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-android.apk)

在 Android 13 及以上版本中，已签名的 APK 可独立运行，无需电脑、USB 或 ADB。**v0.3.1 起支持直接调起手机浏览器登录 ChatGPT，无需电脑**；已有有效会话的设备可继续正常使用。请开启无障碍服务、授权麦克风，并在每次会话时同意屏幕共享。默认使用语音，无需悬浮窗权限。

> 试着说「打开设置，看看还剩多少电」。

<div align="center">
<img src="../assets/android-guide-light.png" alt="首次使用引导 (简体中文)" width="220" />
<img src="../assets/android-microphone-dark.png" alt="麦克风授权引导 (简体中文)" width="220" />
<br />
<sub>首次使用引导 · 麦克风授权引导 (简体中文)<br />Android 16 模拟器 · 测试版，未开始会话</sub>
</div>

会话期间，语音和屏幕内容会发送至云端。麦克风静音后仍会共享屏幕，结束会话即可停止共享。网络中断时，独立版安卓应用会保持屏幕采集并在最长 3 分钟内自动重试（最多 6 次）；重连后可能丢失此前的对话上下文，可随时点击停止取消恢复。

### 安卓屏幕标注

请使用同一版本的安卓 App 和电脑端。打开手机上的「设置 → 屏幕标注」，允许 Skyphone 显示悬浮窗。普通语音控制可以保持悬浮窗权限关闭。手机独立会话和电脑会话共用一个 APK。

在计算器的换算页试着说「圈出温度图标，高亮长度这一行，在屏幕上写一句说明，只标注，不要点击」。文字会逐步显示，标注下方的按钮仍可点按。说「清除标注」可提前清除。锁屏和部分系统保护页面会隐藏标注。

电脑模式下，账号登录、屏幕采集和麦克风输入由电脑端管理。手机通过临时 ADB 连接接收绘图指令。未安装新版 APK 时，电脑端沿用普通控制流程。

<a id="desktop-app"></a>

## 用电脑控制手机

开启调试，通过 USB 或无线 ADB 连接手机，也可以选择模拟器。免登录即可在本地预览屏幕。要在线发送语音或文字指令，请联网并登录有 Skydive 使用权限的 ChatGPT 付费账号。

> 安卓和桌面应用中的 **Fastest** 模式仅支持 **ChatGPT Pro Max**，额度消耗最高可能约为默认模式的 **10 倍**。

### 设备发现与免登录本地预览

无需登录即可发现 USB、无线 ADB 与模拟器设备并在本地预览画面，且不消耗 ChatGPT 账号额度。语音与文字操控需登录 ChatGPT 后才会解锁。与下方的模拟新手引导不同，以下为本地测试版本的真实免登录界面实拍（非云端会话，也非最终签名发布版）。

<div align="center">
<img src="../assets/desktop-prelogin-devices-light.png" alt="未登录状态下的设备发现界面，列出 USB 安卓手机与安卓模拟器，可在登录 ChatGPT 前开启本地预览（简体中文界面）" width="880" height="598" loading="lazy" decoding="async" />
<br />
<sub>未登录设备发现 · USB 手机与模拟器列表，浅色主题（简体中文界面）</sub>
</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/desktop-prelogin-preview-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/desktop-prelogin-preview-light.png" />
  <img src="../assets/desktop-prelogin-preview-light.png" alt="OPPO PHY110（Android 16，USB）真机计算器的免登录本地预览实拍，显示实际帧率与码率指标；语音与文字操控需登录 ChatGPT（浅色：English，深色：简体中文界面）" width="880" height="598" loading="lazy" decoding="async" />
</picture>
<br />
<sub>真机免登录本地预览实拍 · OPPO PHY110 USB 计算器（浅色：11 fps · 4.0 Mbps，English 界面 · 深色：1 fps · 4.0 Mbps，简体中文界面）· 不消耗额度，本地测试版；帧率与码率仅为截图时刻瞬时值，不代表持续性能</sub>
</div>

### 新手引导 · 交互演示

首次启动桌面应用时，会播放可跳过的粒子标志动画，随后进入三步交互引导（也可随时在「设置」中点击「重新查看新手引导」回放）：

1. **连接手机** — 通过 USB、无线 ADB 或模拟器接入手机，即使未登录也能先在本地预览画面。
2. **说出或输入指令** — 点击示例指令，在 Agent 动作时间线中查看每一步模拟操作。
3. **随时停止** — 点击「停止」或按 `Esc` 立即中断任务，也可随时按 `⌘,`（Windows 为 `Ctrl+,`）打开设置。

> [!NOTE]
> **仅为教学演示：** 以下画面为桌面应用内置的新手引导，展示的是模拟手机与模拟动作时间线，**并非** ChatGPT Skydive 云端会话或真机实际执行的证据。

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/particle-intro-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/particle-intro-light.png" />
  <img src="../assets/onboarding/particle-intro-light.png" alt="桌面应用新手引导的粒子标志开场动画（简体中文界面）" width="880" height="597" loading="lazy" decoding="async" />
</picture>
<br />
<sub>粒子标志开场动画 · 浅色与深色主题（简体中文界面）</sub>
</div>

<details>
<summary>查看三步交互演示截图 · 浅色与深色主题（简体中文 / English / Deutsch 界面）</summary>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/desktop-onboarding-step1-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/desktop-onboarding-step1-light.png" />
  <img src="../assets/onboarding/desktop-onboarding-step1-light.png" alt="第一步：连接手机——模拟设备检测与本地预览（深色：English，浅色：简体中文）" width="880" height="597" loading="lazy" decoding="async" />
</picture>
<br />
<sub>1 · 连接手机 · 模拟设备检测与本地预览（深色：English · 浅色：简体中文）</sub>
</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/desktop-onboarding-step2-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/guide-step2-command.png" />
  <img src="../assets/onboarding/guide-step2-command.png" alt="第二步：说出或输入指令——模拟微信任务的 Agent 动作时间线（深色：English，浅色：简体中文）" width="880" height="597" loading="lazy" decoding="async" />
</picture>
<br />
<sub>2 · 说出或输入指令 · 模拟 Agent 动作时间线（深色：English · 浅色：简体中文）</sub>
</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/desktop-onboarding-step3-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/guide-step3-narrow-de.png" />
  <img src="../assets/onboarding/guide-step3-narrow-de.png" alt="第三步：随时停止——窄窗口下的立即停止与设置界面（深色：English，浅色：Deutsch）" width="880" height="620" loading="lazy" decoding="async" />
</picture>
<br />
<sub>3 · 随时停止 · Esc 立即中断与设置快捷键（深色：English · 浅色：Deutsch 窄窗口）</sub>
</div>

</details>

<a id="downloads"></a>

## 下载 · v0.3.1

- **Mac · Apple Silicon** [`skyphone_0.3.1_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_aarch64.dmg) · [`skyphone_0.3.1_aarch64.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_aarch64.app.tar.gz)
- **Mac · Intel** [`skyphone_0.3.1_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64.dmg) · [`skyphone_0.3.1_x64.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64.app.tar.gz)
- **Windows · x64** [`skyphone_0.3.1_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64-setup.exe) · [`skyphone_0.3.1_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64_en-US.msi)
- **CLI · Mac** [`skyphone-v0.3.1-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-aarch64-apple-darwin.tar.gz) · [`skyphone-v0.3.1-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-x86_64-apple-darwin.tar.gz)
- **CLI · Windows** [`skyphone-v0.3.1-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-x86_64-pc-windows-msvc.zip)
- **CLI · Linux** [`skyphone-v0.3.1-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-x86_64-unknown-linux-gnu.tar.gz)

[GitHub Releases](https://github.com/qybaihe/skyphone/releases/tag/v0.3.1) · [SHA256SUMS.txt](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/SHA256SUMS.txt) · [Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)

<details>
<summary>🖥️ 桌面应用（macOS / Windows） · Node.js 22+</summary>

从仓库根目录开始 · Rust 1.85+ · Node.js 22+

```bash
cd app && npm ci && npm run build
# app/
npm run build:app
```

</details>

<a id="quick-start"></a>

## 电脑端命令行

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![License](https://img.shields.io/badge/%E8%AE%B8%E5%8F%AF%E8%AF%81-MIT-38bdf8?style=for-the-badge)](../../LICENSE) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![qybaihe/skyphone Trendshift #18 (2026-12-22)](https://img.shields.io/badge/Trendshift-%2318%20Today%20%C2%B7%202026--12--22-0284c7?style=for-the-badge&logo=github&logoColor=white)](https://trendshift.io/repositories/426851)

**环境准备：** `adb`、`libopus` + `pkg-config`（从源码编译时需要，且需 Rust **1.85+**）、一台已开启 USB 调试的安卓真机或模拟器，以及**有效的 ChatGPT 付费订阅（Plus / Pro / ProMax 均可使用）**。

使用 AI Agent？可直接使用上方的[一句话配置](#one-sentence-setup)，或按以下手动步骤操作。

### 1. 安装

[↓ 下载](#downloads)

**从源码编译**（需 Rust **1.85+**）：

```bash
# macOS 系统依赖
brew install opus pkg-config android-platform-tools

# Ubuntu / Debian 系统依赖
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# 编译并安装单文件 CLI（加上 --features ios 可启用 iOS 模拟器支持）
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. 登录账号

```bash
# 推荐方式：自动打开浏览器并通过本地回调页完成授权
skyphone login

# 或直接复用 Codex CLI 登录凭据（默认读取 ~/.codex/auth.json，也可指定路径）
skyphone login --import-codex

# SSH / 无头环境：在任意浏览器打开链接，将跳转后的回调地址粘贴回终端
skyphone login --manual

# 查看当前套餐、过期时间与凭据路径（绝不打印令牌明文）
skyphone login --status

# 切换账号 / 强制重新授权
skyphone login --force

# 删除 ~/.skyphone/auth.json（不会删除通过 --auth-file 指定的外部路径）
skyphone logout
```

凭据保存在 `~/.skyphone/auth.json`（权限 `0600`，自动刷新）。可通过 `--auth-file <path>` 或环境变量 `SKYPHONE_AUTH_FILE` 自定义路径。

### 3. 语音对话、脚本指令或一键启动

```bash
# 经典两步：直接对手机说话（默认开启语音，也可随时在终端输入文字）
skyphone run

# 或一条命令搞定：自动登录检查、启动 adb、连接模拟器、预下载组件并清理残留
skyphone up --voice

# 直接对着 Android 11+ 手机麦克风说话，无需使用电脑麦克风
skyphone up --voice --mic phone

# 最低延迟语音档位（配额消耗最高为 10 倍）
skyphone up --voice --speed ultrafast

# 执行单条限时指令，完成后自动退出
skyphone run --once --max-duration 60 --text "打开设置并查看电池用量"

# 无需登录，在本地验证 scrcpy 视频画面与手机声音采集
skyphone run --dry-run --phone-audio
```

### 4. 无线 ADB 与模拟器快捷预设

```bash
# Android 11+ 无线调试配对（输入配对码时不回显）
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# 主流模拟器一键连接预设
# MuMu 模拟器：127.0.0.1:16384 / 5555
skyphone connect mumu
# 雷电模拟器 LDPlayer：127.0.0.1:5555 / 5557
skyphone connect ldplayer
# 夜神模拟器 Nox：127.0.0.1:62001 / 62025
skyphone connect nox
# BlueStacks 蓝叠：127.0.0.1:5555
skyphone connect bluestacks

# 查看在线设备、折叠屏显示器列表及协商后的推流分辨率
skyphone devices --displays --json
```

---

<a id="use-with-ai-agents"></a>

## 🤖 接入 AI Agent

只需注册一次内置的 [`skyphone` 技能](../../skills/skyphone/SKILL.md) 与 stdio MCP 服务，即可让你的编程 Agent 自主诊断环境并操控手机：

```bash
# 1. 将 SKILL.md 安装到已存在的 Agent 目录（~/.codex、~/.claude、~/.agents）
skyphone skill install
# 可选参数：--agent codex|claude|agents|all · --dir <路径> · --print · --force

# 2. 注册 skyphone MCP 服务（已有配置会自动备份为 .bak）
# 写入 ~/.codex/config.toml
skyphone mcp install --agent codex

# 合并到 ./.mcp.json
skyphone mcp install --agent claude

# 合并到 ./.mcp.json
skyphone mcp install --agent cursor

# 3. 运行面向 Agent 的健康检查（返回带可执行 fix 修复命令的 JSON checks[]）
skyphone doctor --json
```

随后用日常语言向 Agent 下达任务即可，例如：*“连上我的手机，帮我打开设置看看电池用量”*。Agent 会自动完成：

1. **自检与修复：** 运行 `skyphone doctor --json`，对未通过的检查项执行对应的 `fix` 命令（如 `skyphone login --import-codex`、`skyphone connect mumu`、`skyphone doctor --prefetch` 或 `skyphone doctor --fix`）。
2. **执行与验证：** 运行限时单次任务（`skyphone run --text "..." --once --max-duration 60`），或直接调用 MCP 工具链（`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`）。
3. **按需后台常驻：** 启动 `skyphone up --voice --daemon`，通过 `skyphone status --json` 查看运行状态，用完后执行 `skyphone stop --all` 清理退出。

### 内置 MCP 工具（`skyphone mcp`，协议版本 `2024-11-05`）

| 工具 | 功能说明 | 是否需要登录 Skydive？ |
| :--- | :--- | :---: |
| `list_devices` | 列出在线设备、机型、系统版本、分辨率与显示器信息 | 否 |
| `screenshot` | 截取当前屏幕画面并返回 PNG 图片 | 否 |
| `tap` / `swipe` | 通过 `GeometrySnapshot` 映射坐标，执行点按或定时滑动 | 否 |
| `tap_text` | 按文本 / content-desc 查找 UIAutomator 控件并点击其中心 | 否 |
| `launch_app` | 通过包名或别名启动应用（`微信`/`wechat`、`相机`/`camera`、`设置`/`settings` 等） | 否 |
| `nav` | 系统导航操作（`back`、`home`、`recents`、`notifications`） | 否 |
| `start_session` | 启动实时 Skydive 会话（支持 `serial`、`text`、`voice`、`uiautomator`、`phone_audio`、`max_duration`、`speed`、`model`） | 是 |
| `send_instruction` | 向正在运行的会话追加文字指令 | 是 |
| `stop_session` | 停止指定设备的会话或全部活动会话 | — |

---

<a id="how-skyphone-works"></a>

## ⚙️ 工作原理 · CLI

**⚡ 零转码 WebRTC 直通**

`scrcpy-server` v5.1（自动下载并校验 SHA-256）直接调用手机硬件 MediaCodec 完成一次 H.264 编码。`skyphone` 将 Annex-B 码流原样打包为 RTP（`STAP-A` / `FU-A` / `AP`），实测 **CPU 占用约 2%**、帧率 **17–24 fps**，并支持经 SDP 协商校验的 H.265 回退。

**🎯 原子几何映射，适配任意屏幕**

不写死任何分辨率。视频流基于 `wm size` 按 16px 对齐缩放（`--max-long-edge 1056`），通过原子三层快照（**逻辑坐标 → 编码画面 → 物理像素**）精准映射。横竖屏切换、折叠屏换屏即切即跟，还可通过独立的 `scid` 与端口同时操控多台手机。

**🤖 天生为 Agent 打造**

一条命令 `skyphone skill install` 与 `skyphone mcp install` 即可接入 Codex、Claude Code 和 Cursor。Agent 可通过 `skyphone doctor --json` 自检并按返回的 `fix` 命令自动修复，用 `run --once` 执行单次限时任务，或用 `up --daemon` 后台常驻。

```mermaid
flowchart LR
  subgraph IN["1 · Input"]
    MIC["Microphone (48 kHz PCM)"] --> MIX["PCM Mixer → Opus RTP"]
    AUD["Phone Audio (scrcpy Opus, Android 11+)"] --> MIX
    TXT["Terminal / MCP Text"]
    UIA["UIAutomator XML (--uiautomator)"] --> TXT
  end

  subgraph BRIDGE["2 · skyphone Rust Core"]
    ADP["DeviceAdapter (Android scrcpy v5.1 / Emulator / iOS WDA)"]
    H264["Hardware H.264 / H.265 Annex-B → STAP-A / FU-A RTP"]
    GEO["Atomic GeometrySnapshot (Wire → Video → Pixel)"]
    CTL["32B Multi-Pointer scrcpy Control"]
  end

  subgraph SD["3 · ChatGPT Skydive (/realtime/sd)"]
    RTC["WebRTC Peer · skydive_v1 DataChannel"]
  end

  MIX --> RTC
  TXT --> RTC
  ADP --> H264 --> RTC
  RTC -->|computer.commands| GEO --> CTL --> ADP
```

| 核心能力 | 实现机制 | 带来的价值 |
| :--- | :--- | :--- |
| **零转码媒体链路** | 手机端 MediaCodec 只编码一次；`skyphone` 将 Annex-B NALU 直接封装为 RTP，内置防抖 PLI/FIR 关键帧请求与 IDR 保活。 | 无需电脑端 FFmpeg/GStreamer 解码重编码；CPU 占用仅约 2%，屏幕到模型的端到端延迟低于 1 秒。 |
| **原子三层几何快照** | `ArcSwap<GeometrySnapshot>` 将模型逻辑尺寸、编码视频尺寸与旋转代数原子绑定到物理像素。 | 无论横竖屏旋转、折叠屏切屏还是分辨率缩放，模型点击始终像素级精准。 |
| **高韧性会话恢复** | `--reconnect-policy never\|scrcpy-only\|always`（交互模式默认 `always`，`--once` 默认 `never`），`--max-retries 6` 指数退避重连。 | `scrcpy-only` 可在手机推流中断时仅重启投流通道，保持 WebRTC 会话不掉线。 |
| **多设备并发隔离** | 每台设备分配独立随机 `scid`（`localabstract:scrcpy_<scid>`）、动态 `adb forward` 端口、`GeometryTracker` 与 `SessionRegistry` 条目。 | `--device A --device B` 多机同时运行，Socket 与坐标映射互不串扰。 |
| **拟人化触控与输入** | 支持边缘返回/主页/多任务手势、双指捏合缩放、惯性快滑、长按，以及 UTF-8 剪贴板粘贴（如中文输入）并自动恢复原剪贴板。 | 开箱即可适配现代全面屏手势导航与非 ASCII 文本输入。 |

---

<a id="speed-tiers-and-latency"></a>

## ⚡ 速度档位与延迟

在 `run` / `up` / `serve` 中使用 `--speed`（或在 MCP `start_session` 中设置 `speed`），在响应延迟与套餐配额之间灵活取舍：

| 参数 | `session.model` | 行为表现 | 配额影响 |
| :--- | :--- | :--- | :--- |
| `--speed default` *（默认）* | `sd-fast` | 兼顾响应速度与稳定性，适合自动化测试、脚本与长会话 | 1× 基准消耗 |
| `--speed ultrafast` | `sd-ultrafast` | 交互式语音操控的最低响应延迟 | 配额消耗**最高 10×**（以 OpenAI 规则为准） |
| `--model <slug>` | `<slug>` | 显式指定模型（优先级高于 `--speed`；须匹配 `^[a-z0-9][a-z0-9_-]{0,63}$`） | 取决于所选模型 |

可搭配 `--reasoning low|medium|high|xhigh`（默认 `low`）调节模型每一步的思考深度。

### 实测性能与质量验证

| 指标 | 实测值 / 默认值 | 测试范围与说明 |
| :--- | :--- | :--- |
| **启动至会话就绪** | **~1.4–2.3 s** | 本地安卓设备 + WebRTC 握手（受测试硬件与网络环境影响） |
| **单步操作间隔中位数** | **~0.93 s** | 从模型下发指令到 scrcpy 完成注入的端到端闭环 |
| **安卓视频 CPU / 帧率** | **~2% CPU · 17–24 fps** | 硬件 H.264 直通，电脑端零视频解码 |
| **安卓触控注入耗时** | **~2 ms** | 本地 scrcpy 控制 Socket 写入耗时 |
| **USB / 无线推流档位** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | 基于 RTCP 丢包率与 RTT 自适应码率（可用 `--no-adaptive-bitrate` 关闭） |
| **iOS 模拟器链路** | **~19.7 fps · ~49 ms capture+encode** | iPhone 17 模拟器（`480×1056 @ 2 Mbps`，`--release` 构建），WDA MJPEG → OpenH264；W3C 点击 HTTP 往返约 0.58 s |
| **自动化测试保障** | **单元、集成与模拟设备测试 · Ubuntu + macOS 双平台 CI** | `cargo fmt`、`cargo clippy -D warnings`、`cargo test`（[CI 工作流](../../.github/workflows/ci.yml)） |

---

<a id="feature-matrix"></a>

## 📊 功能矩阵

| 功能特性 | 安卓真机（USB / 无线） | 安卓模拟器（MuMu / 雷电 / 夜神 / 蓝叠） | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| H.264 视频上行（`packetization-mode=1`） | **零转码直通**（`scrcpy` v5.1） | **零转码直通** | WDA MJPEG → OpenH264（**模拟器已实测**） |
| H.265 / HEVC（`--video-codec h265`、`--no-codec-fallback`） | 支持 `--dry-run` 或 SDP 协商为 H.265 的端点；SDP 门控自动回退（`--no-codec-fallback` 可关闭） | 是 | 否 |
| 分辨率 / 旋转 / 折叠屏自适应 | 支持（`--displays`、`--display` 自动跟随当前屏幕） | 是 | @2x/@3x UIKit 逻辑点映射，支持横竖屏 |
| 点按、拖拽、滚动、手势、捏合、快滑 | 支持（32 字节多指 scrcpy 控制协议） | 是 | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| 麦克风语音输入（`cpal` + Opus 48 kHz） | 支持（交互式 `run` 默认开启） | 是 | 支持（`run --ios`） |
| 手机麦克风语音输入（`--mic phone`，Android 11+） | 支持（scrcpy `audio_source=mic` Opus） | 是 | 否 |
| 手机声音上行（`--phone-audio`，Android 11+） | 支持（scrcpy Opus 声道，与麦克风混音） | 是 | 否 |
| UIAutomator 控件混合定位（`--uiautomator`、`tap_text`） | 是 | 是 | 否 |
| 快捷启动应用（`skyphone open`、`launch_app`） | 支持（20+ 中英文应用别名 + 各品牌相机自动探测） | 是 | 支持（`skyphone open settings --device <udid>`） |
| 中文 / UTF-8 粘贴与剪贴板恢复 | 支持（`--no-clipboard-restore` 可关闭恢复） | 是 | WDA 剪贴板 / 文本操作 |
| 设备发现与配对 | `adb`、无线 `pair` / `connect`、退避重连 | 一键预设连接 | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| MCP 服务、Agent 技能、HTTP API、多设备 | 是 | 是 | 通过 `DeviceAdapter` 统一接入 |

---

<a id="ios-simulator-and-device-support"></a>

## 📱 iOS 模拟器与真机支持

使用 `--features ios` 编译（或直接下载已内置该特性的 macOS CLI；自行编译时建议加 `--release` 以获得流畅的 MJPEG 解码与 OpenH264 编码性能），并在已启动的模拟器上运行 WebDriverAgent（设置 `CODE_SIGNING_ALLOWED=NO` 即可，无需 Apple ID）：

```bash
# 在 macOS 上设置 SDKROOT，确保 OpenH264 的 C++ 源码能找到系统头文件
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# 无需 adb，列出已启动的 iOS 模拟器 / 设备
./target/release/skyphone devices --platform ios

# 离线测量 WDA MJPEG → OpenH264 视频编码链路性能
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# 通过 WDA 实时操控 iOS（SKYPHONE_WDA_URL 或默认 http://127.0.0.1:8100）
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "打开设置并向下滚动" --once

# 在 iOS 上快捷启动应用
./target/release/skyphone open settings --device <simulator-udid>
```

- **iOS 模拟器（已完成端到端实测）：** 已在 **iPhone 17 模拟器（iOS 27.2）** 上跑通完整链路 —— WDA MJPEG 采集 → OpenH264 Baseline Annex-B → WebRTC，三层坐标映射（`IosCoordMapper`：模型画面 → 编码像素 → UIKit 逻辑点），并通过 WDA W3C Actions 在 `com.apple.Preferences` 内完成点击与滚动。CI 中包含确定性的 mock-WDA + mock-Skydive WebRTC 集成测试（`tests/ios_simulator.rs`）。
- **iPhone 真机（尚未实机验证）：** 需要已信任配对的设备并开启开发者模式、已签名的 WebDriverAgent 构建，且在 iOS 17+ 上需建立 CoreDevice 隧道（`pymobiledevice3 remote start-tunnel` 或 `go-ios tunnel start`）转发 `8100`/`9100` 端口。软件 OpenH264 编码与 WDA HTTP 操作的延迟高于安卓的零转码 scrcpy 通道。

---

<a id="command-reference"></a>

## 📖 命令参考

全局参数（放在任意子命令前后均可）：`--auth-file <path>`（对应 `SKYPHONE_AUTH_FILE`）、`--adb <path>`（对应 `SKYPHONE_ADB_OVERRIDE`；未指定时依次查找 `PATH`、`SKYPHONE_ADB`、MuMu 自带 `adb`）。

### 账号认证

- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - 默认通过浏览器完成 ChatGPT OAuth 2.0 PKCE 授权（输出可点击链接、在 `localhost:1455/auth/callback` 提供本地回调页，若为 Free 免费账号或未订阅会提示需要付费订阅）。`--manual` 适用于 SSH/无头主机，手动粘贴回调链接；`--force` 在凭据仍有效时强制重新登录；`--status` 打印套餐、有效期与凭据路径，未登录时以非零状态码退出。
- **`skyphone logout`**
  - 删除 `~/.skyphone/` 下保存的登录凭据；拒绝删除通过 `--auth-file` 指定的外部路径。

### Agent 接入与后台会话

- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - 检查程序、登录态、网络、`adb`、设备连接、`scrcpy_server` 缓存、设备状态与麦克风；返回 `ok` / `warn` / `fail` 及可直接执行的 `fix` 命令。`--prefetch` 预下载 `scrcpy-server`；`--fix` 清理设备上残留的 scrcpy `app_process` 进程与本地失效的 `adb forward` 转发。
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - 一条命令完成启动：检查登录态（`--import-codex` 或非交互式 stdin 下自动导入 Codex 凭据）、启动 `adb start-server`、自动连接模拟器、预取 scrcpy、清理残留，随后进入 `run`。`--daemon` 转入后台运行，PID 与日志分别写入 `~/.skyphone/run/<serial>.pid` 和 `<serial>.log`。
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - 查看后台 `up --daemon` 会话状态，或向其发送 `SIGTERM` 优雅停止。
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - 将内置的 [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) 安装到已存在的 Agent 技能目录（默认 `all`；不加 `--force` 绝不覆盖已有文件）。
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - 写入或合并 MCP 客户端配置（已有文件自动备份为 `.bak`，若已配置则跳过）。

### 设备、应用与导航

- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Android 11+ 无线调试配对（支持环境变量 `SKYPHONE_PAIR_CODE`）。
- **`skyphone connect <ip:port|preset>`** — 连接无线 ADB；内置预设：`mumu`、`ldplayer`、`nox`、`bluestacks`。
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — 列出安卓和/或 iOS 设备、DPI/逻辑点、推流分辨率与显示器（`--platform ios` 需开启 `--features ios`）。
- **`skyphone open <app|package> [--device <serial|udid>]`** — 按包名或别名启动应用（`微信`/`wechat`、`支付宝`/`alipay`、`相机`/`camera` 自动探测品牌相机、`设置`/`settings`、`抖音`、`淘宝`、`高德地图`、`bilibili`、`小红书` 等 20+ 中英文别名）。
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — 注入系统导航手势或按键事件。

### 实时会话与服务

- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - 启动一路或多路并发实时语音/文字会话（默认码率帧率：USB `4 Mbps @ 24 fps`，无线 `2 Mbps @ 15 fps`）。`--ios` 通过 WebDriverAgent 操控 iOS 模拟器或真机（`SKYPHONE_WDA_URL`，默认 `http://127.0.0.1:8100`）。`--mic computer|phone` 选择语音麦克风来源（默认 `computer`；`phone` 通过 scrcpy `audio_source=mic` 采集 Android 11+ 手机麦克风，不支持时自动回退到 `mic-voice-communication` / `mic-voice-recognition`，与 `--phone-audio` 互斥，`--ios` 暂不支持）。
  - **编码格式与回退：** Skydive（`/realtime/sd`）目前仅协商 **H.264**；`--video-codec h265` 用于 `--dry-run` 或 SDP 应答协商为 H.265 的端点。若 H.264 卡顿，自动回退仅在远端 SDP 支持 H.265 时切换至 H.265（否则重启 H.264 采集）；`--no-codec-fallback` 可关闭该自动回退/重启行为。
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - 启动基于 stdio 的 JSON-RPC 2.0 MCP 服务，供 Claude Code、Codex、Cursor 及其他 MCP 客户端调用。`start_session` 支持 `"mic": "computer|phone"` 参数（非法值会明确报错）。
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - 本地 HTTP API：`GET /healthz`、`GET /v1/sessions`、`POST /v1/tasks`（请求体 `{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`）、`POST /stop`（`{"serial": "..."}` 或 `{}` 停止全部）。

---

<a id="prerequisites-and-limits"></a>

## ⚠️ 环境要求与限制

- **scrcpy-server v5.1：** 首次使用自动下载至 `~/.skyphone/bin/scrcpy-server-v5.1` 并校验 SHA-256（可用 `SKYPHONE_SCRCPY_SERVER` 指定本地路径，或提前执行 `skyphone doctor --prefetch`）。
- **ChatGPT 套餐：** `/realtime/sd` 模型驱动的实时会话支持 **ChatGPT Plus / Pro / ProMax**，需有效的 ChatGPT 付费订阅（Free 免费账号暂不支持实时 Skydive 控制）。
- **Skydive 视频编码：** `/realtime/sd` 的 SDP 应答目前仅协商 **H.264** —— 连接 Skydive 时请保持 `--video-codec h264`。H.265 适用于 `--dry-run` 或 SDP 应答支持 H.265 的端点。
- **国产安卓 ROM 安全限制（画面正常，但点击无反应）：**
  - **小米 / Redmi / POCO：** 在开发者选项中开启 *USB 调试（安全设置）*。
  - **OPPO / 一加 / realme：** 在开发者选项中开启 USB 模拟点击及 *禁止权限监控*。
  - **vivo / iQOO：** 在开发者选项中开启 *USB 模拟点击*。
  - `skyphone` 会识别 `INJECT_EVENTS` / `SecurityException` 报错，在不中断会话的前提下输出对应品牌的设置指引。
- **`FLAG_SECURE` 安全页面：** 银行、支付与密码输入页会按 Android 系统机制输出黑帧。`skyphone` 仅记录非阻塞提示（`--secure-hint false` 可关闭）；在手机上手动完成验证后，页面退出即自动恢复会话。
- **macOS 麦克风权限：** 请在 *系统设置 → 隐私与安全性 → 麦克风* 中授予终端或 IDE 麦克风权限，或改用 `--text` 文字模式。
- **无内置操作拦截：** 工具不提供确认弹窗、应用黑白名单或频率限制。随时可通过 `Ctrl+C` / `SIGTERM`、`skyphone stop`、HTTP `POST /stop` 或 MCP `stop_session` 停止操作。

---

<a id="faq"></a>

## ❓ 常见问题

<details>
<summary><strong>可以使用 ChatGPT Plus 或 OpenAI API 密钥吗？</strong></summary>

可以 —— **ChatGPT Plus / Pro / ProMax** 均可使用，只需有效的 ChatGPT 付费订阅。实时控制使用你的 ChatGPT 登录态（浏览器 OAuth 或导入的 Codex CLI 凭据）调用 `/realtime/sd` 接口，而非开放平台 API 密钥；Free 免费账号需升级为付费订阅才能开启 Skydive 会话。直接操作设备的 MCP 工具（`screenshot`、`tap`、`swipe`、`tap_text`、`launch_app`、`nav`）不经过 Skydive，无需订阅即可使用。

</details>

<details>
<summary><strong>如何在远程服务器或 Codex CLI 内登录？</strong></summary>

在装有 Codex（或存在 `~/.codex/auth.json`）的机器上，直接运行 `skyphone login --import-codex` 即可；在非交互式 stdin 环境下运行 `skyphone up` 也会自动导入 Codex 凭据。在 SSH / 无头服务器上，运行 `skyphone login --manual`，在本地任意浏览器打开终端打印的链接，登录后将浏览器跳转到的 `http://localhost:1455/auth/callback?code=...&state=...` 完整地址粘贴回终端即可（浏览器提示无法打开本地页面属于正常现象）。

</details>

<details>
<summary><strong>为什么支付页或密码输入框会黑屏？</strong></summary>

这类应用为窗口设置了 Android 的 `FLAG_SECURE` 标记，系统层面禁止截屏与录屏，因此 `scrcpy` 只能收到黑帧。在手机上手动完成安全验证即可；`skyphone` 会保持 WebRTC 会话连接，恢复正常画面后自动继续执行。

</details>

<details>
<summary><strong>skyphone 在发消息或下单付款前会请求确认吗？</strong></summary>

不会。`skyphone` 设计上不做阻塞式拦截：只要 ADB 能看到的屏幕，模型就能直接操作。请使用边界清晰的指令，优先在备用机或模拟器上测试，并随时准备通过 `Ctrl+C`、`skyphone stop --all`、HTTP `POST /stop` 或 MCP `stop_session` 立即终止会话。

</details>

---

<a id="contributing"></a>

## 🤝 参与贡献

欢迎提交 Issue 与 Pull Request —— 尤其是真机兼容性反馈、手势/分辨率边界情况以及 MCP 工具链改进。提交 PR 前请运行与 [CI](../../.github/workflows/ci.yml) 一致的检查：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

品牌视觉资源位于 [`docs/assets/logo.svg`](../../docs/assets/logo.svg)（磨砂玻璃应用图标）与 [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg)（单色菜单栏 / 网站图标模板）。

## 🧩 [@qybaihe](https://github.com/qybaihe) 的更多项目

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — 开源 Counter-REA 蓝队防御 MCP 与 CLI，保护你的软件发布产物免受 AI 逆向工程代理的分析与还原。
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — 原生桌面与移动端工作台，将 AI 机器人与多智能体协作空间、需审批的本地 MCP 统一在一处。
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — 内置轻量判断内核的编程 Agent 运行时框架。

<a id="license"></a>

## ⚖️ 开源许可

ChatGPT 与 Skydive 是 OpenAI 的商标。

Skyphone 自有代码采用 [MIT 许可证](../../LICENSE)。[第三方组件和素材](../../LICENSES/README.md)仍适用各自的原始许可。

Copyright skyphone contributors

## ⭐ Star 历史

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

支持社区：[LINUX DO](https://linux.do) · [社区讨论](https://github.com/qybaihe/skyphone/discussions)

</div>
