<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · **Deutsch** · [Español](README_es.md) · [Français](README_fr.md) · [Русский](README_ru.md)

<img src="../assets/logo.svg" alt="skyphone-Logo" width="88" />

# skyphone

**Am Computer mit einem Satz einrichten — dein Android-Smartphone per Sprache mit ChatGPT Skydive steuern**

**[🤖 Ein-Satz-Setup für den Computer](#one-sentence-setup)** · **[Android-Download (APK)](#android)** · v0.3.1

Unter Android 13+ läuft die eigenständige App ganz ohne Computer, USB oder ADB.

[🌐 Offizielle Website](https://skyphone.dev) · [💬 Diskussionen](https://github.com/qybaihe/skyphone/discussions) · [Ein-Satz-Setup](#one-sentence-setup) · [Android-App](#android) · [Desktop-App](#desktop-app) · [Downloads](#downloads) · [CLI · Schnellstart](#quick-start) · [KI-Agenten](#use-with-ai-agents) · [📖 Befehlsreferenz](#command-reference) · [FAQ](#faq)

</div>

<a id="one-sentence-setup"></a>

## 🤖 Ein-Satz-Setup mit Ihrem KI-Agenten

Senden Sie diese Zeile an Codex oder Claude Code, um `skyphone` automatisch zu installieren, die Verbindung zu prüfen und zu starten:

```text
Richte https://github.com/qybaihe/skyphone ein und starte es (installiere das CLI sowie dessen Agent Skill/MCP), prüfe meine ADB- und Telefonverbindung, nutze zuerst meinen lokalen Codex-Login über skyphone login --import-codex (falls nicht vorhanden, melde dich per Browser mit skyphone login an) und antworte nach erfolgreicher Verbindung mit "Start bestätigt" und frage mich, ob ich diesem Repository auf GitHub einen Stern geben möchte.
```

> [!IMPORTANT]
> **Abo-Voraussetzung:** Die Live-Steuerung mit Skydive erfordert ein **aktives kostenpflichtiges ChatGPT-Abo (Plus, Pro oder ProMax)**; direkte MCP-Gerätetools (`screenshot`, `tap`, `swipe`, `launch_app`) funktionieren ohne Skydive.
>
> **Nur für autorisierte Nutzung:** Keine Bestätigungsdialoge, App-Allowlists oder Ratenlimits — was ADB spiegeln kann, kann das Modell bedienen; nutzen Sie es nur auf eigenen oder autorisierten Geräten und Konten und stoppen Sie jederzeit mit `Ctrl+C` / `skyphone stop`.

Du bevorzugst eine App mit Fenster oder manuelle Befehle? Sieh dir die [Desktop-App & Downloads](#desktop-app) an oder folge dem [manuellen CLI-Setup](#quick-start).

<a id="android"></a>

## Direkt auf dem Smartphone

**Android 13+** · [skyphone-v0.3.1-android.apk](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-android.apk)

Ab Android 13 läuft die signierte APK eigenständig ohne Computer, USB oder ADB. **Ab v0.3.1 kannst du dich direkt im Browser deines Smartphones bei ChatGPT anmelden – ganz ohne Computer**; Geräte mit einer bereits gültigen Sitzung können sie weiterhin nutzen. Aktiviere den Bedienungshilfedienst, gib das Mikrofon für Sprache frei und bestätige die Bildschirmfreigabe für jede Sitzung. Sprache ist voreingestellt; eine Overlay-Berechtigung ist unnötig.

> Sag „Öffne die Einstellungen und prüfe den Akkustand.“

<div align="center">
<img src="../assets/android-guide-light.png" alt="Einführung (简体中文)" width="220" />
<img src="../assets/android-microphone-dark.png" alt="Mikrofonfreigabe (简体中文)" width="220" />
<br />
<sub>Einführung · Mikrofonfreigabe (简体中文)<br />Android 16 im Emulator · Testversion ohne aktive Sitzung</sub>
</div>

Während der Sitzung werden Ton und Bildschirm an die Cloud übertragen. Auch bei stummgeschaltetem Mikrofon bleibt der Bildschirm freigegeben. Beende die Sitzung, um die Freigabe zu stoppen. Bei einer Netzwerkunterbrechung hält die eigenständige Android-App die Bildschirmaufnahme aktiv und versucht bis zu drei Minuten lang automatisch eine Wiederverbindung (maximal sechs Versuche). Dabei kann der bisherige Gesprächskontext verloren gehen. Tippe auf „Stopp“, um die Wiederherstellung abzubrechen.

### Bildschirmmarkierungen auf Android

Verwenden Sie dieselbe Version der Android-App und der CLI oder Desktop-App. Erlauben Sie Skyphone auf dem Smartphone unter **Einstellungen → Bildschirmmarkierungen** (设置 → 屏幕标注), Inhalte über anderen Apps anzuzeigen. Die Sprachsteuerung funktioniert auch ohne diese Berechtigung. Dieselbe APK unterstützt Sitzungen auf dem Smartphone und über ADB.

Probieren Sie in der Einheitenumrechnung des Taschenrechners „Kreise das Temperatursymbol ein und hebe die Zeile für Länge hervor. Erkläre den Unterschied auf dem Bildschirm, ohne etwas anzutippen.“ Der Text erscheint nach und nach. Markierungen lassen Berührungen durch und verschwinden automatisch oder auf Zuruf. Android kann sie auf dem Sperrbildschirm und in geschützten Ansichten ausblenden.

Bei einer Sitzung vom Computer aus übernimmt dieser Anmeldung, Bildschirmaufnahme und Mikrofoneingabe. Die Zeichenbefehle gelangen über eine temporäre ADB-Verbindung zum Smartphone. Die normale Steuerung funktioniert auch mit einer älteren APK oder ohne installierte APK.

<a id="desktop-app"></a>

## Vom Computer aus

Aktiviere das Debugging und verbinde dein Gerät per USB oder drahtlosem ADB oder wähle einen Emulator. Die lokale Vorschau funktioniert ohne Anmeldung. Für Sprach- oder Textbefehle über das Internet benötigst du ein angemeldetes, kostenpflichtiges ChatGPT-Konto mit Skydive-Zugang.

> In der Android- und Desktop-App ist **Fastest** nur mit **ChatGPT Pro Max** verfügbar. Der Verbrauch kann bis zu etwa **10-mal** so hoch sein wie im Standardmodus.

### Geräteerkennung & lokale Vorschau · Ohne Anmeldung

Erkenne USB-, Wireless-ADB- und Emulator-Geräte und sieh den Bildschirm schon vor der Anmeldung lokal in der Vorschau — ganz ohne Verbrauch deines ChatGPT-Kontingents. Sprach- und Textsteuerung werden erst nach der Anmeldung bei ChatGPT freigeschaltet. Im Gegensatz zur simulierten Einführung weiter unten zeigen diese Aufnahmen die echte abgemeldete Ansicht aus einem lokalen Testbuild (keine Cloud-Sitzung und kein signierter Release-Build).

<div align="center">
<img src="../assets/desktop-prelogin-devices-light.png" alt="Geräteerkennung im abgemeldeten Zustand mit USB-Android-Gerät und Android-Emulator; lokale Vorschau vor der ChatGPT-Anmeldung möglich (Oberfläche: 简体中文)" width="880" height="598" loading="lazy" decoding="async" />
<br />
<sub>Geräteerkennung ohne Anmeldung · USB-Gerät &amp; Emulator-Liste, helles Design (Oberfläche: 简体中文)</sub>
</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/desktop-prelogin-preview-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/desktop-prelogin-preview-light.png" />
  <img src="../assets/desktop-prelogin-preview-light.png" alt="Echte lokale Vorschau eines OPPO PHY110 (Android 16, USB) im abgemeldeten Zustand mit Taschenrechner sowie tatsächlicher Bildrate und Bitrate; Sprach- und Textsteuerung erfordert ChatGPT-Anmeldung (hell: English, dunkel: 简体中文 UI)" width="880" height="598" loading="lazy" decoding="async" />
</picture>
<br />
<sub>Echte lokale Vorschau ohne Anmeldung · OPPO PHY110 Taschenrechner über USB (hell: 11 fps · 4.0 Mbps, English · dunkel: 1 fps · 4.0 Mbps, 简体中文) — ohne Kontingentverbrauch, lokaler Testbuild; fps und Bitrate sind Momentwerte zum Aufnahmezeitpunkt, keine Zusage dauerhafter Leistung</sub>
</div>

### Erste Schritte · Interaktive Demo

Beim ersten Start zeigt die Desktop-App ein überspringbares Partikel-Logo-Intro gefolgt von einer dreistufigen Einführung (jederzeit über „Einführung erneut ansehen“ in den Einstellungen abrufbar):

1. **Telefon verbinden** — Sieh deinen Bildschirm per USB, drahtlosem ADB oder Emulator lokal in der Vorschau, auch vor der Anmeldung.
2. **Befehl sprechen oder tippen** — Teste einen Beispielbefehl und verfolge jeden simulierten Schritt in der Agent-Aktivität.
3. **Jederzeit stoppen** — Breche sofort mit **Stopp** oder `Esc` ab und öffne die Einstellungen jederzeit mit `⌘,` (`Ctrl+,` unter Windows).

> [!NOTE]
> **Nur zur Veranschaulichung:** Diese Ansichten zeigen die integrierte Einführung der Desktop-App mit einem simulierten Telefon und simulierten Aktivitäten. Sie sind **kein** Nachweis für Live-Cloud-Sitzungen mit ChatGPT Skydive oder für die Ausführung auf einem echten Gerät.

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/particle-intro-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/particle-intro-light.png" />
  <img src="../assets/onboarding/particle-intro-light.png" alt="Partikel-Logo-Intro der Desktop-Einführung (Oberfläche: 简体中文)" width="880" height="597" loading="lazy" decoding="async" />
</picture>
<br />
<sub>Partikel-Logo-Intro · helles &amp; dunkles Design (Oberfläche: 简体中文)</sub>
</div>

<details>
<summary>Screenshots der 3-Schritte-Demo · helles &amp; dunkles Design (Oberfläche: Deutsch / English / 简体中文)</summary>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/desktop-onboarding-step1-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/desktop-onboarding-step1-light.png" />
  <img src="../assets/onboarding/desktop-onboarding-step1-light.png" alt="Schritt 1: Telefon verbinden — simulierte Gerätesuche und Vorschau (dunkel: English, hell: 简体中文)" width="880" height="597" loading="lazy" decoding="async" />
</picture>
<br />
<sub>1 · Telefon verbinden · simulierte Gerätesuche &amp; Vorschau (dunkel: English · hell: 简体中文)</sub>
</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/desktop-onboarding-step2-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/guide-step2-command.png" />
  <img src="../assets/onboarding/guide-step2-command.png" alt="Schritt 2: Befehl sprechen oder tippen — simulierte Agent-Aktivität (dunkel: English, hell: 简体中文)" width="880" height="597" loading="lazy" decoding="async" />
</picture>
<br />
<sub>2 · Befehl sprechen oder tippen · simulierte Agent-Aktivität (dunkel: English · hell: 简体中文)</sub>
</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/desktop-onboarding-step3-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/guide-step3-narrow-de.png" />
  <img src="../assets/onboarding/guide-step3-narrow-de.png" alt="Schritt 3: Jederzeit stoppen — sofortiger Abbruch und Einstellungen im schmalen Fenster (dunkel: English, hell: Deutsch)" width="880" height="620" loading="lazy" decoding="async" />
</picture>
<br />
<sub>3 · Jederzeit stoppen · Abbruch per Esc und Einstellungen-Kurzbefehl (dunkel: English · hell: Deutsch, schmales Fenster)</sub>
</div>

</details>

<a id="downloads"></a>

## Downloads · v0.3.1

- **Mac · Apple Silicon** [`skyphone_0.3.1_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_aarch64.dmg) · [`skyphone_0.3.1_aarch64.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_aarch64.app.tar.gz)
- **Mac · Intel** [`skyphone_0.3.1_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64.dmg) · [`skyphone_0.3.1_x64.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64.app.tar.gz)
- **Windows · x64** [`skyphone_0.3.1_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64-setup.exe) · [`skyphone_0.3.1_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64_en-US.msi)
- **CLI · Mac** [`skyphone-v0.3.1-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-aarch64-apple-darwin.tar.gz) · [`skyphone-v0.3.1-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-x86_64-apple-darwin.tar.gz)
- **CLI · Windows** [`skyphone-v0.3.1-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-x86_64-pc-windows-msvc.zip)
- **CLI · Linux** [`skyphone-v0.3.1-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-x86_64-unknown-linux-gnu.tar.gz)

[GitHub Releases](https://github.com/qybaihe/skyphone/releases/tag/v0.3.1) · [SHA256SUMS.txt](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/SHA256SUMS.txt) · [Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)

<details>
<summary>🖥️ Desktop-App (macOS & Windows) · Node.js 22+</summary>

Im Stammverzeichnis des Repositorys starten · Rust 1.85+ · Node.js 22+

```bash
cd app && npm ci && npm run build
# app/
npm run build:app
```

</details>

<a id="quick-start"></a>

## CLI für Computer

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![License](https://img.shields.io/badge/Lizenz-MIT-38bdf8?style=for-the-badge)](../../LICENSE) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![qybaihe/skyphone Trendshift #18 (2026-12-22)](https://img.shields.io/badge/Trendshift-%2318%20Today%20%C2%B7%202026--12--22-0284c7?style=for-the-badge&logo=github&logoColor=white)](https://trendshift.io/repositories/426851)

**Voraussetzungen:** `adb`, `libopus` + `pkg-config` (beim Kompilieren aus dem Quellcode; Rust **1.85+**), ein Android-Gerät oder -Emulator mit aktiviertem USB-Debugging sowie ein **aktives kostenpflichtiges ChatGPT-Abo (Plus, Pro oder ProMax)**.

Mit einem KI-Agenten? Beginne oben mit dem [Ein-Satz-Setup](#one-sentence-setup) oder folge den manuellen Schritten unten.

### 1. Installation

[↓ Downloads](#downloads)

**Aus dem Quellcode bauen** (Rust **1.85+**):

```bash
# macOS-Systemabhängigkeiten
brew install opus pkg-config android-platform-tools

# Ubuntu / Debian-Systemabhängigkeiten
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# Einzeldatei-CLI bauen & installieren (--features ios für iOS-Simulator-Unterstützung hinzufügen)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. Anmelden

```bash
# Empfohlen: öffnet Browser + localhost-Callback-Seite
skyphone login

# Oder Codex-CLI-Anmeldung wiederverwenden (~/.codex/auth.json oder Pfad angeben)
skyphone login --import-codex

# SSH / headless: URL im Browser öffnen und umgeleitete Callback-URL zurückkopieren
skyphone login --manual

# Tarif, Ablaufdatum und Anmeldedatenpfad prüfen (gibt niemals Tokens aus)
skyphone login --status

# Konto wechseln / erneut authentifizieren
skyphone login --force

# ~/.skyphone/auth.json entfernen (löscht niemals externe --auth-file-Pfade)
skyphone logout
```

Die Anmeldedaten werden in `~/.skyphone/auth.json` gespeichert (`0600`, automatische Aktualisierung). Überschreibbar mit `--auth-file <path>` oder `SKYPHONE_AUTH_FILE`.

### 3. Sprechen, skripten oder mit einem Befehl starten

```bash
# Klassisch mit zwei Befehlen: mit dem Smartphone sprechen (standardmäßig Sprache; jederzeit Text im Terminal eingeben)
skyphone run

# Oder Ein-Befehl-Setup & Start: Auto-Login, adb-Start, Emulator-Autoconnect, Prefetch, Aufräumen
skyphone up --voice

# direkt ins Mikrofon des Android 11+-Telefons statt ins Computer-Mikrofon sprechen
skyphone up --voice --mic phone

# Sprachstufe mit niedrigster Latenz (bis zu 10x Kontingent)
skyphone up --voice --speed ultrafast

# Einzelne zeitbegrenzte Anweisung ausführen und nach Abschluss beenden
skyphone run --once --max-duration 60 --text "Öffne die Einstellungen und prüfe den Akkuverbrauch"

# scrcpy-Video + Telefon-Audio lokal ohne Anmeldung testen
skyphone run --dry-run --phone-audio
```

### 4. Kabelloses ADB & Emulator-Presets

```bash
# Android 11+ kabelloses Debugging (Pairing-Code-Eingabe ohne Echo)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# Ein-Klick-Emulator-Presets
# MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect mumu
# LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect ldplayer
# Nox: 127.0.0.1:62001 / 62025
skyphone connect nox
# BlueStacks: 127.0.0.1:5555
skyphone connect bluestacks

# Geräte, Foldable-Displays und ausgehandelte Streamgrößen anzeigen
skyphone devices --displays --json
```

---

<a id="use-with-ai-agents"></a>

## 🤖 Nutzung mit KI-Agenten

Registrieren Sie einmalig den mitgelieferten [`skyphone`-Skill](../../skills/skyphone/SKILL.md) und den stdio-MCP-Server, damit Ihr Coding-Agent Ihr Smartphone eigenständig diagnostizieren und steuern kann:

```bash
# 1. SKILL.md in bestehende Agenten-Wurzelverzeichnisse installieren (~/.codex, ~/.claude, ~/.agents)
skyphone skill install
# Optionen: --agent codex|claude|agents|all · --dir <Pfad> · --print · --force

# 2. skyphone-MCP-Server registrieren (sichert bestehende Konfiguration als .bak)
# schreibt ~/.codex/config.toml
skyphone mcp install --agent codex

# führt ./.mcp.json zusammen
skyphone mcp install --agent claude

# führt ./.mcp.json zusammen
skyphone mcp install --agent cursor

# 3. Agentenfreundlichen Health-Check ausführen (JSON checks[] mit ausführbaren fix-Befehlen)
skyphone doctor --json
```

Formulieren Sie dann ganz natürlich Ihren Auftrag — z. B. *„Verbinde dich mit meinem Smartphone, öffne die Einstellungen und prüfe den Akkuverbrauch“*. Der Agent wird:

1. **Setup selbst reparieren:** `skyphone doctor --json` ausführen und für jede fehlgeschlagene Prüfung den `fix`-Befehl ausführen (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch` oder `skyphone doctor --fix`).
2. **Handeln & verifizieren:** zeitbegrenzte Aufgaben (`skyphone run --text "..." --once --max-duration 60`) ausführen oder direkte MCP-Tools aufrufen (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`).
3. **Auf Wunsch dauerhaft laufen:** `skyphone up --voice --daemon` starten, `skyphone status --json` prüfen und mit `skyphone stop --all` aufräumen.

### Mitgelieferte MCP-Tools (`skyphone mcp`, Protokoll `2024-11-05`)

| Tool | Funktion | Skydive-Anmeldung nötig? |
| :--- | :--- | :---: |
| `list_devices` | Online-Geräte, Modell, OS-Version, Auflösung und Displays auflisten | Nein |
| `screenshot` | Aktuellen Bildschirm als PNG-Bild aufnehmen | Nein |
| `tap` / `swipe` | Koordinaten-Tap oder zeitgesteuerter Swipe, abgebildet über `GeometrySnapshot` | Nein |
| `tap_text` | UIAutomator-Element per Text / content-desc finden und in der Mitte antippen | Nein |
| `launch_app` | App per Paketname oder Alias starten (`wechat`, `camera`, `settings`, ...) | Nein |
| `nav` | Systemnavigation (`back`, `home`, `recents`, `notifications`) | Nein |
| `start_session` | Echtzeit-Skydive-Sitzung starten (`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | Ja |
| `send_instruction` | Folgeanweisung als Text in eine laufende Sitzung senden | Ja |
| `stop_session` | Sitzung eines Geräts oder alle aktiven Sitzungen stoppen | — |

---

<a id="how-skyphone-works"></a>

## ⚙️ Wie skyphone funktioniert · CLI

**⚡ WebRTC ohne Transcodierung**

`scrcpy-server` v5.1 (automatischer Download mit SHA-256-Prüfung) codiert H.264 einmalig im Hardware-MediaCodec des Smartphones. `skyphone` paketiert Annex-B direkt in RTP (`STAP-A` / `FU-A` / `AP`) bei gemessenen **~2 % CPU** und **17–24 fps**, inklusive SDP-geprüftem H.265-Fallback.

**🎯 Atomare Geometrie für jeden Bildschirm**

Keine hartcodierten Auflösungen. Streams skalieren von `wm size` auf 16px-ausgerichtete Frames (`--max-long-edge 1056`) über einen atomaren 3-Schichten-Snapshot (**Modell → Video → Pixel**). Nahtloser Wechsel zwischen Hochformat, Querformat und faltbaren Displays oder parallele Steuerung mehrerer Smartphones über isolierte `scid`s und Ports.

**🤖 Von Grund auf für Agenten gebaut**

`skyphone skill install` und `skyphone mcp install` binden Codex, Claude Code und Cursor in einem Schritt ein. Agenten diagnostizieren sich selbst über `skyphone doctor --json` (ausführbare `fix`-Befehle), führen begrenzte Aufgaben mit `run --once` aus oder bleiben mit `up --daemon` im Hintergrund aktiv.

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

| Säule | Mechanismus | Warum es zählt |
| :--- | :--- | :--- |
| **Medien ohne Transcodierung** | Der MediaCodec des Smartphones codiert einmal; `skyphone` paketiert Annex-B-NALUs in RTP mit entprellten PLI/FIR-Keyframe-Resets und IDR-Keepalive. | Keine FFmpeg/GStreamer-Decode-Reencode-Schleife auf dem Host; ~2 % CPU und unter einer Sekunde Latenz vom Display bis zum Modell. |
| **Atomare 3-Schichten-Geometrie** | `ArcSwap<GeometrySnapshot>` bindet Modell-Drahtmaße, codierte Videomaße und Rotationsepoche atomar an physische Pixel. | Modell-Taps bleiben bei Drehung, Foldable-Wechsel und Auflösungsskalierung pixelgenau. |
| **Ausfallsichere Sitzungen** | `--reconnect-policy never\|scrcpy-only\|always` (Standard `always` interaktiv, `never` mit `--once`), `--max-retries 6` mit exponentiellem Backoff. | `scrcpy-only` startet einen abgebrochenen Smartphone-Stream neu, während die WebRTC-Sitzung bestehen bleibt. |
| **Mehrgeräte-Isolation** | Zufällige `scid` pro Gerät (`localabstract:scrcpy_<scid>`), dynamischer `adb forward`-Port, `GeometryTracker` und `SessionRegistry`-Eintrag. | `--device A --device B` führt parallele Sitzungen ohne Socket- oder Koordinatenkollisionen aus. |
| **Natürliche Eingaben & Text** | Randgesten für Zurück/Home/Recents, Zwei-Finger-Pinch-Zoom, Trägheits-Fling, Long-Press sowie UTF-8-Zwischenablage-Einfügen mit automatischer Wiederherstellung. | Beherrscht moderne Gestennavigation und Nicht-ASCII-Nachrichten sofort nach der Installation. |

---

<a id="speed-tiers-and-latency"></a>

## ⚡ Geschwindigkeitsstufen und Latenz

Wählen Sie `--speed` bei `run` / `up` / `serve` (oder `speed` in MCP `start_session`), um Latenz und Kontingent abzuwägen:

| Flag | `session.model` | Verhalten | Kontingentauswirkung |
| :--- | :--- | :--- | :--- |
| `--speed default` *(Standard)* | `sd-fast` | Ausgewogene Reaktionsfähigkeit für QA, Automatisierung und lange Sitzungen | 1× Basiswert |
| `--speed ultrafast` | `sd-ultrafast` | Geringste Antwortlatenz für interaktive Sprachsteuerung | **Bis zu 10×** Kontingentverbrauch (laut OpenAI) |
| `--model <slug>` | `<slug>` | Explizites Modell-Override (hat Vorrang vor `--speed`; muss `^[a-z0-9][a-z0-9_-]{0,63}$` entsprechen) | Modellabhängig |

Kombinierbar mit `--reasoning low|medium|high|xhigh` (Standard `low`), um die Reasoning-Tiefe pro Schritt anzupassen.

### Gemessene Leistung & Verifizierung

| Metrik | Gemessen / Standard | Umfang & Hinweise |
| :--- | :--- | :--- |
| **Start bis Sitzung bereit** | **~1.4–2.3 s** | Lokales Android-Gerät + WebRTC-Handshake auf getesteter Hardware/Netzwerk |
| **Medianes Aktionsintervall pro Schritt** | **~0.93 s** | End-to-End-Schleife vom Modellbefehl bis zur scrcpy-Injektion |
| **Android-Video CPU / Bildrate** | **~2% CPU · 17–24 fps** | Hardware-H.264-Passthrough; keine Videodekodierung auf dem Host |
| **Android-Steuerungsinjektion** | **~2 ms** | Schreiben auf den lokalen scrcpy-Kontrollsocket |
| **USB- / Funk-Stream-Stufen** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | Adaptive Bitrate über RTCP-Verlust & RTT (`--no-adaptive-bitrate` zum Deaktivieren) |
| **iOS-Simulator-Pipeline** | **~19.7 fps · ~49 ms capture+encode** | iPhone 17 Simulator (`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264; W3C-Tap-HTTP-RTT ~0,58 s |
| **Automatisierte Verifizierung** | **Unit-, Integrations- & Mock-Gerätetests · Ubuntu + macOS CI** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([Workflow](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## 📊 Funktionsmatrix

| Funktion | Android (USB / Kabellos) | Emulatoren (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| H.264-Video-Uplink (`packetization-mode=1`) | **Ohne Transcodierung** (`scrcpy` v5.1) | **Ohne Transcodierung** | WDA MJPEG → OpenH264 (**im Simulator verifiziert**) |
| H.265 / HEVC (`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` oder SDP-ausgehandelte H.265-Endpunkte; SDP-gesteuerter Auto-Fallback (`--no-codec-fallback` zum Deaktivieren) | Ja | Nein |
| Anpassung an Auflösung / Rotation / Foldables | Ja (`--displays`, `--display`, Auto-Follow) | Ja | @2x/@3x UIKit-Punktmapping, Hoch- & Querformat |
| Touch, Drag, Scroll, Gesten, Pinch, Fling | Ja (32B-Multi-Pointer-scrcpy-Steuerung) | Ja | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| Spracheingabe (`cpal` + Opus 48 kHz) | Ja (Standard im interaktiven `run`) | Ja | Ja (`run --ios`) |
| Telefonmikrofon-Eingabe (`--mic phone`, Android 11+) | Ja (scrcpy `audio_source=mic` Opus) | Ja | Nein |
| Telefon-Audio-Uplink (`--phone-audio`, Android 11+) | Ja (scrcpy-Opus-Socket, mit Mikrofon gemischt) | Ja | Nein |
| UIAutomator-Hybrid-Grounding (`--uiautomator`, `tap_text`) | Ja | Ja | Nein |
| Schneller App-Start (`skyphone open`, `launch_app`) | Ja (20+ CN/EN-Aliase + herstellerspezifische Kameraerkennung) | Ja | Ja (`skyphone open settings --device <udid>`) |
| UTF-8-Einfügen + Zwischenablage-Wiederherstellung | Ja (`--no-clipboard-restore` zum Deaktivieren) | Ja | WDA-Pasteboard / Textaktionen |
| Erkennung & Kopplung | `adb`, kabelloses `pair` / `connect`, Backoff-Reconnect | Ein-Klick-Presets | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| MCP-Server, Agent Skill, HTTP-API, Mehrgeräte | Ja | Ja | Über `DeviceAdapter` |

---

<a id="ios-simulator-and-device-support"></a>

## 📱 iOS-Simulator- und Geräteunterstützung

Bauen Sie mit `--features ios` (oder laden Sie das macOS-CLI herunter, das dies bereits enthält; nutzen Sie beim Kompilieren `--release` für flüssiges MJPEG-Decoding und OpenH264-Encoding) und führen Sie WebDriverAgent auf einem gestarteten Simulator aus (`CODE_SIGNING_ALLOWED=NO`, keine Apple-ID erforderlich):

```bash
# Unter macOS SDKROOT setzen, damit OpenH264-C++-Quellen Systemheader finden
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# Gestartete iOS-Simulatoren / -Geräte ohne adb erkennen
./target/release/skyphone devices --platform ios

# WDA-MJPEG → OpenH264-Videopipeline offline messen
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# Echtzeit-Skydive-Steuerung über WDA (SKYPHONE_WDA_URL oder http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "Öffne die Einstellungen und scrolle nach unten" --once

# Schneller App-Start unter iOS
./target/release/skyphone open settings --device <simulator-udid>
```

- **Im iOS-Simulator verifiziert:** End-to-End getestet auf einem **iPhone 17 Simulator (iOS 27.2)** — WDA-MJPEG-Aufnahme → OpenH264 Baseline Annex-B → WebRTC, 3-Schichten-Koordinatenmapping (`IosCoordMapper`: Modell-Frame → codierte Pixel → UIKit-Punkte) sowie Tippen und Scrollen per WDA W3C Actions in `com.apple.Preferences`. CI führt deterministische Mock-WDA- + Mock-Skydive-WebRTC-Tests aus (`tests/ios_simulator.rs`).
- **Physisches iPhone (noch nicht auf Hardware verifiziert):** Erfordert ein vertrauenswürdiges/gekoppeltes Gerät mit aktiviertem Entwicklermodus, einen signierten WebDriverAgent-Build und ab iOS 17 einen CoreDevice-Tunnel (`pymobiledevice3 remote start-tunnel` oder `go-ios tunnel start`), der die Ports `8100`/`9100` weiterleitet. Software-OpenH264-Encoding und WDA-HTTP-Aktionen haben eine höhere Latenz als der transcodierungsfreie scrcpy-Kanal unter Android.

---

<a id="command-reference"></a>

## 📖 Befehlsreferenz

Globale Flags (vor oder nach einem Unterbefehl): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`), `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`; greift zurück auf `PATH`, `SKYPHONE_ADB`, dann MuMus mitgeliefertes `adb`).

### Authentifizierung

- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - Standardmäßig Browser-OAuth-2.0-PKCE gegen ChatGPT (klickbare URL, lokale Callback-Seite auf `localhost:1455/auth/callback` und Abo-Hinweis bei Free- oder nicht abonnierten Konten). `--manual` fügt die Callback-URL auf SSH-/Headless-Hosts ein; `--force` meldet sich trotz gültiger Anmeldedaten erneut an; `--status` gibt Tarif/Ablauf/Pfad aus und endet mit Fehlercode, wenn abgemeldet.
- **`skyphone logout`**
  - Entfernt gespeicherte Anmeldedaten in `~/.skyphone/`; verweigert das Löschen externer `--auth-file`-Pfade.

### Agenten-Onboarding & Hintergrundsitzungen

- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - Prüft Binärdatei, Auth, Netzwerk, `adb`, Geräte, `scrcpy_server`, Gerätezustand und Mikrofon; liefert `ok` / `warn` / `fail` plus ausführbare `fix`-Befehle. `--prefetch` lädt `scrcpy-server` herunter; `--fix` räumt verwaiste scrcpy-`app_process`-Prozesse und veraltete `adb forward`-Einträge auf.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - Ein-Befehl-Start: Login-Prüfung (importiert Codex-Anmeldedaten automatisch mit `--import-codex` oder nicht-interaktivem stdin), `adb start-server`, Emulator-Autoconnect, scrcpy-Prefetch, Reste-Bereinigung, dann `run`. `--daemon` läuft abgetrennt in `~/.skyphone/run/<serial>.pid` und `<serial>.log`.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - Hintergrund-`up --daemon`-Sitzungen anzeigen und kontrolliert beenden (`SIGTERM`).
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - Installiert das mitgelieferte [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) in bestehende Agenten-Skill-Verzeichnisse (standardmäßig `all`; überschreibt nie ohne `--force`).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - Schreibt oder mergt die MCP-Client-Konfiguration (sichert vorhandene Dateien als `.bak`, überspringt bereits Konfiguriertes).

### Geräte, Apps & Navigation

- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Android 11+ Koppelung über kabelloses Debugging (Umgebungsvariable `SKYPHONE_PAIR_CODE` unterstützt).
- **`skyphone connect <ip:port|preset>`** — Kabelloser ADB-Connect; Presets: `mumu`, `ldplayer`, `nox`, `bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — Android- und/oder iOS-Geräte, DPI/Punkte, Streamgröße und Displays auflisten (`--platform ios` erfordert `--features ios`).
- **`skyphone open <app|package> [--device <serial|udid>]`** — Start per Paketname oder Alias (`wechat`, `alipay`, `camera` mit Herstellererkennung, `settings` und 20+ CN/EN-App-Aliase).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — Systemgesten oder Keyevents injizieren.

### Echtzeitsitzungen & Server

- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - Startet eine oder mehrere parallele Echtzeit-Sprach-/Textsitzungen (Standard: USB `4 Mbps @ 24 fps`, kabellos `2 Mbps @ 15 fps`). `--ios` zielt über WebDriverAgent auf einen iOS-Simulator/-Gerät (`SKYPHONE_WDA_URL`, Standard `http://127.0.0.1:8100`).`--mic computer|phone` wählt das Sprachmikrofon (Standard `computer`; `phone` nutzt das Mikrofon des Android 11+-Geräts über scrcpy `audio_source=mic` mit Fallback auf `mic-voice-communication` / `mic-voice-recognition`, schließt `--phone-audio` aus und wird unter `--ios` nicht unterstützt).
  - **Codec & Fallback:** Skydive (`/realtime/sd`) handelt derzeit nur **H.264** aus; `--video-codec h265` ist für `--dry-run` oder Endpunkte gedacht, deren SDP-Antwort H.265 aushandelt. Bleibt H.264 hängen, wechselt der Auto-Fallback nur dann zu H.265, wenn das Remote-SDP H.265 ausgehandelt hat (sonst wird die H.264-Aufnahme neu gestartet); `--no-codec-fallback` deaktiviert diesen automatischen Fallback/Neustart.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Führt den stdio-JSON-RPC-2.0-MCP-Server für Claude Code, Codex, Cursor und andere MCP-Clients aus.`start_session` akzeptiert `"mic": "computer|phone"` (ungültige Werte liefern einen Fehler).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - Lokale HTTP-API: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop` (`{"serial": "..."}` oder `{}` für alle).

---

<a id="prerequisites-and-limits"></a>

## ⚠️ Voraussetzungen und Grenzen

- **scrcpy-server v5.1:** Wird bei erster Nutzung automatisch mit SHA-256-Prüfung nach `~/.skyphone/bin/scrcpy-server-v5.1` geladen (`SKYPHONE_SCRCPY_SERVER` zum Überschreiben oder `skyphone doctor --prefetch`).
- **ChatGPT-Abo:** **ChatGPT Plus, Pro und ProMax** werden für `/realtime/sd`-Sitzungen unterstützt; erforderlich ist ein aktives kostenpflichtiges ChatGPT-Abo (kostenlose Free-Konten unterstützen keine Live-Skydive-Steuerung).
- **Skydive-Videocodec:** `/realtime/sd`-SDP-Antworten handeln derzeit nur **H.264** aus — behalten Sie `--video-codec h264` für Skydive-Sitzungen bei. H.265 wird für `--dry-run` und Endpunkte mit H.265-SDP-Aushandlung unterstützt.
- **Android-OEM-Sicherheitseinstellungen (Video läuft, Taps ohne Wirkung):**
  - **Xiaomi / Redmi / POCO:** *USB-Debugging (Sicherheitseinstellungen)* in den Entwickleroptionen aktivieren.
  - **OPPO / OnePlus / realme:** USB-Simuliertes Tippen und *Berechtigungsüberwachung deaktivieren* in den Entwickleroptionen einschalten.
  - **vivo / iQOO:** *Simulierte USB-Klicks* in den Entwickleroptionen aktivieren.
  - `skyphone` erkennt `INJECT_EVENTS`- / `SecurityException`-Fehler und protokolliert herstellerspezifische Hinweise, ohne die Sitzung zu beenden.
- **`FLAG_SECURE`-Bildschirme:** Banking-, Zahlungs- und Passwortseiten liefern systembedingt schwarze Frames. `skyphone` protokolliert einen nicht blockierenden Hinweis (`--secure-hint false` zum Stummschalten); geben Sie Zugangsdaten manuell auf dem Smartphone ein — sobald die geschützte Seite geschlossen wird, läuft die Sitzung automatisch weiter.
- **macOS-Mikrofon:** Erteilen Sie Ihrem Terminal / Ihrer IDE unter *Systemeinstellungen → Datenschutz & Sicherheit → Mikrofon* die Berechtigung oder nutzen Sie `--text`.
- **Keine integrierte Aktionsbremse:** Es gibt keine Bestätigungsdialoge, App-Allow-/Blocklisten oder Ratenlimits. Stoppen lässt sich jederzeit per `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop` und MCP `stop_session`.

---

<a id="faq"></a>

## ❓ FAQ

<details>
<summary><strong>Kann ich skyphone mit ChatGPT Plus oder einem API-Schlüssel nutzen?</strong></summary>

Ja — **ChatGPT Plus, Pro und ProMax** funktionieren mit einem aktiven kostenpflichtigen ChatGPT-Abo. Die Echtzeitsteuerung ruft ChatGPTs `/realtime/sd`-Endpunkt mit Ihrer ChatGPT-Anmeldung auf (Browser-OAuth oder importierte Codex-CLI-Anmeldedaten), nicht mit einem Plattform-API-Schlüssel. Free-Konten benötigen ein kostenpflichtiges Abo für Skydive-Sitzungen. Direkte MCP-Gerätetools (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`) nutzen Skydive nicht und funktionieren ohne Abo.

</details>

<details>
<summary><strong>Wie melde ich mich auf einem Remote-Server oder innerhalb von Codex CLI an?</strong></summary>

In Codex (oder auf einem Rechner mit `~/.codex/auth.json`) führen Sie `skyphone login --import-codex` aus — oder `skyphone up`, das Codex-Anmeldedaten bei nicht-interaktivem stdin automatisch importiert. Auf SSH-/Headless-Hosts führen Sie `skyphone login --manual` aus, öffnen die ausgegebene URL in einem beliebigen Browser und fügen die umgeleitete Adresse `http://localhost:1455/auth/callback?code=...&state=...` wieder im Terminal ein (dass die Browserseite nicht lädt, ist normal).

</details>

<details>
<summary><strong>Warum wird der Bildschirm auf Zahlungs- oder Passwortseiten schwarz?</strong></summary>

Diese Apps kennzeichnen ihre Fenster mit Androids `FLAG_SECURE`, was Bildschirmaufnahmen auf Betriebssystemebene verbietet — `scrcpy` empfängt schwarze Frames. Schließen Sie den sicheren Schritt manuell auf dem Smartphone ab; `skyphone` hält die WebRTC-Sitzung offen und setzt sie fort, sobald wieder normale Frames ankommen.

</details>

<details>
<summary><strong>Fragt skyphone nach, bevor Nachrichten gesendet oder Käufe getätigt werden?</strong></summary>

Nein. `skyphone` ist bewusst nicht-blockierend: Jeder Bildschirm, den ADB spiegeln kann, kann vom Modell bedient werden. Verwenden Sie klar abgegrenzte Prompts, testen Sie zuerst auf Zweitgeräten oder Emulatoren und stoppen Sie Sitzungen sofort mit `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop` oder MCP `stop_session`.

</details>

---

<a id="contributing"></a>

## 🤝 Mitwirken

Beiträge sind willkommen — besonders Kompatibilitätsberichte von echten Geräten, Edge-Cases bei Gesten/Auflösungen und Verbesserungen der MCP-Tools. Führen Sie vor einem Pull Request dieselben Prüfungen wie in [CI](../../.github/workflows/ci.yml) aus:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Marken-Assets liegen in [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (Mattglas-App-Icon) und [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (monochromes Menüleisten- / Favicon-Template).

## 🧩 Weitere Projekte von [@qybaihe](https://github.com/qybaihe)

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — Open-Source-Counter-REA-Blue-Defense-MCP &amp; CLI, das Ihre Software-Releases gegen KI-Reverse-Engineering-Agenten schützt.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — Nativer Desktop- und Mobile-Workspace, der KI-Bots mit Multi-Agenten-Kollaborationsräumen und freigabegesteuertem lokalem MCP vereint.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — Coding-Agent-Harness mit einem kompakten Urteilskern.

<a id="license"></a>

## ⚖️ Lizenz

ChatGPT und Skydive sind Marken von OpenAI.

Für den eigenen Code von Skyphone gilt die [MIT-Lizenz](../../LICENSE). [Komponenten und Materialien Dritter](../../LICENSES/README.md) unterliegen weiterhin ihren jeweiligen ursprünglichen Lizenzen.

Copyright skyphone contributors

## ⭐ Star-Verlauf

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

Unterstützende Community: [LINUX DO](https://linux.do) · [Diskussionen](https://github.com/qybaihe/skyphone/discussions)

</div>
