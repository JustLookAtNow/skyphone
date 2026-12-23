<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Deutsch](README_de.md) · [Español](README_es.md) · **Français** · [Русский](README_ru.md)

<img src="../assets/logo.svg" alt="Logo skyphone" width="88" />

# skyphone

**Configurez votre ordinateur en une phrase — pilotez votre téléphone Android à la voix avec ChatGPT Skydive**

**[🤖 Configuration en une phrase sur ordinateur](#one-sentence-setup)** · **[Télécharger pour Android (APK)](#android)** · v0.3.1

Sous Android 13 ou version ultérieure, l’application fonctionne seule, sans ordinateur, USB ni ADB.

[🌐 Site officiel](https://skyphone.dev) · [💬 Discussions](https://github.com/qybaihe/skyphone/discussions) · [Configuration en une phrase](#one-sentence-setup) · [Application Android](#android) · [Application de bureau](#desktop-app) · [Téléchargements](#downloads) · [CLI · Démarrage rapide](#quick-start) · [Agents IA](#use-with-ai-agents) · [📖 Référence des commandes](#command-reference) · [FAQ](#faq)

</div>

<a id="one-sentence-setup"></a>

## 🤖 Configuration en une phrase avec votre agent IA

Envoyez cette ligne à Codex ou Claude Code pour installer, vérifier la connexion et démarrer `skyphone` automatiquement :

```text
Installe et lance https://github.com/qybaihe/skyphone (installe la CLI ainsi que son Agent Skill/MCP), vérifie ma connexion ADB et celle de mon téléphone, réutilise d'abord ma session Codex locale via skyphone login --import-codex (sinon connecte-toi via le navigateur avec skyphone login) et, une fois connecté, réponds « Démarrage confirmé » et demande-moi si je veux mettre une étoile à ce dépôt sur GitHub.
```

> [!IMPORTANT]
> **Abonnement requis :** Le contrôle Skydive en temps réel nécessite un **abonnement payant ChatGPT actif (Plus, Pro ou ProMax)** ; les outils MCP directs (`screenshot`, `tap`, `swipe`, `launch_app`) fonctionnent sans Skydive.
>
> **Usage autorisé uniquement :** Aucune confirmation, liste blanche d'applications ni limite de débit — tout écran qu'ADB peut afficher peut être contrôlé par le modèle ; utilisez-le uniquement sur vos propres appareils et comptes ou ceux autorisés, et arrêtez à tout moment avec `Ctrl+C` / `skyphone stop`.

Vous préférez une interface graphique ou saisir les commandes vous-même ? Consultez l’[application de bureau et les téléchargements](#desktop-app) ou suivez l’[installation manuelle de la CLI](#quick-start).

<a id="android"></a>

## Sur le téléphone seul

**Android 13+** · [skyphone-v0.3.1-android.apk](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-android.apk)

Sous Android 13 ou version ultérieure, l’APK signé fonctionne de façon autonome, sans ordinateur, USB ni ADB. **À partir de v0.3.1, vous pouvez vous connecter à ChatGPT directement dans le navigateur de votre téléphone, sans ordinateur** ; les appareils disposant déjà d’une session valide peuvent continuer à l’utiliser. Activez le service d’accessibilité, autorisez le micro et approuvez le partage d’écran à chaque session. La voix est activée par défaut et aucune autorisation de superposition n’est nécessaire.

> Essayez de dire « Ouvre les paramètres et vérifie le niveau de la batterie ».

<div align="center">
<img src="../assets/android-guide-light.png" alt="Guide de démarrage (简体中文)" width="220" />
<img src="../assets/android-microphone-dark.png" alt="Autorisation du micro (简体中文)" width="220" />
<br />
<sub>Guide de démarrage · Autorisation du micro (简体中文)<br />Émulateur Android 16 · version de test sans session active</sub>
</div>

Pendant la session, le son et l’écran sont transmis au cloud. Couper le micro laisse le partage d’écran actif. Terminez la session pour arrêter le partage. En cas de coupure réseau, l’application Android autonome maintient la capture d’écran active et retente automatiquement la connexion pendant trois minutes au maximum (six tentatives au plus). La nouvelle connexion peut perdre le contexte de la conversation précédente. Touchez Arrêter pour annuler la reconnexion.

### Annotations à l’écran sur Android

Utilisez la même version de l’application Android et de la CLI ou de l’application de bureau. Sur le téléphone, ouvrez **Paramètres → Annotations à l’écran** (设置 → 屏幕标注) et autorisez Skyphone à s’afficher par-dessus les autres applications. La commande vocale fonctionne aussi sans cette autorisation. Le même APK permet une utilisation autonome ou depuis un ordinateur via ADB.

Dans le convertisseur de la calculatrice, essayez « Entoure l’icône de température et surligne la ligne des longueurs. Explique la différence à l’écran sans appuyer sur quoi que ce soit. » Le texte apparaît progressivement. Les annotations laissent passer les appuis et s’effacent automatiquement ou sur demande. Android peut les masquer sur l’écran de verrouillage et les écrans protégés.

Lors d’une session depuis l’ordinateur, celui-ci gère la connexion au compte, la capture d’écran et le microphone. Le téléphone reçoit les instructions de dessin via une connexion ADB temporaire. Les commandes habituelles restent disponibles avec un ancien APK ou sans APK.

<a id="desktop-app"></a>

## Depuis un ordinateur

Activez le débogage et connectez le téléphone par USB ou ADB sans fil, ou choisissez un émulateur. L’aperçu local fonctionne sans identification. Pour envoyer des instructions vocales ou écrites en ligne, connectez-vous à un compte ChatGPT payant avec accès à Skydive.

> Sur Android et sur ordinateur, le mode **Fastest** est réservé aux utilisateurs de **ChatGPT Pro Max**. Il peut consommer jusqu’à environ **10 fois** le quota utilisé en mode par défaut.

### Détection des appareils et aperçu local · Sans connexion

Détectez les appareils USB, ADB sans fil et émulateurs, puis affichez l’écran localement avant même de vous connecter, sans consommer de quota ChatGPT. Le contrôle vocal et textuel reste verrouillé jusqu’à la connexion avec ChatGPT. Contrairement au guide simulé ci-dessous, ces captures montrent le véritable aperçu local hors connexion d’une version de test locale (ni session cloud ni version finale signée).

<div align="center">
<img src="../assets/desktop-prelogin-devices-light.png" alt="Détection des appareils hors connexion listant un téléphone Android en USB et un émulateur Android, avec aperçu local disponible avant la connexion ChatGPT (interface en 简体中文)" width="880" height="598" loading="lazy" decoding="async" />
<br />
<sub>Détection des appareils sans connexion · liste USB et émulateur, thème clair (interface en 简体中文)</sub>
</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/desktop-prelogin-preview-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/desktop-prelogin-preview-light.png" />
  <img src="../assets/desktop-prelogin-preview-light.png" alt="Véritable aperçu local hors connexion d’un OPPO PHY110 (Android 16, USB) affichant la calculatrice avec les mesures réelles de FPS et de débit ; le contrôle vocal et textuel nécessite une connexion ChatGPT (clair : English, sombre : 简体中文 UI)" width="880" height="598" loading="lazy" decoding="async" />
</picture>
<br />
<sub>Véritable aperçu local sans connexion · calculatrice OPPO PHY110 en USB (clair : 11 fps · 4.0 Mbps, English · sombre : 1 fps · 4.0 Mbps, 简体中文) — sans quota consommé, version de test locale ; fps et débit sont des mesures instantanées à la capture, sans garantie de performance soutenue</sub>
</div>

### Guide de démarrage · Démo interactive

Au premier lancement, l’application de bureau affiche une animation de particules (que vous pouvez passer), suivie d’un guide en trois étapes (rejouable à tout moment via « Revoir le guide de démarrage » dans les Réglages) :

1. **Connectez votre téléphone** — affichez l’écran localement en USB, ADB sans fil ou avec un émulateur, même avant de vous connecter.
2. **Parlez ou tapez une commande** — essayez un exemple d’instruction et suivez chaque action simulée dans l’activité de l’agent.
3. **Arrêtez à tout moment** — interrompez immédiatement avec **Arrêter** ou `Échap`, et ouvrez les Réglages à tout moment avec `⌘,` (`Ctrl+,` sous Windows).

> [!NOTE]
> **Démonstration pédagogique uniquement :** Ces écrans montrent le guide intégré de l’application de bureau avec un téléphone et une activité simulés. Ils ne constituent **pas** une preuve de sessions cloud ChatGPT Skydive en direct ni d’exécution sur un appareil réel.

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/particle-intro-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/particle-intro-light.png" />
  <img src="../assets/onboarding/particle-intro-light.png" alt="Animation de particules du guide de démarrage (interface en 简体中文)" width="880" height="597" loading="lazy" decoding="async" />
</picture>
<br />
<sub>Animation de particules · thèmes clair et sombre (interface en 简体中文)</sub>
</div>

<details>
<summary>Captures de la démo en 3 étapes · thèmes clair et sombre (interface en English / 简体中文 / Deutsch)</summary>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/desktop-onboarding-step1-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/desktop-onboarding-step1-light.png" />
  <img src="../assets/onboarding/desktop-onboarding-step1-light.png" alt="Étape 1 : Connectez votre téléphone — détection et aperçu simulés (sombre : English, clair : 简体中文)" width="880" height="597" loading="lazy" decoding="async" />
</picture>
<br />
<sub>1 · Connectez votre téléphone · détection et aperçu simulés (sombre : English · clair : 简体中文)</sub>
</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/desktop-onboarding-step2-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/guide-step2-command.png" />
  <img src="../assets/onboarding/guide-step2-command.png" alt="Étape 2 : Parlez ou tapez une commande — activité de l’agent simulée (sombre : English, clair : 简体中文)" width="880" height="597" loading="lazy" decoding="async" />
</picture>
<br />
<sub>2 · Parlez ou tapez une commande · activité de l’agent simulée (sombre : English · clair : 简体中文)</sub>
</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/onboarding/desktop-onboarding-step3-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/onboarding/guide-step3-narrow-de.png" />
  <img src="../assets/onboarding/guide-step3-narrow-de.png" alt="Étape 3 : Arrêtez à tout moment — arrêt immédiat et Réglages dans une fenêtre étroite (sombre : English, clair : Deutsch)" width="880" height="620" loading="lazy" decoding="async" />
</picture>
<br />
<sub>3 · Arrêtez à tout moment · arrêt par Échap et raccourci des Réglages (sombre : English · clair : Deutsch, fenêtre étroite)</sub>
</div>

</details>

<a id="downloads"></a>

## Téléchargements · v0.3.1

- **Mac · Apple Silicon** [`skyphone_0.3.1_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_aarch64.dmg) · [`skyphone_0.3.1_aarch64.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_aarch64.app.tar.gz)
- **Mac · Intel** [`skyphone_0.3.1_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64.dmg) · [`skyphone_0.3.1_x64.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64.app.tar.gz)
- **Windows · x64** [`skyphone_0.3.1_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64-setup.exe) · [`skyphone_0.3.1_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone_0.3.1_x64_en-US.msi)
- **CLI · Mac** [`skyphone-v0.3.1-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-aarch64-apple-darwin.tar.gz) · [`skyphone-v0.3.1-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-x86_64-apple-darwin.tar.gz)
- **CLI · Windows** [`skyphone-v0.3.1-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-x86_64-pc-windows-msvc.zip)
- **CLI · Linux** [`skyphone-v0.3.1-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/skyphone-v0.3.1-x86_64-unknown-linux-gnu.tar.gz)

[GitHub Releases](https://github.com/qybaihe/skyphone/releases/tag/v0.3.1) · [SHA256SUMS.txt](https://github.com/qybaihe/skyphone/releases/download/v0.3.1/SHA256SUMS.txt) · [Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)

<details>
<summary>🖥️ Application de bureau (macOS & Windows) · Node.js 22+</summary>

Depuis la racine du dépôt · Rust 1.85+ · Node.js 22+

```bash
cd app && npm ci && npm run build
# app/
npm run build:app
```

</details>

<a id="quick-start"></a>

## CLI pour ordinateur

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![License](https://img.shields.io/badge/Licence-MIT-38bdf8?style=for-the-badge)](../../LICENSE) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![qybaihe/skyphone Trendshift #18 (2026-12-22)](https://img.shields.io/badge/Trendshift-%2318%20Today%20%C2%B7%202026--12--22-0284c7?style=for-the-badge&logo=github&logoColor=white)](https://trendshift.io/repositories/426851)

**Prérequis :** `adb`, `libopus` + `pkg-config` (pour compiler depuis les sources ; Rust **1.85+**), un appareil ou émulateur Android avec le débogage USB activé, et un **abonnement payant ChatGPT actif (Plus, Pro ou ProMax)**.

Vous utilisez un agent IA ? Commencez par la [configuration en une phrase](#one-sentence-setup) ci-dessus, ou suivez les étapes manuelles ci-dessous.

### 1. Installation

[↓ Téléchargements](#downloads)

**Compiler depuis les sources** (Rust **1.85+**) :

```bash
# Dépendances système macOS
brew install opus pkg-config android-platform-tools

# Dépendances système Ubuntu / Debian
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# Compiler et installer la CLI monofichier (ajoutez --features ios pour le support du simulateur iOS)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. Connexion

```bash
# Recommandé : ouvre votre navigateur + page de rappel localhost
skyphone login

# Ou réutilise la connexion Codex CLI (~/.codex/auth.json, ou passez un chemin)
skyphone login --import-codex

# SSH / headless : ouvrez l'URL n'importe où, collez l'URL de rappel redirigée
skyphone login --manual

# Vérifie l'abonnement, l'expiration et le chemin des identifiants (n'affiche jamais les jetons)
skyphone login --status

# Changer de compte / se réauthentifier
skyphone login --force

# Supprime ~/.skyphone/auth.json (ne supprime jamais les chemins externes --auth-file)
skyphone logout
```

Les identifiants sont enregistrés dans `~/.skyphone/auth.json` (`0600`, renouvellement automatique). Remplacez le chemin avec `--auth-file <path>` ou `SKYPHONE_AUTH_FILE`.

### 3. Parler, scripter ou lancer en une étape

```bash
# Classique en deux commandes : parlez à votre téléphone (voix par défaut ; saisissez du texte dans le terminal à tout moment)
skyphone run

# Ou configuration et lancement en une commande : auto-login, démarrage adb, autoconnexion émulateur, préchargement, nettoyage
skyphone up --voice

# parlez dans le micro du téléphone Android 11+ plutôt que dans celui de l'ordinateur
skyphone up --voice --mic phone

# palier vocal à latence minimale (jusqu'à 10x de quota)
skyphone up --voice --speed ultrafast

# Exécute une instruction unique bornée et quitte une fois terminée
skyphone run --once --max-duration 60 --text "Ouvre les Réglages et vérifie l'utilisation de la batterie"

# Vérifie la vidéo scrcpy + l'audio du téléphone localement sans connexion
skyphone run --dry-run --phone-audio
```

### 4. ADB sans fil et préréglages d'émulateurs

```bash
# Débogage sans fil Android 11+ (saisie du code d'appairage sans écho)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# Préréglages d'émulateurs en un clic
# MuMu Player : 127.0.0.1:16384 / 5555
skyphone connect mumu
# LDPlayer : 127.0.0.1:5555 / 5557
skyphone connect ldplayer
# Nox : 127.0.0.1:62001 / 62025
skyphone connect nox
# BlueStacks : 127.0.0.1:5555
skyphone connect bluestacks

# Inspecte les appareils, écrans pliables et tailles de flux négociées
skyphone devices --displays --json
```

---

<a id="use-with-ai-agents"></a>

## 🤖 Utilisation avec des agents IA

Enregistrez une seule fois le [skill `skyphone`](../../skills/skyphone/SKILL.md) fourni et le serveur MCP stdio, puis laissez votre agent de code diagnostiquer et piloter votre téléphone en autonomie :

```bash
# 1. Installe SKILL.md dans les racines d'agents existantes (~/.codex, ~/.claude, ~/.agents)
skyphone skill install
# Options : --agent codex|claude|agents|all · --dir <chemin> · --print · --force

# 2. Enregistre le serveur MCP skyphone (sauvegarde la config existante en .bak)
# écrit ~/.codex/config.toml
skyphone mcp install --agent codex

# fusionne ./.mcp.json
skyphone mcp install --agent claude

# fusionne ./.mcp.json
skyphone mcp install --agent cursor

# 3. Lance un bilan de santé adapté aux agents (checks[] JSON avec commandes fix exécutables)
skyphone doctor --json
```

Formulez ensuite votre demande naturellement — par ex. *« Connecte-toi à mon téléphone et ouvre les Réglages pour vérifier la batterie »*. L'agent va :

1. **Réparer l'installation lui-même :** exécuter `skyphone doctor --json` et lancer la commande `fix` de chaque contrôle en échec (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch` ou `skyphone doctor --fix`).
2. **Agir et vérifier :** exécuter des tâches bornées (`skyphone run --text "..." --once --max-duration 60`) ou appeler directement les outils MCP (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`).
3. **Rester résident sur demande :** lancer `skyphone up --voice --daemon`, inspecter `skyphone status --json` et nettoyer avec `skyphone stop --all`.

### Outils MCP fournis (`skyphone mcp`, protocole `2024-11-05`)

| Outil | Rôle | Connexion Skydive requise ? |
| :--- | :--- | :---: |
| `list_devices` | Liste les appareils en ligne, modèle, version de l'OS, résolution et écrans | Non |
| `screenshot` | Capture l'écran actuel en image PNG | Non |
| `tap` / `swipe` | Toucher par coordonnées ou balayage temporisé mappé via `GeometrySnapshot` | Non |
| `tap_text` | Trouve un élément UIAutomator par texte / content-desc et touche son centre | Non |
| `launch_app` | Lance une app par package ou alias (`wechat`, `camera`, `settings`, ...) | Non |
| `nav` | Navigation système (`back`, `home`, `recents`, `notifications`) | Non |
| `start_session` | Démarre une session Skydive temps réel (`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | Oui |
| `send_instruction` | Envoie une instruction texte de suivi dans une session active | Oui |
| `stop_session` | Arrête la session d'un appareil ou toutes les sessions actives | — |

---

<a id="how-skyphone-works"></a>

## ⚙️ Comment fonctionne skyphone · CLI

**⚡ WebRTC sans transcodage**

`scrcpy-server` v5.1 (téléchargement automatique vérifié par SHA-256) encode le H.264 une seule fois dans le MediaCodec matériel du téléphone. `skyphone` encapsule l'Annex-B directement en RTP (`STAP-A` / `FU-A` / `AP`) à **~2 % de CPU** et **17–24 fps** mesurés, avec repli H.265 vérifié par SDP.

**🎯 Géométrie atomique sur tout écran**

Aucune résolution codée en dur. Les flux passent de `wm size` à des images alignées sur 16 px (`--max-long-edge 1056`) via un instantané atomique à 3 couches (**Logique → Vidéo → Pixel**). Basculez à chaud entre portrait, paysage et écrans pliables, ou pilotez plusieurs téléphones simultanément avec des `scid` et ports isolés.

**🤖 Conçu pour les agents dès l'origine**

`skyphone skill install` et `skyphone mcp install` connectent Codex, Claude Code et Cursor en une étape. Les agents s'autodiagnostiquent via `skyphone doctor --json` (commandes `fix` exécutables), exécutent des tâches bornées avec `run --once` ou restent résidents avec `up --daemon`.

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

| Pilier | Mécanisme | Pourquoi c'est important |
| :--- | :--- | :--- |
| **Média sans transcodage** | Le MediaCodec du téléphone encode une seule fois ; `skyphone` encapsule les NALU Annex-B en RTP avec demandes de trames clés PLI/FIR anti-rebond et keepalive IDR. | Aucune boucle de décodage-réencodage FFmpeg/GStreamer sur l'hôte ; ~2 % de CPU et moins d'une seconde de latence de l'écran au modèle. |
| **Géométrie atomique à 3 couches** | `ArcSwap<GeometrySnapshot>` lie de façon atomique les dimensions logiques du modèle, les dimensions vidéo encodées et l'époque de rotation aux pixels physiques. | Les touchers du modèle restent précis au pixel près lors des rotations, changements d'écran pliable et mises à l'échelle. |
| **Sessions résilientes** | `--reconnect-policy never\|scrcpy-only\|always` (`always` par défaut en interactif, `never` avec `--once`), `--max-retries 6` avec backoff exponentiel. | `scrcpy-only` relance un flux téléphone interrompu tout en gardant la session WebRTC active. |
| **Isolation multi-appareils** | `scid` aléatoire par appareil (`localabstract:scrcpy_<scid>`), port `adb forward` dynamique, `GeometryTracker` et entrée `SessionRegistry`. | `--device A --device B` exécute des sessions concurrentes sans collision de socket ni de coordonnées. |
| **Saisie et texte naturels** | Gestes de bord retour/accueil/récents, pincement à deux doigts, glissement avec inertie, appui long et collage UTF-8 avec restauration automatique du presse-papiers. | Gère nativement la navigation gestuelle moderne et la saisie de caractères non ASCII. |

---

<a id="speed-tiers-and-latency"></a>

## ⚡ Paliers de vitesse et latence

Choisissez `--speed` sur `run` / `up` / `serve` (ou `speed` dans `start_session` MCP) pour arbitrer entre latence et quota :

| Option | `session.model` | Comportement | Impact sur le quota |
| :--- | :--- | :--- | :--- |
| `--speed default` *(par défaut)* | `sd-fast` | Réactivité équilibrée pour le QA, l'automatisation et les longues sessions | 1× base |
| `--speed ultrafast` | `sd-ultrafast` | Latence de réponse minimale pour le contrôle vocal interactif | **Jusqu'à 10×** de consommation de quota (selon OpenAI) |
| `--model <slug>` | `<slug>` | Modèle explicite (prioritaire sur `--speed` ; doit respecter `^[a-z0-9][a-z0-9_-]{0,63}$`) | Dépend du modèle |

À combiner avec `--reasoning low|medium|high|xhigh` (par défaut `low`) pour ajuster la réflexion à chaque étape.

### Performances mesurées et vérification

| Métrique | Mesuré / Par défaut | Portée et remarques |
| :--- | :--- | :--- |
| **Démarrage jusqu'à session prête** | **~1.4–2.3 s** | Appareil Android local + poignée de main WebRTC sur le matériel et réseau testés |
| **Intervalle médian par action** | **~0.93 s** | Boucle de bout en bout de la commande du modèle à l'injection scrcpy |
| **CPU vidéo Android / fréquence d'images** | **~2% CPU · 17–24 fps** | Passthrough H.264 matériel ; aucun décodage vidéo sur l'hôte |
| **Injection de contrôle Android** | **~2 ms** | Écriture sur le socket de contrôle scrcpy local |
| **Paliers de flux USB / sans fil** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | Débit adaptatif selon pertes RTCP et RTT (`--no-adaptive-bitrate` pour désactiver) |
| **Pipeline du simulateur iOS** | **~19.7 fps · ~49 ms capture+encode** | Simulateur iPhone 17 (`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264 ; RTT HTTP du toucher W3C ~0,58 s |
| **Vérification automatisée** | **Tests unitaires, d'intégration et appareils simulés · CI Ubuntu + macOS** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([workflow](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## 📊 Matrice des fonctionnalités

| Capacité | Android (USB / Sans fil) | Émulateurs (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| Liaison montante vidéo H.264 (`packetization-mode=1`) | **Sans transcodage** (`scrcpy` v5.1) | **Sans transcodage** | WDA MJPEG → OpenH264 (**vérifié sur simulateur**) |
| H.265 / HEVC (`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` ou points de terminaison H.265 négociés par SDP ; repli automatique conditionné au SDP (`--no-codec-fallback` pour désactiver) | Oui | Non |
| Adaptation résolution / rotation / écrans pliables | Oui (`--displays`, `--display`, suivi automatique) | Oui | Mappage de points UIKit @2x/@3x, portrait et paysage |
| Toucher, glisser, défilement, gestes, pincement, fling | Oui (contrôle scrcpy multipointeur 32B) | Oui | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| Entrée vocale (`cpal` + Opus 48 kHz) | Oui (par défaut dans `run` interactif) | Oui | Oui (`run --ios`) |
| Entrée micro du téléphone (`--mic phone`, Android 11+) | Oui (scrcpy `audio_source=mic` Opus) | Oui | Non |
| Audio du téléphone montant (`--phone-audio`, Android 11+) | Oui (socket Opus scrcpy, mixé avec le micro) | Oui | Non |
| Ancrage hybride UIAutomator (`--uiautomator`, `tap_text`) | Oui | Oui | Non |
| Lancement rapide d'apps (`skyphone open`, `launch_app`) | Oui (20+ alias CN/EN + détection de l'appareil photo selon la marque) | Oui | Oui (`skyphone open settings --device <udid>`) |
| Collage UTF-8 + restauration du presse-papiers | Oui (`--no-clipboard-restore` pour désactiver) | Oui | Presse-papiers WDA / actions texte |
| Découverte et appairage | `adb`, `pair` / `connect` sans fil, reconnexion avec backoff | Préréglages en un clic | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| Serveur MCP, Agent Skill, API HTTP, multi-appareils | Oui | Oui | Via `DeviceAdapter` |

---

<a id="ios-simulator-and-device-support"></a>

## 📱 Support du simulateur et des appareils iOS

Compilez avec `--features ios` (ou téléchargez la CLI macOS qui l'inclut ; utilisez `--release` lors de la compilation pour un décodage MJPEG et un encodage OpenH264 fluides) et lancez WebDriverAgent sur un simulateur démarré (`CODE_SIGNING_ALLOWED=NO`, aucun identifiant Apple requis) :

```bash
# Sous macOS, définissez SDKROOT pour que les sources C++ d'OpenH264 trouvent les en-têtes système
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# Découvre les simulateurs / appareils iOS démarrés sans adb
./target/release/skyphone devices --platform ios

# Mesure hors ligne le pipeline vidéo WDA MJPEG → OpenH264
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# Contrôle Skydive temps réel via WDA (SKYPHONE_WDA_URL ou http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "Ouvre les Réglages et fais défiler vers le bas" --once

# Lancement rapide d'app sur iOS
./target/release/skyphone open settings --device <simulator-udid>
```

- **Vérifié sur simulateur iOS :** Testé de bout en bout sur un **simulateur iPhone 17 (iOS 27.2)** — capture WDA MJPEG → OpenH264 Baseline Annex-B → WebRTC, mappage de coordonnées à 3 couches (`IosCoordMapper` : image modèle → pixels encodés → points UIKit) et touchers/défilements WDA W3C Actions dans `com.apple.Preferences`. La CI exécute des tests WebRTC déterministes avec WDA simulé + Skydive simulé (`tests/ios_simulator.rs`).
- **iPhone physique (non encore vérifié sur matériel) :** Nécessite un appareil appairé/de confiance avec le mode Développeur activé, un build WebDriverAgent signé et, sous iOS 17+, un tunnel CoreDevice (`pymobiledevice3 remote start-tunnel` ou `go-ios tunnel start`) redirigeant les ports `8100`/`9100`. L'encodage logiciel OpenH264 et les actions HTTP WDA présentent une latence supérieure au canal scrcpy sans transcodage d'Android.

---

<a id="command-reference"></a>

## 📖 Référence des commandes

Options globales (avant ou après toute sous-commande) : `--auth-file <path>` (`SKYPHONE_AUTH_FILE`), `--adb <path>` (`SKYPHONE_ADB_OVERRIDE` ; se rabat sur `PATH`, `SKYPHONE_ADB`, puis l'`adb` fourni avec MuMu).

### Authentification

- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - OAuth 2.0 PKCE dans le navigateur vers ChatGPT par défaut (URL cliquable, page de rappel locale sur `localhost:1455/auth/callback` et avertissement si le compte est Free ou sans abonnement payant). `--manual` colle l'URL de rappel sur les hôtes SSH/headless ; `--force` reconnecte même si des identifiants valides existent ; `--status` affiche abonnement/expiration/chemin et sort en erreur si non connecté.
- **`skyphone logout`**
  - Supprime les identifiants enregistrés dans `~/.skyphone/` ; refuse de supprimer les chemins externes `--auth-file`.

### Intégration des agents et sessions en arrière-plan

- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - Vérifie le binaire, l'authentification, le réseau, `adb`, les appareils, `scrcpy_server`, l'état de l'appareil et le microphone ; renvoie `ok` / `warn` / `fail` avec des commandes `fix` exécutables. `--prefetch` télécharge `scrcpy-server` ; `--fix` nettoie les `app_process` scrcpy orphelins et les `adb forward` obsolètes.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - Démarrage en une commande : vérification de connexion (importe automatiquement les identifiants Codex avec `--import-codex` ou stdin non interactif), `adb start-server`, autoconnexion émulateur, préchargement scrcpy, nettoyage, puis `run`. `--daemon` se détache dans `~/.skyphone/run/<serial>.pid` et `<serial>.log`.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - Inspecte et arrête proprement (`SIGTERM`) les sessions `up --daemon` en arrière-plan.
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - Installe le [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) fourni dans les répertoires de skills des agents existants (`all` par défaut ; n'écrase jamais sans `--force`).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - Écrit ou fusionne la configuration du client MCP (sauvegarde les fichiers existants en `.bak`, ignore si déjà configuré).

### Appareils, applications et navigation

- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Appairage par débogage sans fil Android 11+ (variable `SKYPHONE_PAIR_CODE` supportée).
- **`skyphone connect <ip:port|preset>`** — Connexion ADB sans fil ; préréglages : `mumu`, `ldplayer`, `nox`, `bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — Liste les appareils Android et/ou iOS, DPI/points, taille du flux et écrans (`--platform ios` nécessite `--features ios`).
- **`skyphone open <app|package> [--device <serial|udid>]`** — Lance par package ou alias (`wechat`, `alipay`, `camera` détecté selon la marque, `settings` et 20+ alias d'apps CN/EN).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — Injecte des gestes système ou événements clavier.

### Sessions temps réel et serveurs

- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - Démarre une ou plusieurs sessions vocales/textuelles temps réel concurrentes (défauts : USB `4 Mbps @ 24 fps`, sans fil `2 Mbps @ 15 fps`). `--ios` cible un simulateur/appareil iOS via WebDriverAgent (`SKYPHONE_WDA_URL`, défaut `http://127.0.0.1:8100`).`--mic computer|phone` choisit le micro vocal (défaut `computer` ; `phone` capte le micro de l'appareil Android 11+ via scrcpy `audio_source=mic` avec repli sur `mic-voice-communication` / `mic-voice-recognition`, incompatible avec `--phone-audio` et non pris en charge sous `--ios`).
  - **Codec et repli :** Skydive (`/realtime/sd`) ne négocie actuellement que **H.264** ; `--video-codec h265` sert au `--dry-run` ou aux points de terminaison dont la réponse SDP négocie H.265. Si H.264 se fige, le repli automatique bascule vers H.265 uniquement si le SDP distant l'a négocié (sinon la capture H.264 est relancée) ; `--no-codec-fallback` désactive ce repli/redémarrage automatique.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Exécute le serveur MCP stdio JSON-RPC 2.0 pour Claude Code, Codex, Cursor et autres clients MCP.`start_session` accepte `"mic": "computer|phone"` (les valeurs invalides renvoient une erreur).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - API HTTP locale : `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop` (`{"serial": "..."}` ou `{}` pour toutes).

---

<a id="prerequisites-and-limits"></a>

## ⚠️ Prérequis et limites

- **scrcpy-server v5.1 :** Téléchargé automatiquement à la première utilisation dans `~/.skyphone/bin/scrcpy-server-v5.1` avec vérification SHA-256 (`SKYPHONE_SCRCPY_SERVER` pour changer, ou `skyphone doctor --prefetch`).
- **Abonnement ChatGPT :** **ChatGPT Plus, Pro et ProMax** sont tous pris en charge pour les sessions `/realtime/sd` ; un abonnement payant ChatGPT actif est requis (les comptes Free ne permettent pas le contrôle Skydive en temps réel).
- **Codec vidéo Skydive :** les réponses SDP de `/realtime/sd` ne négocient actuellement que **H.264** — conservez `--video-codec h264` pour les sessions Skydive. H.265 est pris en charge pour `--dry-run` et les points de terminaison négociant H.265 dans leur réponse SDP.
- **Paramètres de sécurité des constructeurs Android (la vidéo marche, les touchers sont sans effet) :**
  - **Xiaomi / Redmi / POCO :** activez *Débogage USB (Paramètres de sécurité)* dans les Options pour les développeurs.
  - **OPPO / OnePlus / realme :** activez les touchers simulés USB et *Désactiver la surveillance des autorisations* dans les Options pour les développeurs.
  - **vivo / iQOO :** activez *Clics simulés USB* dans les Options pour les développeurs.
  - `skyphone` détecte les erreurs `INJECT_EVENTS` / `SecurityException` et consigne des conseils propres à la marque sans interrompre la session.
- **Écrans `FLAG_SECURE` :** les pages bancaires, de paiement et de mot de passe affichent des images noires par conception d'Android. `skyphone` consigne une indication non bloquante (`--secure-hint false` pour la masquer) ; saisissez vos identifiants manuellement sur le téléphone et la session reprend automatiquement dès la fermeture de la page sécurisée.
- **Microphone macOS :** accordez l'autorisation Microphone à votre terminal / IDE dans *Réglages Système → Confidentialité et sécurité → Microphone*, ou utilisez `--text`.
- **Aucun garde-fou intégré :** Pas de boîte de confirmation, de liste d'autorisation/blocage d'apps ni de limite de débit. Les commandes d'arrêt sont `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop` et MCP `stop_session`.

---

<a id="faq"></a>

## ❓ FAQ

<details>
<summary><strong>Puis-je utiliser skyphone avec ChatGPT Plus ou une clé d'API ?</strong></summary>

Oui — **ChatGPT Plus, Pro et ProMax** fonctionnent tous avec un abonnement payant ChatGPT actif. Le contrôle temps réel appelle le point de terminaison `/realtime/sd` de ChatGPT avec votre connexion ChatGPT (OAuth navigateur ou identifiants Codex CLI importés), et non une clé d'API de la plateforme. Les comptes Free doivent disposer d'un abonnement payant pour les sessions Skydive. Les outils MCP directs (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`) n'utilisent pas Skydive et fonctionnent sans abonnement.

</details>

<details>
<summary><strong>Comment me connecter sur un serveur distant ou dans Codex CLI ?</strong></summary>

Dans Codex (ou sur toute machine disposant de `~/.codex/auth.json`), exécutez `skyphone login --import-codex` — ou `skyphone up`, qui importe automatiquement les identifiants Codex lorsque stdin est non interactif. Sur un hôte SSH/headless, exécutez `skyphone login --manual`, ouvrez l'URL affichée dans n'importe quel navigateur et collez dans le terminal l'adresse redirigée `http://localhost:1455/auth/callback?code=...&state=...` (il est normal que la page ne se charge pas dans le navigateur).

</details>

<details>
<summary><strong>Pourquoi l'écran devient-il noir sur les pages de paiement ou de mot de passe ?</strong></summary>

Ces applications marquent leurs fenêtres avec `FLAG_SECURE` d'Android, ce qui interdit la capture d'écran au niveau de l'OS — `scrcpy` reçoit donc des images noires. Effectuez l'étape sécurisée manuellement sur le téléphone ; `skyphone` maintient la session WebRTC ouverte et reprend dès le retour des images normales.

</details>

<details>
<summary><strong>skyphone demande-t-il confirmation avant d'envoyer des messages ou de faire des achats ?</strong></summary>

Non. `skyphone` est volontairement non bloquant : tout écran qu'ADB peut afficher peut être manipulé par le modèle. Utilisez des instructions bien délimitées, testez d'abord sur un appareil secondaire ou un émulateur, et arrêtez immédiatement les sessions avec `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop` ou MCP `stop_session`.

</details>

---

<a id="contributing"></a>

## 🤝 Contribuer

Les contributions sont les bienvenues — en particulier les retours de compatibilité sur appareils réels, les cas limites de gestes/résolutions et les améliorations des outils MCP. Exécutez les mêmes vérifications que la [CI](../../.github/workflows/ci.yml) avant d'ouvrir une pull request :

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Les ressources de marque se trouvent dans [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (icône d'application en verre dépoli) et [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (modèle monochrome pour barre de menus / favicon).

## 🧩 Autres projets de [@qybaihe](https://github.com/qybaihe)

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — MCP et CLI open source de défense bleue Counter-REA qui protègent vos publications logicielles contre les agents de rétro-ingénierie IA.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — Espace de travail natif bureau et mobile réunissant bots IA, salles de collaboration multi-agents et MCP local soumis à approbation.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — Harnais d'agent de code doté d'un minuscule noyau de jugement.

<a id="license"></a>

## ⚖️ Licence

ChatGPT et Skydive sont des marques déposées d'OpenAI.

Le code propre à Skyphone est sous [licence MIT](../../LICENSE). Les [composants et ressources de tiers](../../LICENSES/README.md) conservent leurs licences d’origine.

Copyright skyphone contributors

## ⭐ Historique des étoiles

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

Communauté de soutien : [LINUX DO](https://linux.do) · [Discussions](https://github.com/qybaihe/skyphone/discussions)

</div>
