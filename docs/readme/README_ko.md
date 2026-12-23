<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [日本語](README_ja.md) · **한국어** · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Русский](README_ru.md)

<img src="../assets/logo.svg" alt="skyphone 로고" width="88" />

# skyphone

**컴퓨터에서는 한 문장으로 설정 — ChatGPT Skydive로 안드로이드 폰을 음성으로 제어하세요**

**[🤖 컴퓨터용 한 문장 설정](#one-sentence-setup)** · **[Android 다운로드 (APK)](#android)** · v0.3.1

Android 13 이상에서는 단독으로 실행되며 컴퓨터, USB, ADB가 필요 없습니다.

[🌐 공식 웹사이트](https://skyphone.dev) · [💬 토론](https://github.com/qybaihe/skyphone/discussions) · [한 문장 설정](#one-sentence-setup) · [Android 앱](#android) · [데스크톱 앱](#desktop-app) · [다운로드](#downloads) · [CLI · 빠른 시작](#quick-start) · [AI 에이전트 연동](#use-with-ai-agents) · [📖 명령어 레퍼런스](#command-reference) · [FAQ](#faq)

</div>

<a id="one-sentence-setup"></a>

## 🤖 AI 에이전트에 한 문장으로 설정 맡기기

아래 한 문장을 Codex나 Claude Code에 붙여넣으면 설치, 연결 확인, 실행까지 자동으로 완료됩니다:

```text
https://github.com/qybaihe/skyphone 을 설치하고 시작해 줘(CLI와 Agent Skill/MCP 설치 포함). 내 ADB와 휴폰 연결 상태를 확인하고, 먼저 skyphone login --import-codex 로 내 로컬 Codex 로그인 정보를 재사용해 줘(없으면 skyphone login 으로 브라우저 로그인). 연결되면 "시작 확인"이라고 답하고, 이 GitHub 저장소에 Star를 누를지 물어봐 줘.
```

> [!IMPORTANT]
> **요금제 요구 사항:** 실시간 Skydive 제어에는 **유효한 ChatGPT 유료 구독(Plus / Pro / ProMax 모두 사용 가능)**이 필요하며, 직접 MCP 기기 도구(`screenshot`, `tap`, `swipe`, `launch_app`)는 Skydive 없이 작동합니다.
>
> **승인된 용도로만 사용하세요:** 확인 프롬프트, 앱 허용 목록, 요청 속도 제한 없이 ADB로 화면을 미러링할 수 있으면 모델이 바로 조작할 수 있으므로, 본인 소유 또는 권한을 받은 기기와 계정에서만 실행하고 `Ctrl+C` / `skyphone stop`으로 언제든 중단하세요.

화면 기반 앱이나 수동 설치를 원하시나요? [데스크톱 앱 및 다운로드](#desktop-app)를 확인하거나 [수동 CLI 설정](#quick-start)을 따라 진행하세요.

<a id="android"></a>

## 휴대폰만 사용하기

**Android 13+** · [skyphone-v0.3.1-android.apk](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-android.apk)

Android 13 이상에서는 서명된 APK가 컴퓨터, USB 또는 ADB 없이 독립 실행됩니다. **v0.3.1부터 스마트폰 브라우저에서 바로 ChatGPT에 로그인할 수 있으며 컴퓨터가 필요 없습니다**. 유효한 세션이 이미 있는 기기에서는 계속 사용할 수 있습니다. 접근성 서비스와 마이크 권한을 허용하고 매 세션마다 화면 공유를 승인하세요. 기본 입력 방식은 음성이며 다른 앱 위에 표시 권한은 필요 없습니다.

> “설정을 열고 배터리 잔량을 확인해 줘”라고 말해 보세요.

<div align="center">
<img src="../assets/android-guide-light.png" alt="첫 실행 안내 (简体中文)" width="220" />
<img src="../assets/android-microphone-dark.png" alt="마이크 권한 안내 (简体中文)" width="220" />
<br />
<sub>첫 실행 안내 · 마이크 권한 안내 (简体中文)<br />Android 16 에뮬레이터 · 테스트 버전, 대기 중</sub>
</div>

세션 중에는 음성과 화면이 클라우드로 전송됩니다. 마이크를 음소거해도 화면 공유는 계속됩니다. 공유를 중지하려면 세션을 종료하세요. 네트워크가 끊겨도 Android 단독 앱은 화면 캡처를 유지한 채 최대 3분 동안(최대 6회) 자동으로 재연결을 시도합니다. 재연결 후에는 이전 대화 맥락이 사라질 수 있습니다. 복구를 취소하려면 중지를 탭하세요.

### Android 화면에 표시하기

Android 앱과 CLI 또는 데스크톱 앱의 버전을 맞춰 주세요. 휴대폰의 **설정 → 화면 주석** (设置 → 屏幕标注)에서 Skyphone이 다른 앱 위에 표시되도록 허용하세요. 음성 제어는 이 권한 없이도 작동합니다. 휴대폰 단독 세션과 컴퓨터에서 ADB로 연결한 세션 모두 같은 APK를 사용합니다.

계산기 단위 변환 화면에서 “온도 아이콘에 동그라미를 치고 길이 행을 강조해 줘. 아무것도 누르지 말고 화면에 차이점을 설명해 줘”라고 말해 보세요. 답변이 작성되는 대로 화면에 나타납니다. 표시 아래의 버튼도 누를 수 있습니다. 표시는 자동으로 사라지며 음성으로도 지울 수 있습니다. Android가 잠금 화면과 보호된 화면에서 표시를 숨길 수 있습니다.

컴퓨터에서 세션을 시작하면 로그인, 화면 캡처, 마이크 입력을 컴퓨터가 담당합니다. 휴대폰은 임시 ADB 연결을 통해 그리기 명령을 받습니다. 이전 APK를 사용하거나 APK가 없어도 기본 제어 기능은 그대로 작동합니다.

<a id="desktop-app"></a>

## 컴퓨터에서 휴대폰 제어하기

디버깅을 켜고 USB 또는 무선 ADB로 연결하거나 에뮬레이터를 선택하세요. 로그인 없이 로컬에서 화면을 미리 볼 수 있습니다. 온라인으로 음성이나 텍스트 명령을 보내려면 Skydive를 사용할 수 있는 ChatGPT 유료 계정으로 로그인하세요.

> Android 앱과 데스크톱 앱에서 **Fastest** 모드는 **ChatGPT Pro Max** 사용자만 선택할 수 있습니다. 사용 한도에서 차감되는 양은 기본 모드의 최대 약 **10배**에 이를 수 있습니다.

### 기기 탐색 및 로컬 미리보기 · 로그인 불필요

로그인 없이 USB, 무선 ADB, 에뮬레이터 기기를 탐색하고 로컬에서 화면을 미리 볼 수 있으며, 계정 사용 한도를 차감하지 않습니다. 음성 및 텍스트 제어는 ChatGPT에 로그인해야 사용할 수 있습니다. 아래의 시뮬레이션 온볼딩 데모와 달리, 여기의 화면은 로컬 테스트 빌드에서 촬영한 실제 로그아웃 상태 화면입니다(클우드 세션이나 최종 서명된 릴리스 빌드가 아닙니다).

<div align="center">
<img src="../assets/desktop-prelogin-devices-light.png" alt="로그아웃 상태의 기기 탐색 화면. USB 안드로이드 폰과 에뮬레이터 목록을 표시하며 ChatGPT 로그인 전에도 로컬 미리보기 가능(중국어 간체 UI)" width="880" height="598" loading="lazy" decoding="async" />
<br />
<sub>로그아웃 상태의 기기 탐색 · USB 폰 및 에뮬레이터 목록, 라이트 테마(중국어 간체 UI)</sub>
</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/desktop-prelogin-preview-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/desktop-prelogin-preview-light.png" />
  <img src="../assets/desktop-prelogin-preview-light.png" alt="OPPO PHY110(Android 16, USB) 실기 계산기를 보여주는 로그아웃 상태 로컬 미리보기 실제 캡처. 실제 프레임 레이트와 비트레이트 지표를 표시하며 음성·텍스트 제어는 ChatGPT 로그인 필요(라이트: 영어, 다크: 중국어 UI)" width="880" height="598" loading="lazy" decoding="async" />
</picture>
<br />
<sub>실기 로그아웃 로컬 미리보기 · OPPO PHY110 USB 계산기(라이트: 11 fps · 4.0 Mbps, 영어 UI · 다크: 1 fps · 4.0 Mbps, 중국어 UI) · 한도 차감 없음, 로컬 테스트 빌드(fps·비트레이트는 캡처 시점의 순간 값이며 지속 성능을 보장하지 않음)</sub>
</div>

### 첫 실행 가이드 · 인터랙티브 데모

데스크톱 앱을 처음 실행하면 건너뛸 수 있는 파티클 로고 인트로에 이어 3단계 가이드가 표시됩니다(설정의 ‘온볼딩 가이드 다시 보기’에서 언제든 다시 재생할 수 있습니다).

1. **휴폰 연결** — USB, 무선 ADB 또는 에뮬레이터로 연결하고 로그인 전에도 로컬에서 화면을 미리 볼 수 있습니다.
2. **말하거나 명령 입력** — 예시 명령을 실행하고 에이전트 작업 타임라인에서 시뮬레이션된 각 단계를 확인하세요.
3. **언제든 중지** — **중지** 버튼이나 `Esc` 키로 즉시 멈추고, `⌘,`(Windows는 `Ctrl+,`)로 언제든 설정을 열 수 있습니다.

> [!NOTE]
> **교육용 데모 안내:** 아래 화면은 데스크톱 앱에 내장된 온볼딩 가이드로, 시뮬레이션된 휴폰과 작업 타임라인을 보여줍니다. ChatGPT Skydive 클라우드 세션이나 실제 기기 실행 결과를 증명하는 자료가 **아닙니다**.

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/particle-intro-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/particle-intro-light.png" />
  <img src="../assets/onboarding/particle-intro-light.png" alt="데스크톱 첫 실행 가이드의 파티클 로고 인트로(중국어 간체 UI)" width="880" height="597" loading="lazy" decoding="async" />
</picture>
<br />
<sub>파티클 로고 인트로 · 라이트 및 다크 테마(중국어 간체 UI)</sub>
</div>

<details>
<summary>3단계 데모 스크린샷 보기 · 라이트 및 다크 테마(영어 / 중국어 / 독일어 UI)</summary>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/desktop-onboarding-step1-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/desktop-onboarding-step1-light.png" />
  <img src="../assets/onboarding/desktop-onboarding-step1-light.png" alt="1단계: 휴폰 연결 — 시뮬레이션된 기기 감지 및 미리보기(다크: 영어, 라이트: 중국어)" width="880" height="597" loading="lazy" decoding="async" />
</picture>
<br />
<sub>1 · 휴폰 연결 · 시뮬레이션된 기기 감지 및 미리보기(다크: 영어 · 라이트: 중국어)</sub>
</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/desktop-onboarding-step2-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/guide-step2-command.png" />
  <img src="../assets/onboarding/guide-step2-command.png" alt="2단계: 말하거나 명령 입력 — 시뮬레이션된 에이전트 작업 타임라인(다크: 영어, 라이트: 중국어)" width="880" height="597" loading="lazy" decoding="async" />
</picture>
<br />
<sub>2 · 말하거나 명령 입력 · 시뮬레이션된 작업 타임라인(다크: 영어 · 라이트: 중국어)</sub>
</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/desktop-onboarding-step3-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/guide-step3-narrow-de.png" />
  <img src="../assets/onboarding/guide-step3-narrow-de.png" alt="3단계: 언제든 중지 — 좁은 창에서의 즉시 중지 및 설정(다크: 영어, 라이트: 독일어)" width="880" height="620" loading="lazy" decoding="async" />
</picture>
<br />
<sub>3 · 언제든 중지 · Esc 즉시 중지 및 설정 단축키(다크: 영어 · 라이트: 독일어, 좁은 창)</sub>
</div>

</details>

<a id="downloads"></a>

## 다운로드 · v0.3.1

- **Mac · Apple Silicon** [`skyphone_0.3.1_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_aarch64.dmg) · [`skyphone_0.3.1_aarch64.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_aarch64.app.tar.gz)
- **Mac · Intel** [`skyphone_0.3.1_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64.dmg) · [`skyphone_0.3.1_x64.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64.app.tar.gz)
- **Windows · x64** [`skyphone_0.3.1_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64-setup.exe) · [`skyphone_0.3.1_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64_en-US.msi)
- **CLI · Mac** [`skyphone-v0.3.1-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-aarch64-apple-darwin.tar.gz) · [`skyphone-v0.3.1-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-x86_64-apple-darwin.tar.gz)
- **CLI · Windows** [`skyphone-v0.3.1-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-x86_64-pc-windows-msvc.zip)
- **CLI · Linux** [`skyphone-v0.3.1-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-x86_64-unknown-linux-gnu.tar.gz)

[GitHub Releases](https://github.com/qybaihe/skyphone/releases/tag/v0.3.1) · [SHA256SUMS.txt](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/SHA256SUMS.txt) · [Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)

<details>
<summary>🖥️ 데스크톱 앱 (macOS / Windows) · Node.js 22+</summary>

저장소 루트에서 실행 · Rust 1.85+ · Node.js 22+

```bash
cd app && npm ci && npm run build
# app/
npm run build:app
```

</details>

<a id="quick-start"></a>

## 컴퓨터용 CLI

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![License](https://img.shields.io/badge/%EB%9D%BC%EC%9D%B4%EC%84%A0%EC%8A%A4-MIT-38bdf8?style=for-the-badge)](../../LICENSE) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![qybaihe/skyphone Trendshift #18 (2026-12-22)](https://img.shields.io/badge/Trendshift-%2318%20Today%20%C2%B7%202026--12--22-0284c7?style=for-the-badge&logo=github&logoColor=white)](https://trendshift.io/repositories/426851)

**사전 준비:** `adb`, `libopus` + `pkg-config`(소스에서 빌드할 때 필요, Rust **1.85+** 포함), USB 디버깅이 켜진 안드로이드 기기 또는 에뮬레이터, 그리고 **유효한 ChatGPT 유료 구독(Plus / Pro / ProMax)**.

AI 에이전트를 사용한다면 위의 [한 문장 설정](#one-sentence-setup)부터 시작하거나, 아래 수동 단계를 따라 하세요.

### 1. 설치

[↓ 다운로드](#downloads)

**소스에서 직접 빌드** (Rust **1.85+**):

```bash
# macOS 시스템 의존성
brew install opus pkg-config android-platform-tools

# Ubuntu / Debian 시스템 의존성
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# 단일 파일 CLI 빌드 및 설치(iOS 시뮬레이터 지원을 원하면 --features ios 추가)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. 로그인

```bash
# 권장 방식: 브라우저와 localhost 콜백 페이지를 자동으로 엽니다
skyphone login

# 또는 기존 Codex CLI 로그인 재사용(기본 ~/.codex/auth.json, 경로 직접 지정 가능)
skyphone login --import-codex

# SSH / 헤드리스 환경: 아무 브라우저에서 URL을 열고 리다이렉트된 콜백 URL을 터미널에 붙여넣기
skyphone login --manual

# 요금제, 만료일, 인증 정보 경로 확인(토큰은 절대 출력하지 않음)
skyphone login --status

# 계정 전환 / 재인증
skyphone login --force

# ~/.skyphone/auth.json 삭제(외부 --auth-file 경로는 절대 삭제하지 않음)
skyphone logout
```

인증 정보는 `~/.skyphone/auth.json`에 저장되며(`0600` 권한, 자동 갱신), `--auth-file <path>` 또는 `SKYPHONE_AUTH_FILE` 환경 변수로 경로를 바꿀 수 있습니다.

### 3. 음성 대화, 스크립트, 원커맨드 실행

```bash
# 기본 두 명령어: 휴폰에 말로 지시(기본 음성 모드, 터미널에서 언제든 텍스트 입력 가능)
skyphone run

# 한 번에 설정 및 실행: 자동 로그인, adb 시작, 에뮬레이터 자동 연결, 사전 다운로드, 잔여 프로세스 정리
skyphone up --voice

# 컴퓨터 마이크 대신 Android 11+ 스마트폰 마이크에 말하기
skyphone up --voice --mic phone

# 최저 지연 음성 티어(쿼터 최대 10배 사용)
skyphone up --voice --speed ultrafast

# 제한 시간 안에 단일 지시를 수행하고 완료 시 자동 종료
skyphone run --once --max-duration 60 --text "설정을 열고 배터리 사용량을 확인해 줘"

# 로그인 없이 로컬에서 scrcpy 영상과 휴폰 오디오 확인
skyphone run --dry-run --phone-audio
```

### 4. 무선 ADB 및 에뮬레이터 프리셋

```bash
# Android 11+ 무선 디버깅(페어링 코드 입력 시 화면에 표시되지 않음)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# 원클릭 에뮬레이터 프리셋
# MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect mumu
# LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect ldplayer
# Nox: 127.0.0.1:62001 / 62025
skyphone connect nox
# BlueStacks: 127.0.0.1:5555
skyphone connect bluestacks

# 기기, 접이식 디스플레이, 협상된 스트림 해상도 확인
skyphone devices --displays --json
```

---

<a id="use-with-ai-agents"></a>

## 🤖 AI 에이전트와 함께 사용하기

내장된 [`skyphone` 스킬](../../skills/skyphone/SKILL.md)과 stdio MCP 서버를 한 번만 등록하면, 코딩 에이전트가 스스로 환경을 진단하고 휴폰을 제어할 수 있습니다:

```bash
# 1. 기존 에이전트 루트(~/.codex, ~/.claude, ~/.agents)에 SKILL.md 설치
skyphone skill install
# 옵션: --agent codex|claude|agents|all · --dir <경로> · --print · --force

# 2. skyphone MCP 서버 등록(기존 설정은 .bak으로 백업)
# ~/.codex/config.toml에 기록
skyphone mcp install --agent codex

# ./.mcp.json에 병합
skyphone mcp install --agent claude

# ./.mcp.json에 병합
skyphone mcp install --agent cursor

# 3. 에이전트 친화적 상태 점검 실행(실행 가능한 fix 명령어가 담긴 JSON checks[] 출력)
skyphone doctor --json
```

이제 자연스럽게 에이전트에게 요청하세요. 예: *"내 휴폰에 연결해서 설정을 열고 배터리 사용량을 확인해 줘"*. 에이전트는 다음과 같이 동작합니다:

1. **환경 자동 복구:** `skyphone doctor --json`을 실행하고 실패한 검사 항목의 `fix` 명령어(`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch`, `skyphone doctor --fix`)를 수행합니다.
2. **실행 및 검증:** 시간 제한 작업(`skyphone run --text "..." --once --max-duration 60`)을 실행하거나 MCP 도구(`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`)를 직접 호출합니다.
3. **요청 시 백그라운드 상주:** `skyphone up --voice --daemon`을 실행하고, `skyphone status --json`으로 상태를 확인한 뒤, `skyphone stop --all`로 정리합니다.

### 내장 MCP 도구 (`skyphone mcp`, 프로토콜 `2024-11-05`)

| 도구 | 기능 | Skydive 로그인 필요? |
| :--- | :--- | :---: |
| `list_devices` | 온라인 기기, 모델명, OS 버전, 해상도, 디스플레이 목록 조회 | 아니요 |
| `screenshot` | 현재 화면을 PNG 이미지로 캡처 | 아니요 |
| `tap` / `swipe` | `GeometrySnapshot`으로 매핑된 좌표 탭 또는 시간 지정 스와이프 | 아니요 |
| `tap_text` | 텍스트 / content-desc로 UIAutomator 요소를 찾아 중앙을 탭 | 아니요 |
| `launch_app` | 패키지명 또는 별칭(`wechat`, `camera`, `settings` 등)으로 앱 실행 | 아니요 |
| `nav` | 시스템 탐색(`back`, `home`, `recents`, `notifications`) | 아니요 |
| `start_session` | 실시간 Skydive 세션 시작(`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | 예 |
| `send_instruction` | 실행 중인 세션에 후속 텍스트 지시 전송 | 예 |
| `stop_session` | 특정 기기의 세션 또는 모든 활성 세션 중지 | — |

---

<a id="how-skyphone-works"></a>

## ⚙️ skyphone 작동 원리 · CLI

**⚡ 무트랜스코딩 WebRTC**

`scrcpy-server` v5.1(SHA-256 검증 자동 다운로드)이 휴폰의 하드웨어 MediaCodec에서 H.264를 한 번만 인코딩합니다. `skyphone`은 Annex-B 스트림을 그대로 RTP(`STAP-A` / `FU-A` / `AP`)로 패킷화하여 실측 **CPU 약 2%**, **17–24 fps**로 동작하며, SDP 검증 기반 H.265 자동 대체을 지원합니다.

**🎯 원자적 좌표 매핑, 어떤 화면이든 대응**

해상도를 하드코딩하지 않습니다. `wm size`에서 16px 정렬 프레임(`--max-long-edge 1056`)으로 스케일링하고 원자적 3계층 스냅샷(**논리 좌표 → 인코딩 영상 → 물리 픽셀**)으로 매핑합니다. 세로·가로 회전과 접이식 디스플레이 전환을 즉시 따라가며, 격리된 `scid`와 포트로 여러 대의 폰을 동시에 제어할 수 있습니다.

**🤖 에이전트 중심 설계**

`skyphone skill install`과 `skyphone mcp install` 한 번이면 Codex, Claude Code, Cursor 연동이 끝납니다. 에이전트는 `skyphone doctor --json`(실행 가능한 `fix` 명령어 포함)으로 스스로 진단하고, `run --once`로 제한된 작업을 수행하거나 `up --daemon`으로 백그라운드에 상주합니다.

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

| 핵심 기둥 | 메커니즘 | 장점 |
| :--- | :--- | :--- |
| **무트랜스코딩 미디어** | 휴폰 MediaCodec이 한 번만 인코딩하고, `skyphone`이 디바운스된 PLI/FIR 키프레임 재요청 및 IDR 킵얼라이브를 통해 Annex-B NALU를 RTP로 패킷화합니다. | 호스트의 FFmpeg/GStreamer 디코딩-재인코딩 루프가 불필요합니다. CPU 약 2%, 화면에서 모델까지 1초 미만의 지연 시간. |
| **원자적 3계층 좌표계** | `ArcSwap<GeometrySnapshot>`이 모델 논리 크기, 인코딩된 영상 크기, 회전 에포크를 물리 픽셀에 원자적으로 바인딩합니다. | 화면 회전, 접이식 디스플레이 전환, 해상도 스케일링 중에도 모델의 탭이 픽셀 단위로 정확합니다. |
| **복원력 있는 세션** | `--reconnect-policy never\|scrcpy-only\|always`(대화형 기본값 `always`, `--once` 시 `never`), 지수 백오프를 적용한 `--max-retries 6`. | `scrcpy-only`는 WebRTC 세션을 유지한 채 끊어진 휴폰 스트림만 재시작합니다. |
| **다중 기기 격리** | 기기별 랜덤 `scid`(`localabstract:scrcpy_<scid>`), 동적 `adb forward` 포트, `GeometryTracker`, `SessionRegistry` 항목 할당. | `--device A --device B`로 동시에 세션을 실행필도 소켓이나 좌표 충돌이 없습니다. |
| **자연스러운 입력과 텍스트** | 화면 가장자리 뒤로가기/홈/최근 앱 제스처, 두 손가락 핀치 줌, 관성 플링, 길게 누르기, UTF-8 클립보드 붙여넣기 후 자동 복원. | 최신 제스처 탐색과 비 ASCII 문자 메시지 입력을 추가 설정 없이 처리합니다. |

---

<a id="speed-tiers-and-latency"></a>

## ⚡ 속도 티어와 지연 시간

`run` / `up` / `serve`에서 `--speed`(또는 MCP `start_session`의 `speed`)를 선택해 지연 시간과 쿼터 사용량을 조절하세요:

| 플래그 | `session.model` | 동작 방식 | 쿼터 영향 |
| :--- | :--- | :--- | :--- |
| `--speed default` *(기본값)* | `sd-fast` | QA, 자동화, 장시간 세션에 적합한 균형 잡힌 응답 속도 | 1× 기준 |
| `--speed ultrafast` | `sd-ultrafast` | 대화형 음성 제어를 위한 최저 응답 지연 | 쿼터 사용량 **최대 10×**(OpenAI 기준) |
| `--model <slug>` | `<slug>` | 모델 명시적 지정(`--speed`보다 우선하며 `^[a-z0-9][a-z0-9_-]{0,63}$` 형식이어야 함) | 모델에 따라 다름 |

`--reasoning low|medium|high|xhigh`(기본값 `low`)와 조합해 단계별 추론 깊이를 조절할 수 있습니다.

### 실측 성능 및 검증

| 지표 | 실측값 / 기본값 | 범위 및 참고 사항 |
| :--- | :--- | :--- |
| **시작부터 세션 준비 완료까지** | **~1.4–2.3 s** | 로컬 안드로이드 기기 + WebRTC 핸드셰이크(테스트된 하드웨어/네트워크 기준) |
| **단계별 동작 간격 중앙값** | **~0.93 s** | 모델 명령 생성부터 scrcpy 주입까지의 엔드투엔드 루프 |
| **안드로이드 영상 CPU / 프레임레이트** | **~2% CPU · 17–24 fps** | 하드웨어 H.264 패스스루, 호스트 영상 디코딩 없음 |
| **안드로이드 제어 주입** | **~2 ms** | 로컬 scrcpy 제어 소켓 쓰기 |
| **USB / 무선 스트림 티어** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | RTCP 손실률 및 RTT 기반 적응형 비트레이트(`--no-adaptive-bitrate`로 비활성화) |
| **iOS 시뮬레이터 파이프라인** | **~19.7 fps · ~49 ms capture+encode** | iPhone 17 시뮬레이터(`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264; W3C 탭 HTTP RTT 약 0.58 s |
| **자동화 검증** | **단위·통합·모의 기기 테스트 · Ubuntu + macOS CI** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([워크플로](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## 📊 기능 매트릭스

| 기능 | 안드로이드(USB / 무선) | 에뮬레이터(MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| H.264 영상 업링크(`packetization-mode=1`) | **무트랜스코딩**(`scrcpy` v5.1) | **무트랜스코딩** | WDA MJPEG → OpenH264(**시뮬레이터 검증 완료**) |
| H.265 / HEVC(`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` 또는 SDP에서 H.265를 협상한 엔드포인트; SDP 게이트 자동 자동 대체(`--no-codec-fallback`으로 비활성화) | 예 | 아니요 |
| 해상도 / 회전 / 접이식 적응 | 지원(`--displays`, `--display`, 활성 화면 자동 추적) | 예 | @2x/@3x UIKit 포인트 매핑, 세로 및 가로 모드 |
| 터치, 드래그, 스크롤, 제스처, 핀치, 플링 | 지원(32B 멀티포인터 scrcpy 제어) | 예 | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| 음성 입력(`cpal` + Opus 48 kHz) | 지원(대화형 `run`에서 기본 활성화) | 예 | 지원(`run --ios`) |
| 스마트폰 마이크 음성 입력(`--mic phone`, Android 11+) | 지원(scrcpy `audio_source=mic` Opus) | 예 | 아니요 |
| 휴폰 오디오 업링크(`--phone-audio`, Android 11+) | 지원(scrcpy Opus 소켓, 마이크와 믹싱) | 예 | 아니요 |
| UIAutomator 하이브리드 그라울딩(`--uiautomator`, `tap_text`) | 예 | 예 | 아니요 |
| 앱 빠른 실행(`skyphone open`, `launch_app`) | 지원(20+ 중/영 별칭 + 제조사별 기본 카메라 앱 탐색) | 예 | 지원(`skyphone open settings --device <udid>`) |
| UTF-8 붙여넣기 + 클립보드 복원 | 지원(`--no-clipboard-restore`로 복원 해제) | 예 | WDA 페이스트보드 / 텍스트 액션 |
| 기기 검색 및 페어링 | `adb`, 무선 `pair` / `connect`, 백오프 재연결 | 원클릭 프리셋 | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| MCP 서버, Agent Skill, HTTP API, 다중 기기 | 예 | 예 | `DeviceAdapter` 경유 |

---

<a id="ios-simulator-and-device-support"></a>

## 📱 iOS 시뮬레이터 및 기기 지원

`--features ios`로 빌드하거나(해당 기능이 포함된 macOS CLI를 다운로드할 수도 있음; 부드러운 MJPEG 디코딩과 OpenH264 인코딩을 위해 컴파일 시 `--release` 권장) 부팅된 시뮬레이터에서 WebDriverAgent를 실행하세요(`CODE_SIGNING_ALLOWED=NO`, Apple ID 불필요):

```bash
# macOS에서 OpenH264 C++ 소스가 시스템 헤더를 찾을 수 있도록 SDKROOT 설정
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# adb 없이 부팅된 iOS 시뮬레이터 / 기기 검색
./target/release/skyphone devices --platform ios

# WDA MJPEG → OpenH264 영상 파이프라인 오프라인 성능 측정
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# WDA를 통한 실시간 Skydive 제어(SKYPHONE_WDA_URL 또는 http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "설정을 열고 아래로 스크롤해 줘" --once

# iOS에서 앱 빠르게 실행
./target/release/skyphone open settings --device <simulator-udid>
```

- **iOS 시뮬레이터 검증 완료:** **iPhone 17 시뮬레이터(iOS 27.2)**에서 엔드투엔드 테스트를 완료했습니다 — WDA MJPEG 캡처 → OpenH264 Baseline Annex-B → WebRTC, 3계층 좌표 매핑(`IosCoordMapper`: 모델 프레임 → 인코딩 픽셀 → UIKit 포인트), `com.apple.Preferences` 앱 내에서의 WDA W3C Actions 탭 및 스크롤. CI에서는 결정론적 mock-WDA + mock-Skydive WebRTC 테스트(`tests/ios_simulator.rs`)를 실행합니다.
- **실물 iPhone(하드웨어 미검증):** 신뢰/페어링되어 개발자 모드가 켜진 기기, 서명된 WebDriverAgent 빌드가 필요하며, iOS 17+에서는 CoreDevice 터널(`pymobiledevice3 remote start-tunnel` 또는 `go-ios tunnel start`)로 `8100`/`9100` 포트를 포워딩해야 합니다. 소프트웨어 OpenH264 인코딩과 WDA HTTP 액션은 안드로이드의 무트랜스코딩 scrcpy 채널보다 지연 시간이 깁니다.

---

<a id="command-reference"></a>

## 📖 명령어 레퍼런스

전역 플래그(하위 명령어 앞뒤 어디든 사용 가능): `--auth-file <path>`(`SKYPHONE_AUTH_FILE`), `--adb <path>`(`SKYPHONE_ADB_OVERRIDE`; `PATH`, `SKYPHONE_ADB`, MuMu 내장 `adb` 순으로 탐색).

### 인증

- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - 기본적으로 브라우저를 통해 ChatGPT OAuth 2.0 PKCE 인증을 수행합니다(클릭 가능한 URL, `localhost:1455/auth/callback` 로컬 콜백 페이지, Free 요금제 또는 미구독 시 유료 구독 안내 표시). `--manual`은 SSH/헤드리스 환경에서 콜백 URL을 붙여넣습니다. `--force`는 유효한 인증 정보가 있어도 다시 로그인합니다. `--status`는 요금제/만료일/경로를 출력하고 로그아웃 상태면 0이 아닌 코드로 종료합니다.
- **`skyphone logout`**
  - `~/.skyphone/`에 저장된 인증 정보를 삭제합니다. 외부 `--auth-file` 경로는 삭제하지 않습니다.

### 에이전트 온볼딩 및 백그라운드 세션

- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - 바이너리, 인증, 네트워크, `adb`, 기기, `scrcpy_server`, 기기 상태, 마이크를 점검하고 `ok` / `warn` / `fail`과 실행 가능한 `fix` 명령어를 반환합니다. `--prefetch`는 `scrcpy-server`를 미리 다운로드하고, `--fix`는 남아 있는 scrcpy `app_process`와 오래된 `adb forward` 항목을 정리합니다.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - 원커맨드 시작: 로그인 확인(`--import-codex` 또는 비대화형 stdin일 때 Codex 자격 증명 자동 가져오기), `adb start-server`, 에뮬레이터 자동 연결, scrcpy 사전 다운로드, 잔여물 정리 후 `run` 실행. `--daemon`은 `~/.skyphone/run/<serial>.pid`와 `<serial>.log`로 분리해 백그라운드 실행합니다.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - 백그라운드 `up --daemon` 세션을 조회하고 `SIGTERM`으로 정상 종료합니다.
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - 내장된 [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md)을 기존 에이전트 스킬 디렉터리에 설치합니다(기본값 `all`; `--force` 없이는 덮어쓰지 않음).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - MCP 클라이언트 설정을 작성하거나 병합합니다(기존 파일은 `.bak`으로 백업, 이미 설정된 경우 건너뜰).

### 기기, 앱 및 탐색

- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Android 11+ 무선 디버깅 페어링(`SKYPHONE_PAIR_CODE` 환경 변수 지원).
- **`skyphone connect <ip:port|preset>`** — 무선 ADB 연결; 프리셋: `mumu`, `ldplayer`, `nox`, `bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — 안드로이드 및/또는 iOS 기기, DPI/포인트, 스트림 크기, 디스플레이 목록 조회(`--platform ios`는 `--features ios` 필요).
- **`skyphone open <app|package> [--device <serial|udid>]`** — 패키지명 또는 별칭(`wechat`, `alipay`, 제조사 탐색 `camera`, `settings` 및 20+ 중/영 앱 별칭)으로 실행.
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — 시스템 제스처 또는 키 이벤트 주입.

### 실시간 세션 및 서버

- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - 하나 이상의 실시간 음성/텍스트 세션을 동시에 시작합니다(기본값: USB `4 Mbps @ 24 fps`, 무선 `2 Mbps @ 15 fps`). `--ios`는 WebDriverAgent를 통해 iOS 시뮬레이터/기기를 대상으로 합니다(`SKYPHONE_WDA_URL`, 기본값 `http://127.0.0.1:8100`).`--mic computer|phone`으로 음성 마이크를 선택합니다(기본값 `computer`; `phone`은 scrcpy `audio_source=mic`로 Android 11+ 기기 마이크를 수집하며 필요 시 `mic-voice-communication` / `mic-voice-recognition`으로 자동 전환, `--phone-audio`와 상호 배타적이며 `--ios`에서는 미지원).
  - **코덱 및 자동 대체:** Skydive(`/realtime/sd`)는 현재 **H.264만** 협상합니다. `--video-codec h265`는 `--dry-run`이나 SDP 응답에서 H.265를 협상하는 엔드포인트용입니다. H.264가 멈추면 원격 SDP가 H.265를 협상한 경우에만 H.265로 자동 전환하고(그렇지 않으면 H.264 캡처를 재시작), `--no-codec-fallback`은 이 자동 자동 대체/재시작을 끕니다.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Claude Code, Codex, Cursor 등 MCP 클라이언트를 위한 stdio JSON-RPC 2.0 MCP 서버를 실행합니다.`start_session`은 `"mic": "computer|phone"`을 지원합니다(잘못된 값은 오류를 반환).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - 로컬 HTTP API: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks`(`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop`(`{"serial": "..."}` 또는 전체 중지용 `{}`).

---

<a id="prerequisites-and-limits"></a>

## ⚠️ 사전 요구 사항 및 제한 사항

- **scrcpy-server v5.1:** 첫 사용 시 `~/.skyphone/bin/scrcpy-server-v5.1`로 자동 다운로드되며 SHA-256 검증을 거칩니다(`SKYPHONE_SCRCPY_SERVER`로 경로 지정 가능, 또는 `skyphone doctor --prefetch` 사용).
- **ChatGPT 요금제:** `/realtime/sd` 모델 기반 세션은 **ChatGPT Plus / Pro / ProMax**를 모두 지원하며 유효한 유료 구독이 필요합니다(Free 계정은 실시간 Skydive 제어를 지원하지 않습니다).
- **Skydive 영상 코덱:** `/realtime/sd` SDP 응답은 현재 **H.264만** 협상하므로 Skydive 세션에서는 `--video-codec h264`를 유지하세요. H.265는 `--dry-run` 및 SDP 응답에서 H.265를 협상하는 엔드포인트를 지원합니다.
- **안드로이드 제조사 보안 설정(화면은 보이지만 탭이 먹히지 않을 때):**
  - **Xiaomi / Redmi / POCO:** 개발자 옵션에서 *USB 디버깅(보안 설정)*을 켜세요.
  - **OPPO / OnePlus / realme:** 개발자 옵션에서 USB 모의 탭과 *권한 모니터링 비활성화*를 켜세요.
  - **vivo / iQOO:** 개발자 옵션에서 *USB 모의 클릭*을 켜세요.
  - `skyphone`은 `INJECT_EVENTS` / `SecurityException` 오류를 감지하면 세션을 끊지 않고 제조사별 안내를 로그에 남깁니다.
- **`FLAG_SECURE` 화면:** 은행, 결제, 비밀번호 화면은 안드로이드 시스템 정책에 따라 검은 화면으로 전달됩니다. `skyphone`은 비차단 힌트를 기록하며(`--secure-hint false`로 해제 가능), 휴폰에서 직접 인증을 마치면 보안 페이지가 닫힐 때 세션이 자동으로 재개됩니다.
- **macOS 마이크:** *시스템 설정 → 개인 정보 보호 및 보안 → 마이크*에서 터미널 / IDE에 마이크 권한을 허용하거나 `--text`를 사용하세요.
- **내장된 동작 차단 없음:** 확인 대화 상자, 앱 허용/차단 목록, 속도 제한이 없습니다. 중단 수단은 `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop`, MCP `stop_session`입니다.

---

<a id="faq"></a>

## ❓ 자주 묻는 질문

<details>
<summary><strong>ChatGPT Plus나 API 키로 skyphone을 사용할 수 있나요?</strong></summary>

네, **ChatGPT Plus / Pro / ProMax** 모두 유효한 유료 구독이 있으면 사용할 수 있습니다. 실시간 제어는 플랫폼 API 키가 아니라 ChatGPT 로그인 정보(브라우저 OAuth 또는 가져온 Codex CLI 자격 증명)를 사용해 `/realtime/sd` 엔드포인트를 호출합니다. Free 계정은 Skydive 세션을 위해 유료 구독이 필요합니다. 직접 MCP 기기 도구(`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`)는 Skydive를 사용하지 않으므로 구독 없이 작동합니다.

</details>

<details>
<summary><strong>원격 서버나 Codex CLI 안에서는 어떻게 로그인하나요?</strong></summary>

Codex 환경(또는 `~/.codex/auth.json`이 있는 모든 머신)에서는 `skyphone login --import-codex`를 실행하거나, stdin이 비대화형일 때 Codex 자격 증명을 자동으로 가져오는 `skyphone up`을 실행하세요. SSH/헤드리스 환경에서는 `skyphone login --manual`을 실행하고, 출력된 URL을 아무 브라우저에서 연 뒤 리다이렉트된 `http://localhost:1455/auth/callback?code=...&state=...` 주소를 터미널에 붙여넣으면 됩니다(브라우저에서 페이지가 열리지 않는 것은 정상입니다).

</details>

<details>
<summary><strong>왜 결제나 비밀번호 페이지에서 화면이 까매지나요?</strong></summary>

해당 앱들이 창에 안드로이드 `FLAG_SECURE`를 설정해 OS 수준에서 화면 캡처를 막기 때문에 `scrcpy`는 검은 프레임을 받게 됩니다. 휴폰에서 직접 보안 단계를 완료하세요. `skyphone`은 WebRTC 세션을 유지하고 있으며, 정상 프레임이 돌아오는 즉시 자동으로 재개합니다.

</details>

<details>
<summary><strong>skyphone은 메시지를 보내거나 결제하기 전에 확인을 거치나요?</strong></summary>

아니요. `skyphone`은 의도적으로 비차단 방식으로 설계되어 ADB로 미러링 가능한 모든 화면을 모델이 조작할 수 있습니다. 범위가 제한된 프롬프트를 사용하고, 보조 기기나 에뮬레이터에서 먼저 테스트한 뒤, 필요 시 `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop`, MCP `stop_session`으로 즉시 세션을 중단하세요.

</details>

---

<a id="contributing"></a>

## 🤝 기여하기

실기기 호환성 보고, 제스처/해상도 엣지 케이스, MCP 도구 개선 등 모든 기여를 환영합니다. Pull Request를 열기 전에 [CI](../../.github/workflows/ci.yml)와 동일한 검사를 실행해 주세요:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

브랜드 에셋은 [`docs/assets/logo.svg`](../../docs/assets/logo.svg)(반투명 글래스 앱 아이콘)와 [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg)(단색 메뉴 막대 / 파비콘 템플릿)에 있습니다.

## 🧩 [@qybaihe](https://github.com/qybaihe)의 다른 프로젝트

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — AI 리버스 엔지니어링 에이전트로부터 소프트웨어 릴리스를 보호하는 오픈소스 Counter-REA 블루 디펜스 MCP & CLI.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — AI 봇과 멀티 에이전트 협업 룸, 승인 게이트 기반 로컬 MCP를 통합한 네이티브 데스크톱 및 모바일 워크스페이스.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — 작은 판단 커널을 탑재한 코딩 에이전트 하네스.

<a id="license"></a>

## ⚖️ 라이선스

ChatGPT와 Skydive는 OpenAI의 상표입니다.

Skyphone 자체 코드에는 [MIT 라이선스](../../LICENSE)가 적용됩니다. [타사 구성 요소와 자료](../../LICENSES/README.md)에는 각각의 원래 라이선스가 적용됩니다.

Copyright skyphone contributors

## ⭐ Star 히스토리

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

지원 커뮤니티: [LINUX DO](https://linux.do) · [토론](https://github.com/qybaihe/skyphone/discussions)

</div>
