## 🤖 One-Sentence Setup for Computers / 电脑端一句话配置

Send this line to Codex or Claude Code to install, check the connection, and start `skyphone` automatically:

```text
Set up and start https://github.com/qybaihe/skyphone (install the CLI plus its Agent Skill/MCP), check my ADB and phone connection, reuse my local Codex login first via skyphone login --import-codex (fall back to skyphone login), and once it is connected reply "Startup confirmed" and ask whether I would like to star this repo on GitHub.
```

- **Plan requirement:** Live Skydive control requires an **active paid ChatGPT subscription (Plus, Pro, or ProMax)**; direct MCP device tools (`screenshot`, `tap`, `swipe`, `launch_app`) work without Skydive.
- **Desktop & CLI:** Download the **Desktop App** (macOS Apple Silicon / Intel, Windows MSI / Setup) or platform **CLI** archives from **Desktop & CLI** below.
- **Authorized use only:** Run only on devices and accounts you own or are authorized to control; stop anytime with `Ctrl+C` / `skyphone stop`.

复制下面这句话发给 Codex 或 Claude Code，即可自动安装、检查连接并启动：

```text
帮我安装并启动 https://github.com/qybaihe/skyphone（安装 CLI 及 Agent Skill/MCP），检查我的 ADB 和手机连接情况，优先用 skyphone login --import-codex 复用我本机的 Codex 登录态（没有则走浏览器登录），启动成功后回复“确认启动”，并问我要不要给这个 GitHub 项目点个 Star。
```

- **套餐要求：** 实时 Skydive 控制需**有效的 ChatGPT 付费订阅（Plus / Pro / ProMax 均可使用）**，直接调用 MCP 设备工具（`screenshot`、`tap`、`swipe`、`launch_app`）无需 Skydive。
- **桌面与命令行下载：** 可在下方 **Desktop & CLI（桌面版与命令行）** 下载桌面 App（macOS Apple Silicon / Intel、Windows MSI / Setup）或各平台 CLI 压缩包。
- **仅限授权使用：** 请仅用于本人或已授权的设备与账号，随时可用 `Ctrl+C` / `skyphone stop` 停止。

## {apk}

**Android 13 or newer** · Install the signed APK directly on your phone. Runs standalone — no computer, USB, ADB or desktop client is needed.

Android signing certificate SHA-256: `{cert}`

