# Skyphone full release

Use the same reviewed commit for the Android APK, six desktop files, four CLI archives and documentation. Published tags keep their original workflows. Run this procedure only for the integrated Android release and later versions.

## Acceptance before tagging

- Confirm the version in both Cargo manifests and locks, npm manifest and lock, and Tauri config. Run `python3 -B -m unittest discover -s scripts/release`. The release Gradle init script derives Android versionName from npm and versionCode as major × 10000 + minor × 100 + patch (0.3.0 → 300, 0.3.1 → 301). Use minor and patch below 100. A normal development build keeps its own defaults.
- Review all localized README links, screenshots, platform requirements and both languages in `scripts/release/notes.md`. Check the primary link is the computer one-sentence setup, followed by the standalone Android APK. Confirm Android permission and account instructions against the final build.
- On both Android and desktop, verify that Fastest is restricted to ChatGPT Pro Max and that the usage warning (up to about 10× the default) appears before selection. Confirm both languages in the release notes match the tested behavior.
- Check the approved license declaration against the final LICENSE and required notices in desktop, Android, CLI archives and release notes before tagging.
- Run full CI and a build-only Release workflow on the candidate. Verify desktop preview before login, particle onboarding, sign-in and end-to-end control on OPPO. Test all target installers and CLI archives.
- From a fresh clean checkout of that commit on the signing Mac with JDK 21 and Android SDK 36, set `JAVA_HOME` and `ANDROID_HOME`. Run `scripts/release/android.sh sign` once. It runs both Android unit test variants, builds release, signs locally, verifies the embedded Git commit, certificate, package, version, minimum SDK and flags, then prints SHA-256. Keep that exact APK and digest. Use `scripts/release/android.sh verify` to recheck.
- On a real phone test sideload, coexistence with the debug app, sign-in, voice at startup without overlay permission, accessibility, screen sharing, control, stop, restart and network recovery with the computer disconnected. Check permission denial and recovery. Rebuild and repeat acceptance if the commit changes.

## Distribution notices

Integrate the approved root MIT LICENSE, complete LICENSES tree, Android asset task and Tauri resource mapping before packaging. Keep required third-party NOTICE files under LICENSES. A new required top-level notice or changed resource layout needs a corresponding packager and checker update. Confirm completeness with the license reviewer separately from comparing the shipped bytes.

Run `python3 -B scripts/release/notices.py "relative/path/to/package"` at repository root. Each argument may be a relative glob matching exactly one file. `LICENSE` and `LICENSES/**` are pinned to `text eol=lf` in `.gitattributes`; Windows builders also run `python -B scripts/release/notices.py --restore` after checkout to write the tracked notices directly from `HEAD` blobs before packaging. When the checkout differs from `HEAD` only by CRLF conversion, `notices.py` compares packages against the canonical `HEAD` blob bytes on every OS. The workflow checks CLI archive roots, APK assets and both macOS bundles under skyphone.app/Contents/Resources. For Windows it uses an administrative MSI extraction and 7-Zip extraction of the NSIS installer on the Windows builder, then checks the installed resource layout. Verify both installed applications on clean Windows test machines before release. Missing, changed or duplicate notices must block publication.

## Android login release gates

Starting with v0.3.1, the Android adapter signs in to ChatGPT through the phone browser using the public Codex OAuth client, PKCE S256 and a localhost loopback callback (`android/app-links/README.md`). The earlier HTTPS App Link + SIWC OIDC adapter (`ChatGptOidc`, `.ChatGptCallback`, `ANDROID_PUBLIC_CLIENT_ID` and `ANDROID_PUBLIC_REDIRECT`) was removed; v0.3.0's `UNAPPROVED` login-disabled mode is no longer supported for publication.

`scripts/release/android-login.sha256` pins the SHA-256 of three public ASCII constants read from `ChatGptOAuth.kt` and `SignIn.kt`, separated by one LF:

1. `CLIENT_ID` (`app_EMoamEEZ73f0CkXaXp7hrann`)
2. Loopback redirect (`http://localhost:1455/auth/callback`)
3. App return deep link (`skyphone://auth`)

Run `python3 -B scripts/release/android_login.py fingerprint` to print only the digest. Any provider, client, port, path or deep-link change requires review of `android_login.py`, its tests and the pin. Legacy `ANDROID_PUBLIC_CLIENT_ID`, `ANDROID_PUBLIC_REDIRECT` and `ORG_GRADLE_PROJECT_skyphoneChatGpt*` variables are rejected. Never supply a client secret, credential, token, callback query, cookie or account data.

