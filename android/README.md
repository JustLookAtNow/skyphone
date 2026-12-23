# Skyphone Android

手机独立运行。麦克风与远端回复使用原生 WebRTC 音轨，服务端是否下发语音取决于会话能力。控制流程为
`MediaProjection` 本机采屏 → `org.webrtc` H.264 推流至 ChatGPT Skydive (`/realtime/sd`) → `skydive_v1` DataChannel 接收 `computer.*` 动作 → 通过无障碍服务或 Root 执行触控与输入 → 回传 `computer.command.results`。

## 构建要求

- JDK 21（例如 `export JAVA_HOME=/opt/homebrew/opt/openjdk@21`）
- Android SDK：`platform-tools`、`platforms;android-36`、`build-tools;36.0.0`
  （`export ANDROID_HOME=~/Library/Android/sdk`）
- Gradle Wrapper 8.11.1 + AGP 8.9.1 + Kotlin 2.0.21

```sh
cd android
./gradlew testDebugUnitTest assembleDebug
# 产物：app/build/outputs/apk/debug/app-debug.apk
```

## 使用

- 首次打开请阅读语音与屏幕共享说明，连接账号，再按首页提示开启麦克风并选择操作方式。默认使用无障碍服务，已 Root 的手机也可以选择「使用 Root」。普通语音操作无需悬浮窗权限。设备已就绪时，从图标打开会请求系统屏幕共享，确认后等到「可以说话了」再开口。Android 每次会话都需要重新同意共享。
- 无需电脑即可直接登录：点击「使用 ChatGPT 登录」后，App 启动一个 5 分钟自动停止的 `specialUse` 前台服务在本机 `127.0.0.1:1455` 监听 `/auth/callback`，并用 Chrome Custom Tabs（不可用时回退系统浏览器）打开授权页。授权参数与桌面端 `src/auth.rs` 一致（`client_id=app_EMoamEEZ73f0CkXaXp7hrann`、`redirect_uri=http://localhost:1455/auth/callback`、`scope="openid profile email offline_access"`、PKCE S256）。浏览器回调经 `state` 校验后先关闭回环监听，再兑换令牌并返回 App，换取的 `access_token` 与 `chatgpt_account_id` 可直接用于 `/realtime/sd` 实时会话。
- 若 1455 端口被占用，或浏览器/VPN 无法自动回跳，可在账号页手动粘贴完整回调链接（或 `code=...&state=...` 参数）完成登录，解析规则与桌面 `skyphone login --manual` 一致。
- `access_token`、`refresh_token`、`id_token`、`account_id` 与过期时间使用 AndroidKeyStore AES-GCM 加密保存，不写入日志。会话启动或 Fastest 预检前若令牌临近过期（60 秒余量）会自动用 `refresh_token` 续期（遵循应用内 HTTP 代理设置）；遇到 401 或刷新令牌失效会提示重新登录，不静默重试。已有应用目录内有效 `auth.json` 会话继续兼容。「切换账号」使用 `prompt=select_account`，「退出登录」会结束当前会话并清除凭据与 Keystore 密钥。
- 说明：Android 登录复用 Codex 公开 OAuth 客户端（`app_EMoamEEZ73f0CkXaXp7hrann`），本项目与 OpenAI 无隶属关系；真实账号登录、回跳与实时会话仍需在真机上实测。详见[登录接入说明](app-links/README.md)。
- 语音和屏幕会发往所选服务。连续多轮复用同一连接，不转写麦克风输入。说话期间本地暂停播放回复，服务端决定是否取消已有回复和动作。静音仅关闭语音上行，屏幕和指令仍可用。
- 首页或系统通知可以静音、恢复和停止。通知被禁用时，可用会话控制条或回到首页停止。网络短暂中断时，应用会保留屏幕共享和静音状态，等待连接恢复。若连接持续中断，会在三分钟内自动重连，最多尝试六次。新连接可能丢失之前的对话上下文。点击停止可取消重连并结束共享。失去音频焦点、共享终止、无障碍服务被关闭或重连超时后，需要主动重试。
- Android 16 允许提升通知时请求 [Live Updates](https://developer.android.com/develop/ui/views/notifications/live-update)，最终样式由系统决定。其余情况使用普通前台通知。[OPPO 流体云](https://open.oppomobile.com/documentation/page/info?id=12965) 另需泛在服务卡片项目、API 2.0、UPK/OML 模板及相应配置。本项目未接入该厂商服务。
- Default 使用 `sd-fast`。Fastest 使用 `sd-ultrafast`，仅支持 ChatGPT Pro Max，可能消耗最高约 10 倍额度。切换保存在 `skyphone_prefs.speed_tier`，下次会话使用新档位。
- 仅 Fastest 在启动前实时检查当前账号（若令牌临近过期会先自动续期，401 会提示重新登录）。旧版记忆档位和更换账号后需要先看提示。未确认资格时可重试或切回 Default，应用不会自行降档。升级后点「重新检查」。资格查询只访问 chatgpt.com，使用账号登录令牌和账号 ID，不发送麦克风或画面。
- 套餐判断依据为 OpenAI Codex 的 [usage 枚举](https://github.com/openai/codex/blob/main/codex-rs/codex-backend-openapi-models/src/models/rate_limit_status_payload.rs) 与 [账号清单结构](https://github.com/openai/codex/blob/main/codex-rs/backend-client/src/types.rs)。仅接受匹配账号的服务端 `plan_type=promax`。普通 `pro`、`prolite`、昵称和本地凭据中的套餐字段都不放行。接口缺少账号标识或套餐字段时再查账号清单，仍无法匹配则明确提示。资格交接仅在内存中保留 90 秒且只能用一次。最终模型可用性由服务端决定。
- 「设置 → 网络」仅提供可选 HTTP 代理，留空或清除后使用系统网络。「设置 → 诊断与测试」包含中文输入、防截屏和日志。会话不会自动保存画面，手动保存前请确认没有敏感内容。

## 屏幕标注

首次开始会话时，可点「去设置」并允许 Skyphone 显示在其他应用上层。点「暂不开启」仍可使用语音。之后可在「设置 → 屏幕标注」中管理权限，单独开关会话控制条、文字回复和圈选高亮。共享整个屏幕时，控制条和标注也会入画。Android 可能在安全页面隐藏悬浮窗。

- 手机独立会话把计时、静音状态、流式字幕和「停止」放在同一个悬浮窗里。连接时显示 `00:00`，首次进入「可以说话了」时开始计时，短暂重连期间继续计时。拖动图标或时间可移动整个窗口，轻点可收起或展开字幕。长字幕可上下滚动。「停止」始终可用，点按后同时结束语音与屏幕共享。
- 圈选和高亮仍跟随屏幕目标，悬浮窗外的点击会传给下方应用。可调整字号、停留时间和文字回复透明度（默认 0%，最高 70%）。透明度立即生效并自动保存，只影响文字和底色。自动模式下图形停留约 12 秒，文字按长度停留 12 至 45 秒。屏幕尺寸变化、锁屏或会话结束会清除标注。
- 手机连接时按标注窗口的可用性声明绘图和文字预览能力。仅开启控制条时不请求标注。流式文字按指令 ID 更新，只有最终指令返回执行结果。应用输入与屏幕回复分别处理。关闭控制条后，文字回复仍可显示在对应的屏幕位置。

电脑模式复用同一 APK 的绘制窗口。启动电脑端前请结束手机独立会话。CLI 和桌面端按顺序探测正式包、调试包中的标注服务，通过临时 ADB 转发连接。服务由系统 DUMP 权限保护，校验本地连接的调用方和本次会话标识。它仅接收绘图消息，USB 断开、连接超时或会话结束后关闭。普通控制可在未安装兼容服务或未授权时继续运行。

### 验证

1. 安装当前源码构建的 APK，在手机上开启悬浮窗权限，打开计算器的换算页。
2. 从仓库根目录运行下方命令，确认圆圈、文本和高亮框出现。点按被标记的入口，确认触摸能穿过标注层。
3. 停止会话，确认窗口消失，使用 `adb forward --list` 检查本次会话的转发已清理。
4. 关闭悬浮窗权限后重新启动，确认普通控制仍可使用。手机独立模式需已有有效账号及录屏授权。
5. 手机独立模式下同时开启控制条和标注，检查字幕只在控制条下方显示。拖动、收起、展开、滚动长字幕，调整字号和透明度，确认「停止」始终清晰可用。点按圈选位置，检查下方应用能收到点击。停止后窗口和标注都应消失。

```sh
cargo run -- run --text "圈出温度图标，高亮长度一行，写一句解释，只标注，不点击" --max-duration 30
```

## Root 模式

1. 在「设置 → Root 模式」点「验证并开启」，通过手机的 Root 管理器授予 Skyphone 权限。验证通过后，无需开启无障碍服务。切换操作方式前请先停止会话。
2. 在「设置 → 诊断与测试」中测试长按、滑动和双指缩放，输入框会接收手势并反馈结果。也可以测试点按并输入「你好，Skyphone」。这两项测试均无需登录或共享屏幕。中文等虚拟键盘无法键入的文字会替换系统剪贴板内容。
3. 启动语音控制时仍需登录 Skyphone、允许麦克风并确认系统共享。应用复用自己保存的登录状态，Root 模式不读取其他应用的凭据。

每次会话通过 `su` 启动一个输入进程，复用到会话结束。支持点击、长按、多点路径拖拽、滚动、快速滑动、双指缩放、系统导航和编辑快捷键。授权失败或输入进程断开时会中断会话，需检查授权或手动关闭 Root 模式。不同系统对输入注入的支持可能有差异，可先通过诊断页验证。

### LSPosed 增强（可选）

Skyphone APK 内置现代 Xposed 模块（API 101+）。在 LSPosed 管理器中启用 Skyphone，保留推荐的「系统框架」静态作用域并重启手机。开启 Root 模式后，可在「设置 → LSPosed 增强」查看连接状态和使用说明。

模块在系统框架的虚拟显示创建过程中增强 Skyphone Root 会话的采屏能力。屏幕共享仍使用系统 MediaProjection 授权，点击和滑动复用 Root 输入。部分厂商的额外隐私屏蔽、硬件 DRM 和专用防注入机制仍可能有限制。

启用后原本受保护的画面可能进入系统屏幕共享并发送给 ChatGPT。如果已安装具有相同能力的模块，可以忽略 Skyphone 自带的 LSPosed 增强功能。

在其他应用中输入中文时，特权进程负责写入剪贴板并核对本次写入的唯一标记。校验只读取剪贴板描述，不读取原有文字。写入被拒绝、无法核对标记或内容超过单次 256 KiB 的 UTF-8 传输上限时，本次输入会返回失败，不发送粘贴键。无需更改 Skyphone 普通应用进程的后台剪贴板权限。

## 开发调试

手机独立运行时无需 ADB。电脑控制模式通过 ADB 连接同一台手机。

```sh
PKG=com.skyphone.overlay.debug
adb install app/build/outputs/apk/debug/app-debug.apk
adb shell pm grant $PKG android.permission.POST_NOTIFICATIONS
# 以下仅用于无障碍模式，Root 模式跳过
adb shell appops set $PKG ACCESS_RESTRICTED_SETTINGS allow
adb shell settings put secure enabled_accessibility_services \
  $PKG/com.skyphone.overlay.input.SkyAccessibilityService
adb shell settings put secure accessibility_enabled 1
```

普通用户手动开启步骤见 `../docs/android-overlay-feasibility.md`。

## 网络调试

- 实时连接固定访问 `https://chatgpt.com/realtime/sd`，禁用重定向。升级后清除旧的自定义目标，保留已设置的代理。只使用可信的 HTTP 代理，地址可写为 `host:port`，省略端口时沿用 7890。
- 网络：若手机无法直连 `chatgpt.com`，调试期可在 Mac 上执行
  `adb reverse tcp:7890 tcp:7890`，并在 App 的「HTTP 代理」中填入 `http://127.0.0.1:7890`。
  注意 HTTP 代理仅承载应用内 HTTPS 请求（TCP CONNECT），WebRTC 媒体（ICE/UDP）仍由手机直接连接远端候选地址。

## 目录结构

- `MainActivity.kt`：首页状态、权限引导、浏览器登录和录屏授权
- `ui/Brand.kt`、`ui/Guide.kt`、`ui/SettingsPage.kt`：原生粒子标志、本地教学和设置
- 正式图标：`mipmap-anydpi-v26/ic_launcher.xml` 与 `ic_launcher_round.xml` 使用 `drawable/ic_launcher_background.xml`（全出血浅灰渐变，无白边）、`ic_launcher_foreground.xml`（蓝色双弧倾斜手机，位于 66dp 安全区内）与 `ic_launcher_monochrome.xml`（Android 13+ 主题单色）；`drawable/ic_splash_logo.xml` 用于深浅色启动画面，`drawable/mark.xml` 为 24dp 通知栏小图标
- `ui/SessionOverlay.kt` 管理手机独立模式的会话悬浮窗，包含计时、静音状态、停止按钮，以及控制条启用时的流式字幕。`marks/MarkWindow.kt` 负责屏幕图形标注，以及关闭控制条和电脑模式时的流式字幕与标注。
- `service/OverlayService.kt`：前台服务（`microphone` + `mediaProjection`）、会话生命周期、旋转监听、命令队列
- `service/SignInService.kt`：浏览器登录期间的短生命周期前台服务（`specialUse`，5 分钟超时自动停止），防止浏览器前台时系统冻结本机回环监听
- `net/ChatGptOAuth.kt`、`net/LoopbackServer.kt`、`net/SignIn.kt`、`net/TokenStore.kt`、`net/SessionRefresher.kt`、`net/AuthManager.kt`：Codex 公开客户端 PKCE 授权、`127.0.0.1:1455` 回环监听与 302 跳回、手动粘贴解析、AndroidKeyStore AES-GCM 加密存储、代理感知的令牌兑换与自动续期，以及既有 `auth.json` 兼容
- VoiceAudio.kt 负责音频焦点、耳机路由和释放，TurnMeter.kt 仅用 PCM 能量估计话末与插话，不缓存语音
- `capture/ProjectionCapturer.kt`：`MediaProjection` → `VirtualDisplay` → `SurfaceTextureHelper` → WebRTC `VideoFrame`，可手动导出采屏 PNG
- `capture/Geometry.kt`：16 像素对齐、长边 ≤1056 的编码尺寸计算与物理/编码坐标映射
- `webrtc/SkydiveRtcClient.kt`：SDP offer/answer 握手、H.264 `42e01f` 优先协商、`skydive_v1` DataChannel 协议与 RTC 统计
- `net/SkydiveApi.kt`：握手报文与速度档位（Default `sd-fast` / Fastest `sd-ultrafast`），首页可切换并持久化到 `SharedPreferences`
- `input/InputBackend.kt`、`input/SkyAccessibilityService.kt` & `input/CommandExecutor.kt`：点按、右键长按（600ms）、滑动/拖拽、`continueStroke`、多指 pinch 实验、Back/Home/Recents、`inputMethod.commitText` / `ACTION_SET_TEXT` 文字输入，以及无 IME 连接时的 `ACTION_IME_ENTER` 回退；未处理的按键如实回执 `failed` + `code`，展示指令只交给标注窗口处理，窗口不可用或不支持的绘制指令返回 `failed`，不触发触摸输入
- `service/SessionHealthGuard.kt`：区分无障碍短时重绑与真实撤权；短时解绑（设置仍开启）提供 3 秒宽限，宽限期内暂停实体动作、丢弃期间到达的批次并如实回执 `failed: accessibility_not_connected`（不积压重放），重连后复查会话、采屏与旋转有效性；真实撤权、超时、系统静音、用户停止或共享结束立即完整释放且不自动重启
- `input/RootInputConnection.kt` 负责授权、进程和管道，`input/RootInputBackend.kt` 将手势与按键转换为输入事件。待粘贴文字经私有管道传给 `input/RootClipboard.kt`，不进入命令行或日志。`input/RootInputMain.kt` 在特权进程内调用系统输入服务，Android 13 使用 [InputManager](https://android.googlesource.com/platform/frameworks/base/%2B/refs/heads/main/core/java/android/hardware/input/InputManager.java)，Android 14 及以上使用 [InputManagerGlobal](https://android.googlesource.com/platform/prebuilts/fullsdk/sources/%2B/refs/heads/androidx-datastore-release/android-34/android/hardware/input/InputManagerGlobal.java)。
- JVM 单测覆盖命令执行、Root 手势与通信、无障碍恢复、登录、会话重连和音视频协议。CI 运行 `./gradlew --no-daemon testDebugUnitTest testReleaseUnitTest lintDebug`。

## 语音验证

在获准使用的测试设备与账号上分别测 Default 和 Fastest。每档从图标启动，确认系统共享后进行三轮无敏感内容的操作，第二轮在回复中插话。检查外放回声、耳机插拔、来电中断、系统关闭麦克风、静音和停止。旋转、切换任务及从通知返回不应重新请求权限。停止后核对系统麦克风和共享指示，确认返回首页不会自动重连。

adb logcat -s SkyOverlay 中的 voice 时间均为单调时钟毫秒。readyMs 从 Activity 创建、新启动意图或点击开始至首个采集缓冲区和 session.created 均到达。permissionsMs 是系统授权和跳转设置耗时，netStartMs 是两者之差，包含本地准备。remoteDecodedMs 从 RTC 建联开始至首个有能量的远端 PCM 帧。turn 从 1 开始，warm 表示后续轮。actionMs 和 decodedMs 从最近一次本地能量超过门限至首次开始执行命令批次和首次远端非静音解码估算，要求至少 160 ms 静音确认话末。环境噪音、串音、重叠发言、过早返回和无语音下行都可能导致误差或缺样。解码时刻不等于扬声器出声时刻。