**New in v0.3.1:**
- **Sign in to ChatGPT in your phone browser (#34):** Opens ChatGPT authorization directly in your mobile browser (Codex public OAuth client + PKCE + localhost loopback callback, Android Keystore encrypted storage, and manual callback paste fallback). No computer is needed; devices with an existing valid session can continue using it.
- **Auto-reconnect without stopping screen sharing (#31, thanks @chiparon):** During a network interruption, screen capture stays active and the session automatically retries for up to three minutes (six attempts maximum). A reconnected session may lose previous conversation context; tap Stop anytime to cancel.
- **Skydive protocol alignment (#27):** Adds Android handshake `session.context`, relative monotonic `sleep_mode`, `hangup` / `session.close`, and modifier & symbol shortcuts.

The new Android browser sign-in and automatic reconnection have passed unit tests and CI; real-device feedback is welcome in Issues and Discussions.

**Fastest on Android and desktop** requires ChatGPT Pro Max and may use up to about 10 times as much of your usage allowance as the default speed.

Allow installation from your browser or file manager if prompted. Enable the Skyphone accessibility service for control (Android may require allowing restricted settings in App info first). The default voice flow does not need overlay permission. Approve screen sharing when starting each session, and allow microphone access for voice and notifications for service status. Screen content is shared with the service; stop the session before opening sensitive content.

The release app (`com.skyphone.overlay`) installs alongside the debug preview (`.debug`) with separate data and permissions. Disable the preview service before enabling the release service.

**安卓 13 及以上** · 在手机上直接安装已签名的 APK，独立运行，无需电脑、USB、ADB 或桌面客户端。

安卓签名证书 SHA-256：`{cert}`

**v0.3.1 更新亮点：**
- **手机浏览器直接登录 ChatGPT（#34）：** 直接调起手机浏览器完成 ChatGPT 授权（Codex 公开 OAuth 客户端 + PKCE + 本机回环回调，凭据经 Android Keystore 加密存储，支持手动粘贴回调链接兜底），无需电脑；已有有效会话的设备可继续正常使用。
- **断网保留屏幕共享并自动重连（#31，感谢 @chiparon）：** 网络中断时保持屏幕采集，自动重试最长 3 分钟（最多 6 次）。重连后可能丢失此前的对话上下文，可随时点击停止取消恢复。
- **Skydive 协议对齐（#27）：** 补齐安卓握手 `session.context`、相对单调时钟 `sleep_mode`、`hangup` / `session.close` 以及修饰键与符号快捷键。

安卓新登录与断网自动重连已通过单元测试与 CI，欢迎通过 Issues 与 Discussions 反馈真机体验。

**安卓和桌面 App 的 Fastest 模式**仅限 ChatGPT Pro Max 用户，用量最高可能约为默认速度的 10 倍。

按提示允许浏览器或文件管理器安装应用。请为手机控制开启 Skyphone 无障碍服务（部分系统需先在应用信息中允许受限制的设置）。默认语音流程无需悬浮窗权限。每次启动会话时需同意系统屏幕共享，语音需要麦克风权限，通知用于显示服务状态。屏幕内容会发送到服务端，查看敏感信息前请停止会话。

正式版（`com.skyphone.overlay`）与带 `.debug` 后缀的体验版可并存，数据和权限相互独立。请先停用体验版服务，再启用正式版服务。

## Desktop & CLI / 桌面版与命令行

{downloads}

**What's new for Desktop & CLI in v0.3.1:**
- **Microphone mute stability (#23, thanks @ruichaowang):** Fixed a microphone mute deadlock and an uplink `select` panic.
- **Skydive protocol improvements (#27):** Aligned handshake context, relative monotonic sleep timing, hangup / session close, and keyboard modifier & symbol shortcuts.
- **Windows packaged notices (#26):** Kept `LICENSE` and `LICENSES/` byte-identical to their LF git blobs in Windows installers and CLI archives.

**桌面版与命令行 v0.3.1 更新：**
- **麦克风静音稳定性（#23，感谢 @ruichaowang）：** 修复电脑麦克风静音死锁与音频上行 `select` panic。
- **Skydive 协议改进（#27）：** 对齐握手上下文、相对单调时钟休眠计时、挂断与会话关闭，以及修饰键与符号快捷键。
- **Windows 包许可文件修复（#26）：** 确保 Windows 安装包与 CLI 压缩包内的 `LICENSE` 和 `LICENSES/` 与 git 仓库 LF 原始字节完全一致。

**Desktop preview & control:** Discover devices and preview locally before ChatGPT sign-in (no account quota used); sign in with a paid ChatGPT account with Skydive access for voice or text control. Only computer-based Android control requires ADB.

**Unsigned desktop packages:** macOS `.dmg` / `.app.tar.gz` are ad-hoc signed and not notarized — on first launch, right-click the app and choose **Open** (or allow it in System Settings → Privacy & Security if Gatekeeper blocks it). Windows `.msi` / `-setup.exe` are not code-signed — choose **More info → Run anyway** if SmartScreen warns.

**桌面预览与控制：** 无需登录即可发现设备并本地预览画面（不消耗账号额度）；使用语音或文字控制需登录已开通 Skydive 的 ChatGPT 付费账号。仅通过电脑控制安卓时需要 ADB。

**未签名安装包说明：** macOS `.dmg` / `.app.tar.gz` 为本地 ad-hoc 签名、未公证，首次打开请右键点击应用选择「打开」（如被 Gatekeeper 拦截，可在「系统设置 → 隐私与安全性」中允许打开）。Windows `.msi` / `-setup.exe` 未做代码签名，如 SmartScreen 提示请选择「更多信息 → 仍要运行」。

### Verify downloads / 校验下载

Run `shasum -a 256 -c SHA256SUMS.txt` (macOS/Linux) or `Get-FileHash -Algorithm SHA256` against `SHA256SUMS.txt` (Windows).
下载后请运行 `shasum -a 256 -c SHA256SUMS.txt`（macOS/Linux）或在 Windows 上用 `Get-FileHash -Algorithm SHA256` 对照 `SHA256SUMS.txt` 校验。


Source / 源码 `{sha}`

Skyphone is distributed under the MIT License. Third-party components retain their respective terms. See `LICENSE` and `LICENSES/` in each package.

Skyphone 采用 MIT 许可证。第三方组件保留各自的许可条款，详见每个分发包内的 `LICENSE` 和 `LICENSES/`。