Run `python3 -B scripts/release/android_login.py build` to inspect the unsigned APK without signing. Signing checks both unsigned and signed output. Publication checks the downloaded signed draft again. SDK command-line tools latest must include apkanalyzer.

Static checks verify `FOREGROUND_SERVICE_SPECIAL_USE`, the `skyphone://auth` browsable intent filter on `MainActivity`, the non-exported `SignInService` (`specialUse` with `PROPERTY_SPECIAL_USE_FGS_SUBTYPE=oauth_loopback_callback`), and the packaged `ChatGptOAuth`, `LoopbackServer`, `TokenStore` / `KeyStoreTokenCipher` (AndroidKeyStore AES-GCM), `SignIn` and `MainActivity` code. They also reject the legacy `.ChatGptCallback` alias, the retired `https://skyphone.dev/oauth/android/callback` App Link and the "当前版本尚未开放登录" disabled switch. Certificate pin, non-debuggable, package/version, minimum/target SDK and exact LF notice-byte checks remain mandatory.

Publication requires `browser_login=true` (`ANDROID_BROWSER_LOGIN=true`), rejects `login_disabled=true` (`ANDROID_LOGIN_DISABLED=true`) and rejects an `UNAPPROVED` or mismatched pin. Static checks and unit tests cannot prove live-device browser consent or realtime session behavior: do not set `domain_verified`, `user_authorized` or `session_verified` unless separately verified on hardware, and describe verification status honestly in release notes.

## Signing Mac

The current identity already exists. Never run `create` again for Skyphone. The public pin in `scripts/release/android-cert.sha256` is independent of the APK digest. Keep the encrypted PKCS12, login Keychain and helper outside the repository. Do not upload them to GitHub.

The private parent is `~/Library/Application Support/Skyphone`. Its `Signing/signer` executable uses the login Keychain item with service `dev.skyphone.android.release` and account `skyphone-release`. It passes the generated password to fixed local tools through a pipe. The helper expects Homebrew OpenJDK 21 and Android SDK build-tools 36.0.0. Run `signer certificate` to inspect public metadata.

For a new identity only, first check for existing stores and Keychain items. With umask 077 create a new private parent and its Signing and Backup directories, compile `scripts/release/Signer.swift` with `xcrun swiftc` to Signing/signer and invoke its `create` command once. Creation refuses an existing key or matching Keychain entry. If interrupted, preserve both and investigate before retrying.

The encrypted backup at `Backup/release.p12` is on the same machine. The owner should secure an off-device copy and an independent protected Keychain recovery path. To test recovery, use `signer restore-test input.apk output.apk` with a fresh output path, then `SIGNED_APK=output.apk scripts/release/android.sh verify` from the same checkout. If the primary is missing, restore the authenticated backup to `Signing/release.p12` with mode 0600 in a 0700 directory and restore login Keychain access. Never overwrite a surviving store. Losing both the password and its recovery path prevents future updates under this identity.

## One publication after approval

1. Recheck the accepted SHA and that no tag or release already occupies the intended version. Create the approved tag once. A tag push builds and tests only. Never move the tag to retry.
2. Create one stable draft using the existing tag with `gh release create "$tag" "$apk" --draft --verify-tag --title "Skyphone $tag" --notes "Pending verification"`. Supply only the accepted signed APK. Obtain the numeric draft ID from the repository releases API with write access. Check the tag, draft status and uploaded APK.
3. Dispatch Release at the existing tag, supplying `draft_id` and `apk_sha256` from the local signing output plus `browser_login=true` to confirm the pinned browser-loopback login gate. This is the publication action. Blank draft ID means builds only. The workflow runs CI, rebuilds unsigned Android and all desktop and CLI targets, verifies the draft APK, checks the exact inventory and uploads the ten remaining packages and SHA256SUMS.txt. It compares every server digest and the tag commit before publishing the draft in one update.
4. If interrupted, inspect draft state before retrying. A partial draft remains private. After review, remove only incomplete run uploads to restore the original APK-only draft. Reuse the same draft and tag. If the final API response was lost, check public state first.
5. Verify all twelve direct downloads and run `shasum -a 256 -c SHA256SUMS.txt`. Check the release notes and README links on GitHub. The notes control download ordering. GitHub controls the separate Assets list.
