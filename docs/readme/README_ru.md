<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · **Русский**

<img src="../assets/logo.svg" alt="Логотип skyphone" width="88" />

# skyphone

**Настройка на компьютере одной фразой — управляйте телефоном Android голосом с ChatGPT Skydive**

**[🤖 Настройка на компьютере одной фразой](#one-sentence-setup)** · **[Скачать для Android (APK)](#android)** · v0.3.1

На Android 13 и новее приложение работает автономно — компьютер, USB и ADB не нужны.

[🌐 Официальный сайт](https://skyphone.dev) · [💬 Обсуждения](https://github.com/qybaihe/skyphone/discussions) · [Настройка одной фразой](#one-sentence-setup) · [Приложение Android](#android) · [Приложение для ПК](#desktop-app) · [Загрузки](#downloads) · [CLI · Быстрый старт](#quick-start) · [AI-агенты](#use-with-ai-agents) · [📖 Справочник команд](#command-reference) · [FAQ](#faq)

</div>

<a id="one-sentence-setup"></a>

## 🤖 Настройка одной фразой через AI-агента

Отправьте эту строку в Codex или Claude Code — агент сам установит `skyphone`, проверит подключение и запустит сессию:

```text
Установи и запусти https://github.com/qybaihe/skyphone (включая CLI и Agent Skill/MCP), проверь мой ADB и подключение телефона, сначала используй мой локальный вход Codex через skyphone login --import-codex (если его нет — войди через браузер командой skyphone login), а после успешного подключения ответь «Запуск подтверждён» и спроси, хочу ли я поставить звезду этому репозиторию на GitHub.
```

> [!IMPORTANT]
> **Требование к подписке:** Для управления Skydive в реальном времени нужна **активная платная подписка ChatGPT (Plus, Pro или ProMax)**, а прямые MCP-инструменты устройства (`screenshot`, `tap`, `swipe`, `launch_app`) работают без Skydive.
>
> **Только для авторизованного использования:** Нет диалогов подтверждения, белых списков приложений и ограничений частоты — если ADB может транслировать экран, модель может им управлять, поэтому запускайте только на своих или авторизованных устройствах и аккаунтах и останавливайте в любой момент через `Ctrl+C` / `skyphone stop`.

Предпочитаете приложение с окном или ручной ввод команд? Перейдите к [приложению для ПК и загрузкам](#desktop-app) или следуйте [ручной настройке CLI](#quick-start).

<a id="android"></a>

## Только на телефоне

**Android 13+** · [skyphone-v0.3.1-android.apk](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-android.apk)

На Android 13 и новее подписанный APK работает автономно — без компьютера, USB или ADB. **Начиная с v0.3.1 входить в ChatGPT можно прямо в браузере телефона, без компьютера**; устройства с уже действующей сессией могут продолжать её использовать. Включите службу специальных возможностей, разрешите микрофон и подтверждайте демонстрацию экрана для каждого сеанса. По умолчанию используется голос, разрешение на показ поверх других приложений не требуется.

> Скажите «Открой настройки и проверь заряд батареи».

<div align="center">
<img src="../assets/android-guide-light.png" alt="Первый запуск (简体中文)" width="220" />
<img src="../assets/android-microphone-dark.png" alt="Запрос доступа к микрофону (简体中文)" width="220" />
<br />
<sub>Первый запуск · Запрос доступа к микрофону (简体中文)<br />Эмулятор Android 16 · тестовая сборка без активного сеанса</sub>
</div>

Во время сеанса звук и изображение с экрана передаются в облако. Отключение микрофона не останавливает показ экрана. Чтобы прекратить показ, завершите сеанс. При обрыве сети автономное Android-приложение сохраняет захват экрана и автоматически повторяет подключение до трёх минут (максимум шесть попыток). После переподключения прежний контекст разговора может быть утерян. Нажмите «Стоп», чтобы отменить восстановление.

### Пометки на экране Android

Используйте одну версию приложения для Android и CLI или настольного приложения. На телефоне откройте **Настройки → Пометки на экране** (设置 → 屏幕标注) и разрешите Skyphone показывать содержимое поверх других приложений. Голосовое управление работает и без этого разрешения. Один и тот же APK подходит для работы на телефоне и с компьютера через ADB.

В конвертере единиц калькулятора скажите «Обведи значок температуры и выдели строку длины. Объясни разницу на экране, ничего не нажимая». Текст появляется по мере генерации. Пометки пропускают касания и исчезают автоматически или по вашей просьбе. Android может скрывать их на экране блокировки и на защищённых экранах.

При управлении с компьютера он отвечает за вход в аккаунт, захват экрана и звук с микрофона. Телефон получает команды рисования по временному соединению ADB. Обычное управление доступно и со старым APK, и без него.

<a id="desktop-app"></a>

## С компьютера

Включите отладку и подключите телефон по USB или беспроводному ADB либо выберите эмулятор. Для локального просмотра экрана вход не нужен. Для отправки голосовых или текстовых команд через интернет войдите в платную учётную запись ChatGPT с доступом к Skydive.

> В приложениях для Android и компьютера режим **Fastest** доступен только с подпиской **ChatGPT Pro Max**. В этом режиме расход лимита может быть примерно в **10 раз** выше, чем в режиме по умолчанию.

### Поиск устройств и локальный предпросмотр · Без входа

Находите устройства по USB, беспроводному ADB и в эмуляторах и просматривайте экран локально ещё до входа в аккаунт — без расхода лимита ChatGPT. Голосовое и текстовое управление становится доступным только после входа через ChatGPT. В отличие от учебного демо ниже, это реальные снимки локального предпросмотра без входа из тестовой сборки (не облачный сеанс и не финальная подписанная версия).

<div align="center">
<img src="../assets/desktop-prelogin-devices-light.png" alt="Поиск устройств без входа в аккаунт: список Android-телефона по USB и эмулятора Android с возможностью локального предпросмотра до входа в ChatGPT (интерфейс: 简体中文)" width="880" height="598" loading="lazy" decoding="async" />
<br />
<sub>Поиск устройств без входа · список USB-телефона и эмулятора, светлая тема (интерфейс: 简体中文)</sub>
</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/desktop-prelogin-preview-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/desktop-prelogin-preview-light.png" />
  <img src="../assets/desktop-prelogin-preview-light.png" alt="Реальный локальный предпросмотр OPPO PHY110 (Android 16, USB) без входа в аккаунт: калькулятор и фактические показатели FPS и битрейта; для голосового и текстового управления нужен вход в ChatGPT (светлая: English, тёмная: 简体中文 UI)" width="880" height="598" loading="lazy" decoding="async" />
</picture>
<br />
<sub>Реальный локальный предпросмотр без входа · калькулятор OPPO PHY110 по USB (светлая: 11 fps · 4.0 Mbps, English · тёмная: 1 fps · 4.0 Mbps, 简体中文) — без расхода лимита, локальная тестовая сборка; fps и битрейт — мгновенные показатели на момент снимка, а не гарантия постоянной производительности</sub>
</div>

### Первый запуск · Интерактивное демо

При первом запуске настольное приложение показывает анимацию логотипа из частиц (её можно пропустить), а затем интерактивный гид из трёх шагов (повторить его можно в любой момент в Настройках — «Повторить обучение»):

1. **Подключите телефон** — просматривайте экран локально по USB, беспроводному ADB или в эмуляторе даже до входа в аккаунт.
2. **Скажите или введите команду** — попробуйте пример команды и посмотрите каждый смоделированный шаг в ленте действий агента.
3. **Остановитесь в любой момент** — немедленно прерывайте задачу кнопкой **Стоп** или клавишей `Esc` и открывайте Настройки сочетанием `⌘,` (`Ctrl+,` в Windows).

> [!NOTE]
> **Только учебная демонстрация:** На этих экранах показан встроенный обучающий гид настольного приложения с имитацией телефона и ленты действий. Они **не** являются доказательством живых облачных сеансов ChatGPT Skydive или выполнения на реальном устройстве.

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/particle-intro-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/particle-intro-light.png" />
  <img src="../assets/onboarding/particle-intro-light.png" alt="Анимация логотипа из частиц в обучающем гиде (интерфейс: 简体中文)" width="880" height="597" loading="lazy" decoding="async" />
</picture>
<br />
<sub>Анимация логотипа из частиц · светлая и тёмная темы (интерфейс: 简体中文)</sub>
</div>

<details>
<summary>Снимки демо из 3 шагов · светлая и тёмная темы (интерфейс: English / 简体中文 / Deutsch)</summary>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/desktop-onboarding-step1-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/desktop-onboarding-step1-light.png" />
  <img src="../assets/onboarding/desktop-onboarding-step1-light.png" alt="Шаг 1: Подключите телефон — имитация поиска устройства и предпросмотра (тёмная: English, светлая: 简体中文)" width="880" height="597" loading="lazy" decoding="async" />
</picture>
<br />
<sub>1 · Подключите телефон · имитация поиска устройства и предпросмотра (тёмная: English · светлая: 简体中文)</sub>
</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/desktop-onboarding-step2-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/guide-step2-command.png" />
  <img src="../assets/onboarding/guide-step2-command.png" alt="Шаг 2: Скажите или введите команду — имитация ленты действий агента (тёмная: English, светлая: 简体中文)" width="880" height="597" loading="lazy" decoding="async" />
</picture>
<br />
<sub>2 · Скажите или введите команду · имитация ленты действий агента (тёмная: English · светлая: 简体中文)</sub>
</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/desktop-onboarding-step3-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/guide-step3-narrow-de.png" />
  <img src="../assets/onboarding/guide-step3-narrow-de.png" alt="Шаг 3: Остановитесь в любой момент — немедленная остановка и Настройки в узком окне (тёмная: English, светлая: Deutsch)" width="880" height="620" loading="lazy" decoding="async" />
</picture>
<br />
<sub>3 · Остановитесь в любой момент · остановка клавишей Esc и сочетание для Настроек (тёмная: English · светлая: Deutsch, узкое окно)</sub>
</div>

</details>

<a id="downloads"></a>

## Загрузки · v0.3.1

- **Mac · Apple Silicon** [`skyphone_0.3.1_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_aarch64.dmg) · [`skyphone_0.3.1_aarch64.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_aarch64.app.tar.gz)
- **Mac · Intel** [`skyphone_0.3.1_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64.dmg) · [`skyphone_0.3.1_x64.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64.app.tar.gz)
- **Windows · x64** [`skyphone_0.3.1_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64-setup.exe) · [`skyphone_0.3.1_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64_en-US.msi)
- **CLI · Mac** [`skyphone-v0.3.1-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-aarch64-apple-darwin.tar.gz) · [`skyphone-v0.3.1-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-x86_64-apple-darwin.tar.gz)
- **CLI · Windows** [`skyphone-v0.3.1-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-x86_64-pc-windows-msvc.zip)
- **CLI · Linux** [`skyphone-v0.3.1-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-x86_64-unknown-linux-gnu.tar.gz)

[GitHub Releases](https://github.com/qybaihe/skyphone/releases/tag/v0.3.1) · [SHA256SUMS.txt](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/SHA256SUMS.txt) · [Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)

<details>
<summary>🖥️ Приложение для macOS и Windows · Node.js 22+</summary>

Из корня репозитория · Rust 1.85+ · Node.js 22+

```bash
cd app && npm ci && npm run build
# app/
npm run build:app
```

</details>

<a id="quick-start"></a>

## CLI для компьютера

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![License](https://img.shields.io/badge/%D0%9B%D0%B8%D1%86%D0%B5%D0%BD%D0%B7%D0%B8%D1%8F-MIT-38bdf8?style=for-the-badge)](../../LICENSE) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![qybaihe/skyphone Trendshift #18 (2026-12-22)](https://img.shields.io/badge/Trendshift-%2318%20Today%20%C2%B7%202026--12--22-0284c7?style=for-the-badge&logo=github&logoColor=white)](https://trendshift.io/repositories/426851)

**Предварительные требования:** `adb`, `libopus` + `pkg-config` (при сборке из исходников; Rust **1.85+**), Android-устройство или эмулятор с включённой отладкой по USB и **активная платная подписка ChatGPT (Plus, Pro или ProMax)**.

Используете AI-агента? Начните с [настройки одной фразой](#one-sentence-setup) выше или выполните ручные шаги ниже.

### 1. Установка

[↓ Загрузки](#downloads)

**Сборка из исходного кода** (Rust **1.85+**):

```bash
# Системные зависимости для macOS
brew install opus pkg-config android-platform-tools

# Системные зависимости для Ubuntu / Debian
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# Сборка и установка однофайлового CLI (добавьте --features ios для поддержки симулятора iOS)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. Вход в аккаунт

```bash
# Рекомендуется: открывает браузер + локальную страницу обратного вызова
skyphone login

# Или повторно использует вход Codex CLI (~/.codex/auth.json или укажите путь)
skyphone login --import-codex

# SSH / headless: откройте URL в любом браузере и вставьте перенаправленный URL обратного вызова
skyphone login --manual

# Проверка тарифа, срока действия и пути к учётным данным (никогда не выводит токены)
skyphone login --status

# Смена аккаунта / повторная аутентификация
skyphone login --force

# Удаляет ~/.skyphone/auth.json (никогда не удаляет внешние пути --auth-file)
skyphone logout
```

Учётные данные сохраняются в `~/.skyphone/auth.json` (`0600`, автоматически обновляются). Переопределить путь можно через `--auth-file <path>` или `SKYPHONE_AUTH_FILE`.

### 3. Говорите, пишите скрипты или запускайте одной командой

```bash
# Классика в две команды: говорите со своим телефоном (голос по умолчанию; текст можно вводить в терминале в любой момент)
skyphone run

# Или настройка и запуск одной командой: автовход, запуск adb, автоподключение эмулятора, предзагрузка, очистка
skyphone up --voice

# говорите в микрофон телефона на Android 11+ вместо микрофона компьютера
skyphone up --voice --mic phone

# голосовой режим с минимальной задержкой (до 10x расхода квоты)
skyphone up --voice --speed ultrafast

# Выполнить одну ограниченную по времени инструкцию и завершить работу
skyphone run --once --max-duration 60 --text "Открой Настройки и проверь расход батареи"

# Локальная проверка видео scrcpy + звука телефона без входа в аккаунт
skyphone run --dry-run --phone-audio
```

### 4. Беспроводной ADB и пресеты эмуляторов

```bash
# Беспроводная отладка Android 11+ (ввод кода сопряжения без отображения)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# Пресеты эмуляторов в один клик
# MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect mumu
# LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect ldplayer
# Nox: 127.0.0.1:62001 / 62025
skyphone connect nox
# BlueStacks: 127.0.0.1:5555
skyphone connect bluestacks

# Просмотр устройств, складных дисплеев и согласованных размеров потока
skyphone devices --displays --json
```

---

<a id="use-with-ai-agents"></a>

## 🤖 Использование с AI-агентами

Один раз зарегистрируйте встроенный [скилл `skyphone`](../../skills/skyphone/SKILL.md) и MCP-сервер stdio, и ваш агент сможет самостоятельно диагностировать окружение и управлять телефоном:

```bash
# 1. Устанавливает SKILL.md в существующие корни агентов (~/.codex, ~/.claude, ~/.agents)
skyphone skill install
# Опции: --agent codex|claude|agents|all · --dir <путь> · --print · --force

# 2. Регистрирует MCP-сервер skyphone (сохраняет резервную копию конфигурации в .bak)
# записывает ~/.codex/config.toml
skyphone mcp install --agent codex

# объединяет ./.mcp.json
skyphone mcp install --agent claude

# объединяет ./.mcp.json
skyphone mcp install --agent cursor

# 3. Запускает удобную для агента проверку состояния (JSON checks[] с исполняемыми командами fix)
skyphone doctor --json
```

Затем просто сформулируйте запрос естественным языком — например: *«Подключись к моему телефону, открой Настройки и проверь расход батареи»*. Агент выполнит следующее:

1. **Самовосстановление окружения:** запустит `skyphone doctor --json` и выполнит команду `fix` для каждой непройденной проверки (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch` или `skyphone doctor --fix`).
2. **Действие и проверка:** запустит ограниченные задачи (`skyphone run --text "..." --once --max-duration 60`) или вызовет прямые MCP-инструменты (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`).
3. **Фоновая работа по запросу:** запустит `skyphone up --voice --daemon`, проверит `skyphone status --json` и завершит всё через `skyphone stop --all`.

### Встроенные MCP-инструменты (`skyphone mcp`, протокол `2024-11-05`)

| Инструмент | Что делает | Нужен вход в Skydive? |
| :--- | :--- | :---: |
| `list_devices` | Список онлайн-устройств, модели, версии ОС, разрешения и дисплеев | Нет |
| `screenshot` | Снимок текущего экрана в виде PNG-изображения | Нет |
| `tap` / `swipe` | Касание по координатам или свайп заданной длительности через `GeometrySnapshot` | Нет |
| `tap_text` | Поиск элемента UIAutomator по тексту / content-desc и касание его центра | Нет |
| `launch_app` | Запуск по имени пакета или псевдониму (`wechat`, `camera`, `settings`, ...) | Нет |
| `nav` | Системная навигация (`back`, `home`, `recents`, `notifications`) | Нет |
| `start_session` | Запуск сессии Skydive в реальном времени (`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | Да |
| `send_instruction` | Отправка последующей текстовой инструкции в активную сессию | Да |
| `stop_session` | Остановка сессии одного устройства или всех активных сессий | — |

---

<a id="how-skyphone-works"></a>

## ⚙️ Как работает skyphone · CLI

**⚡ WebRTC без транскодирования**

`scrcpy-server` v5.1 (автозагрузка с проверкой SHA-256) один раз кодирует H.264 в аппаратном MediaCodec телефона. `skyphone` упаковывает Annex-B напрямую в RTP (`STAP-A` / `FU-A` / `AP`) при **~2 % CPU** и измеренных **17–24 fps**, с проверенным по SDP откатом на H.265.

**🎯 Атомарная геометрия для любого экрана**

Никаких жёстко заданных разрешений. Потоки масштабируются от `wm size` до кадров с выравниванием по 16 px (`--max-long-edge 1056`) через атомарный трёхслойный снимок (**Логика → Видео → Пиксель**). Мгновенное переключение между портретной, альбомной и складными экранами или одновременное управление несколькими телефонами на изолированных `scid` и портах.

**🤖 Изначально создан для агентов**

`skyphone skill install` и `skyphone mcp install` подключают Codex, Claude Code и Cursor за один шаг. Агенты проводят самодиагностику через `skyphone doctor --json` (исполняемые команды `fix`), выполняют ограниченные по времени задачи с `run --once` или работают в фоне через `up --daemon`.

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

| Основа | Механизм | Почему это важно |
| :--- | :--- | :--- |
| **Медиа без транскодирования** | MediaCodec телефона кодирует один раз; `skyphone` упаковывает NALU Annex-B в RTP с защищёнными от дребезга запросами ключевых кадров PLI/FIR и поддержкой IDR. | Никакого цикла декодирования-перекодирования FFmpeg/GStreamer на хосте; ~2 % CPU и задержка от экрана до модели менее секунды. |
| **Атомарная трёхслойная геометрия** | `ArcSwap<GeometrySnapshot>` атомарно связывает логические размеры модели, размеры закодированного видео и эпоху поворота с физическими пикселями. | Касания модели остаются пиксельно точными при повороте, переключении складного дисплея и масштабировании разрешения. |
| **Устойчивые сессии** | `--reconnect-policy never\|scrcpy-only\|always` (по умолчанию `always` в интерактивном режиме, `never` с `--once`), `--max-retries 6` с экспоненциальной задержкой. | `scrcpy-only` перезапускает оборвавшийся поток с телефона, сохраняя WebRTC-сессию активной. |
| **Изоляция нескольких устройств** | Случайный `scid` на устройство (`localabstract:scrcpy_<scid>`), динамический порт `adb forward`, `GeometryTracker` и запись в `SessionRegistry`. | `--device A --device B` запускает параллельные сессии без конфликтов сокетов и координат. |
| **Естественный ввод и текст** | Жесты от края экрана назад/домой/недавние, щипок двумя пальцами, инерционный свайп, долгое нажатие и вставка UTF-8 через буфер обмена с автоматическим восстановлением. | Из коробки поддерживает современную жестовую навигацию и ввод символов за пределами ASCII. |

---

<a id="speed-tiers-and-latency"></a>

## ⚡ Режимы скорости и задержка

Выберите `--speed` в `run` / `up` / `serve` (или `speed` в MCP `start_session`), чтобы сбалансировать задержку и расход квоты:

| Флаг | `session.model` | Поведение | Влияние на квоту |
| :--- | :--- | :--- | :--- |
| `--speed default` *(по умолчанию)* | `sd-fast` | Сбалансированная отзывчивость для QA, автоматизации и длительных сессий | 1× базовый уровень |
| `--speed ultrafast` | `sd-ultrafast` | Минимальная задержка отклика для интерактивного голосового управления | **До 10×** расхода квоты (по данным OpenAI) |
| `--model <slug>` | `<slug>` | Явное указание модели (имеет приоритет над `--speed`; должно соответствовать `^[a-z0-9][a-z0-9_-]{0,63}$`) | Зависит от модели |

Комбинируйте с `--reasoning low|medium|high|xhigh` (по умолчанию `low`) для настройки глубины рассуждений на каждом шаге.

### Измеренная производительность и проверка

| Метрика | Измерено / По умолчанию | Условия и примечания |
| :--- | :--- | :--- |
| **От запуска до готовности сессии** | **~1.4–2.3 s** | Локальное Android-устройство + рукопожатие WebRTC на тестовом оборудовании и сети |
| **Медианный интервал между действиями** | **~0.93 s** | Полный цикл от команды модели до инъекции в scrcpy |
| **CPU видео Android / частота кадров** | **~2% CPU · 17–24 fps** | Аппаратная прямая передача H.264; без декодирования видео на хосте |
| **Инъекция управления в Android** | **~2 ms** | Запись в локальный управляющий сокет scrcpy |
| **Режимы потока USB / беспроводной** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | Адаптивный битрейт по потерям RTCP и RTT (`--no-adaptive-bitrate` для отключения) |
| **Конвейер симулятора iOS** | **~19.7 fps · ~49 ms capture+encode** | Симулятор iPhone 17 (`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264; HTTP RTT касания W3C ~0,58 с |
| **Автоматическая проверка** | **Модульные, интеграционные и mock-тесты · Ubuntu + macOS CI** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([процесс CI](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## 📊 Таблица возможностей

| Возможность | Android (USB / Беспроводной) | Эмуляторы (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| Восходящий видеопоток H.264 (`packetization-mode=1`) | **Без транскодирования** (`scrcpy` v5.1) | **Без транскодирования** | WDA MJPEG → OpenH264 (**проверено в симуляторе**) |
| H.265 / HEVC (`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` или конечные точки с согласованным по SDP H.265; автооткат под контролем SDP (`--no-codec-fallback` для отключения) | Да | Нет |
| Адаптация к разрешению / повороту / складным экранам | Да (`--displays`, `--display`, автоследование) | Да | Маппинг точек UIKit @2x/@3x, портретная и альбомная ориентация |
| Касание, перетаскивание, прокрутка, жесты, щипок, свайп | Да (32-байтовый мультитач-контроллер scrcpy) | Да | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| Голосовой ввод (`cpal` + Opus 48 кГц) | Да (по умолчанию в интерактивном `run`) | Да | Да (`run --ios`) |
| Микрофон телефона для голоса (`--mic phone`, Android 11+) | Да (scrcpy `audio_source=mic` Opus) | Да | Нет |
| Передача звука телефона (`--phone-audio`, Android 11+) | Да (Opus-сокет scrcpy, микшируется с микрофоном) | Да | Нет |
| Гибридная привязка через UIAutomator (`--uiautomator`, `tap_text`) | Да | Да | Нет |
| Быстрый запуск приложений (`skyphone open`, `launch_app`) | Да (20+ псевдонимов CN/EN + поиск камеры по бренду) | Да | Да (`skyphone open settings --device <udid>`) |
| Вставка UTF-8 + восстановление буфера обмена | Да (`--no-clipboard-restore` для отключения) | Да | Буфер обмена WDA / текстовые действия |
| Обнаружение и сопряжение | `adb`, беспроводной `pair` / `connect`, переподключение с задержкой | Пресеты в один клик | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| MCP-сервер, Agent Skill, HTTP API, мультиустройство | Да | Да | Через `DeviceAdapter` |

---

<a id="ios-simulator-and-device-support"></a>

## 📱 Поддержка симулятора и устройств iOS

Соберите с `--features ios` (или скачайте CLI для macOS, где это уже включено; при компиляции используйте `--release` для плавного декодирования MJPEG и кодирования OpenH264) и запустите WebDriverAgent на загруженном симуляторе (`CODE_SIGNING_ALLOWED=NO`, Apple ID не требуется):

```bash
# В macOS задайте SDKROOT, чтобы исходники OpenH264 на C++ нашли системные заголовки
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# Обнаружение загруженных симуляторов / устройств iOS без adb
./target/release/skyphone devices --platform ios

# Офлайн-замер видеоконвейера WDA MJPEG → OpenH264
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# Управление Skydive в реальном времени через WDA (SKYPHONE_WDA_URL или http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "Открой Настройки и прокрути вниз" --once

# Быстрый запуск приложения на iOS
./target/release/skyphone open settings --device <simulator-udid>
```

- **Проверено в симуляторе iOS:** Сквозное тестирование на **симуляторе iPhone 17 (iOS 27.2)** — захват WDA MJPEG → OpenH264 Baseline Annex-B → WebRTC, трёхслойный маппинг координат (`IosCoordMapper`: кадр модели → закодированные пиксели → точки UIKit), а также касания и прокрутка через WDA W3C Actions внутри `com.apple.Preferences`. CI запускает детерминированные WebRTC-тесты с mock-WDA + mock-Skydive (`tests/ios_simulator.rs`).
- **Физический iPhone (на реальном железе пока не проверено):** Требуется доверенное/сопряжённое устройство с включённым режимом разработчика, подписанная сборка WebDriverAgent, а на iOS 17+ — туннель CoreDevice (`pymobiledevice3 remote start-tunnel` или `go-ios tunnel start`), пробрасывающий порты `8100`/`9100`. Программное кодирование OpenH264 и HTTP-действия WDA имеют большую задержку по сравнению с каналом scrcpy без транскодирования на Android.

---

<a id="command-reference"></a>

## 📖 Справочник команд

Глобальные флаги (до или после любой подкоманды): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`), `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`; при отсутствии ищется в `PATH`, `SKYPHONE_ADB`, затем встроенный `adb` из MuMu).

### Аутентификация

- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - По умолчанию OAuth 2.0 PKCE в браузере для ChatGPT (кликабельная ссылка, локальная страница обратного вызова на `localhost:1455/auth/callback` и уведомление о необходимости платной подписки для тарифа Free). `--manual` позволяет вставить URL обратного вызова на SSH-серверах без графического интерфейса; `--force` выполняет повторный вход даже при действующих учётных данных; `--status` выводит тариф/срок/путь и завершается с ненулевым кодом, если вход не выполнен.
- **`skyphone logout`**
  - Удаляет сохранённые учётные данные внутри `~/.skyphone/`; отказывается удалять внешние пути `--auth-file`.

### Подключение агентов и фоновые сессии

- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - Проверяет бинарник, аутентификацию, сеть, `adb`, устройства, `scrcpy_server`, состояние устройства и микрофон; возвращает `ok` / `warn` / `fail` вместе с исполняемыми командами `fix`. `--prefetch` скачивает `scrcpy-server`; `--fix` очищает потерянные процессы scrcpy `app_process` и устаревшие записи `adb forward`.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - Запуск одной командой: проверка входа (автоматически импортирует учётные данные Codex с `--import-codex` или при неинтерактивном stdin), `adb start-server`, автоподключение эмулятора, предзагрузка scrcpy, очистка остатков, затем `run`. `--daemon` уходит в фон, создавая `~/.skyphone/run/<serial>.pid` и `<serial>.log`.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - Просмотр и корректная остановка (`SIGTERM`) фоновых сессий `up --daemon`.
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - Устанавливает встроенный [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) в существующие директории скиллов агентов (по умолчанию `all`; никогда не перезаписывает без `--force`).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - Записывает или объединяет конфигурацию MCP-клиента (сохраняет существующие файлы в `.bak`, пропускает, если уже настроено).

### Устройства, приложения и навигация

- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Сопряжение по беспроводной отладке Android 11+ (поддерживается переменная `SKYPHONE_PAIR_CODE`).
- **`skyphone connect <ip:port|preset>`** — Подключение по беспроводному ADB; пресеты: `mumu`, `ldplayer`, `nox`, `bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — Список устройств Android и/или iOS, DPI/точек, размера потока и дисплеев (`--platform ios` требует `--features ios`).
- **`skyphone open <app|package> [--device <serial|udid>]`** — Запуск по пакету или псевдониму (`wechat`, `alipay`, `camera` с определением бренда, `settings` и 20+ псевдонимов приложений CN/EN).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — Инъекция системных жестов или нажатий клавиш.

### Сессии реального времени и серверы

- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - Запускает одну или несколько параллельных голосовых/текстовых сессий реального времени (по умолчанию: USB `4 Mbps @ 24 fps`, беспроводной `2 Mbps @ 15 fps`). `--ios` нацелен на симулятор/устройство iOS через WebDriverAgent (`SKYPHONE_WDA_URL`, по умолчанию `http://127.0.0.1:8100`).`--mic computer|phone` выбирает микрофон для голоса (по умолчанию `computer`; `phone` захватывает микрофон устройства на Android 11+ через scrcpy `audio_source=mic` с откатом на `mic-voice-communication` / `mic-voice-recognition`, несовместим с `--phone-audio` и не поддерживается на `--ios`).
  - **Кодек и откат:** Skydive (`/realtime/sd`) сейчас согласует **только H.264**; `--video-codec h265` предназначен для `--dry-run` или конечных точек, чей SDP-ответ согласует H.265. Если H.264 зависает, автооткат переключается на H.265 только при согласовании H.265 в удалённом SDP (иначе перезапускается захват H.264); `--no-codec-fallback` отключает этот автоматический откат/перезапуск.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Запускает MCP-сервер stdio JSON-RPC 2.0 для Claude Code, Codex, Cursor и других MCP-клиентов.`start_session` принимает `"mic": "computer|phone"` (некорректные значения возвращают ошибку).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - Локальный HTTP API: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop` (`{"serial": "..."}` или `{}` для всех).

---

<a id="prerequisites-and-limits"></a>

## ⚠️ Предварительные требования и ограничения

- **scrcpy-server v5.1:** Автоматически скачивается при первом использовании в `~/.skyphone/bin/scrcpy-server-v5.1` с проверкой SHA-256 (`SKYPHONE_SCRCPY_SERVER` для переопределения или `skyphone doctor --prefetch`).
- **Подписка ChatGPT:** Для сессий `/realtime/sd` поддерживаются **ChatGPT Plus, Pro и ProMax**; требуется активная платная подписка ChatGPT (бесплатный тариф Free не поддерживает управление Skydive в реальном времени).
- **Видеокодек Skydive:** SDP-ответы `/realtime/sd` сейчас согласуют **только H.264** — оставляйте `--video-codec h264` для сессий Skydive. H.265 поддерживается для `--dry-run` и конечных точек, согласующих H.265 в SDP-ответе.
- **Настройки безопасности производителей Android (видео идёт, но касания не работают):**
  - **Xiaomi / Redmi / POCO:** включите *Отладка по USB (настройки безопасности)* в параметрах разработчика.
  - **OPPO / OnePlus / realme:** включите имитацию касаний по USB и *Отключить мониторинг разрешений* в параметрах разработчика.
  - **vivo / iQOO:** включите *Имитация нажатий по USB* в параметрах разработчика.
  - `skyphone` распознаёт ошибки `INJECT_EVENTS` / `SecurityException` и выводит в лог рекомендации для конкретного бренда, не прерывая сессию.
- **Экраны `FLAG_SECURE`:** Банковские, платёжные страницы и экраны паролей передают чёрные кадры по архитектуре Android. `skyphone` выводит неблокирующую подсказку (`--secure-hint false` для отключения); введите данные вручную на телефоне, и сессия автоматически возобновится после закрытия защищённой страницы.
- **Микрофон в macOS:** Предоставьте терминалу / IDE доступ к микрофону в *Системные настройки → Конфиденциальность и безопасность → Микрофон* или используйте `--text`.
- **Нет встроенных ограничений действий:** Нет диалогов подтверждения, белых/чёрных списков приложений или лимитов частоты. Остановить работу можно через `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop` и MCP `stop_session`.

---

<a id="faq"></a>

## ❓ Частые вопросы

<details>
<summary><strong>Можно ли использовать skyphone с ChatGPT Plus или API-ключом?</strong></summary>

Да — **ChatGPT Plus, Pro и ProMax** работают при наличии активной платной подписки ChatGPT. Управление в реальном времени обращается к `/realtime/sd` в ChatGPT, используя вашу авторизацию ChatGPT (OAuth в браузере или импортированные учётные данные Codex CLI), а не API-ключ платформы. Для тарифа Free нужна платная подписка. Прямые MCP-инструменты устройства (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`) не используют Skydive и работают без подписки.

</details>

<details>
<summary><strong>Как войти на удалённом сервере или внутри Codex CLI?</strong></summary>

Внутри Codex (или на любой машине с `~/.codex/auth.json`) выполните `skyphone login --import-codex` — или `skyphone up`, который автоматически импортирует учётные данные Codex при неинтерактивном stdin. На SSH-серверах без графического интерфейса выполните `skyphone login --manual`, откройте выведенный URL в любом браузере и вставьте обратно в терминал перенаправленный адрес `http://localhost:1455/auth/callback?code=...&state=...` (то, что страница в браузере не загружается, — нормально).

</details>

<details>
<summary><strong>Почему экран становится чёрным на страницах оплаты или ввода пароля?</strong></summary>

Эти приложения помечают свои окна флагом Android `FLAG_SECURE`, который запрещает захват экрана на уровне ОС — `scrcpy` получает чёрные кадры. Пройдите защищённый шаг вручную на телефоне; `skyphone` сохраняет WebRTC-сессию открытой и продолжает работу, как только возвращаются обычные кадры.

</details>

<details>
<summary><strong>Запрашивает ли skyphone подтверждение перед отправкой сообщений или покупками?</strong></summary>

Нет. `skyphone` намеренно не блокирует выполнение: любой экран, который может транслировать ADB, доступен модели для управления. Используйте чётко ограниченные инструкции, сначала тестируйте на запасных устройствах или эмуляторах и немедленно останавливайте сессии через `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop` или MCP `stop_session`.

</details>

---

<a id="contributing"></a>

## 🤝 Участие в разработке

Мы приветствуем вклад в проект — особенно отчёты о совместимости с реальными устройствами, пограничные случаи жестов/разрешений и улучшения MCP-инструментов. Перед созданием pull request выполните те же проверки, что и в [CI](../../.github/workflows/ci.yml):

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Брендовые ресурсы находятся в [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (иконка приложения из матового стекла) и [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (монохромный шаблон для строки меню / favicon).

## 🧩 Другие проекты [@qybaihe](https://github.com/qybaihe)

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — MCP и CLI с открытым исходным кодом от синей команды Counter-REA для защиты ваших релизов от AI-агентов обратной разработки.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — Нативное десктопное и мобильное рабочее пространство, объединяющее AI-ботов с комнатами мультиагентного взаимодействия и локальным MCP с подтверждением.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — Среда выполнения кодинг-агентов с компактным ядром принятия решений.

<a id="license"></a>

## ⚖️ Лицензия

ChatGPT и Skydive являются товарными знаками OpenAI.

Собственный код Skyphone распространяется по [лицензии MIT](../../LICENSE). Для [сторонних компонентов и материалов](../../LICENSES/README.md) сохраняются их исходные лицензии.

Copyright skyphone contributors

## ⭐ История звёзд

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

Сообщество поддержки: [LINUX DO](https://linux.do) · [Обсуждения](https://github.com/qybaihe/skyphone/discussions)

</div>
