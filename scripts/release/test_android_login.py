import os
from pathlib import Path
import tempfile
from unittest import TestCase
from unittest.mock import patch

import android_login as login


TRIPLE = ("app_EMoamEEZ73f0CkXaXp7hrann", "http://localhost:1455/auth/callback", "skyphone://auth")
MANIFEST = """<manifest xmlns:android="http://schemas.android.com/apk/res/android">
<uses-permission android:name="android.permission.FOREGROUND_SERVICE_SPECIAL_USE"/>
<application>
  <activity android:name="com.skyphone.overlay.MainActivity" android:exported="true">
    <intent-filter>
      <action android:name="android.intent.action.MAIN"/>
      <category android:name="android.intent.category.LAUNCHER"/>
    </intent-filter>
    <intent-filter>
      <action android:name="android.intent.action.VIEW"/>
      <category android:name="android.intent.category.DEFAULT"/>
      <category android:name="android.intent.category.BROWSABLE"/>
      <data android:scheme="skyphone" android:host="auth"/>
    </intent-filter>
  </activity>
  <service android:name="com.skyphone.overlay.service.SignInService"
      android:exported="false" android:foregroundServiceType="0x40000000">
    <property android:name="android.app.PROPERTY_SPECIAL_USE_FGS_SUBTYPE"
        android:value="oauth_loopback_callback"/>
  </service>
</application></manifest>"""


def sample_classes():
    return {
        "oauth": f'''const-string v1, "{TRIPLE[0]}"
    const-string v2, "{TRIPLE[1]}"
    const-string v3, "https://auth.openai.com/oauth/authorize"
    const-string v4, "https://auth.openai.com/oauth/token"
    const-string v5, "S256"
    const-string v6, "SHA-256"
    const-string v7, "codex_cli_rs"
    ChatGptOAuth;->exchangeCode(
    ChatGptOAuth;->refresh(''',
        "loopback": f'''const-string v1, "{TRIPLE[2]}/done"
    ServerSocket;-><init>
    ChatGptOAuth;->parseCallbackQuery(''',
        "store": f'''const-string v1, "skyphone.chatgpt.vault"
    const-string v2, "{TRIPLE[0]}|{TRIPLE[1]}"
    KeyStoreTokenCipher;-><init>''',
        "cipher": '''const-string v1, "AndroidKeyStore"
    const-string v2, "AES/GCM/NoPadding"''',
        "service": '''const/high16 p1, 0x40000000
    SignInService;->startForeground(
    ContextCompat;->startForegroundService(''',
        "sign_in": '''SignInService$Companion;->start(
    LoopbackServer;-><init>
    LoopbackServer;->start()
    ChatGptOAuth;->newAttempt$default(
    ChatGptOAuth;->buildAuthorizeUrl$default(
    ChatGptOAuth;->exchangeCode$default(
    TokenStore$Companion;->create(
    CustomTabsIntent;->launchUrl(''',
        "main": "SignIn;->start$default( SignIn$Companion;->isAuthReturn(",
    }


class AndroidLoginTest(TestCase):
    def test_source_registration_and_pin(self):
        self.assertEqual(login.source_registration(), TRIPLE)
        with patch.dict(os.environ, {}, clear=True), patch.object(login, "PIN") as pin:
            pin.read_text.return_value = login.fingerprint(TRIPLE)
            self.assertEqual(login.configured(), TRIPLE)
            for bad_pin in ("UNAPPROVED", login.fingerprint(("other", TRIPLE[1], TRIPLE[2])), ""):
                pin.read_text.return_value = bad_pin
                with self.assertRaises(ValueError):
                    login.configured()
            for key in login.LEGACY_ENV:
                pin.read_text.return_value = login.fingerprint(TRIPLE)
                with patch.dict(os.environ, {key: "legacy"}):
                    with self.assertRaises(ValueError):
                        login.configured()

    def test_invalid_source_constants(self):
        oauth = Path(login.OAUTH_SOURCE).read_text(encoding="utf-8")
        sign_in = Path(login.SIGN_IN_SOURCE).read_text(encoding="utf-8")
        mutations = [
            (oauth.replace(TRIPLE[0], "mock_client"), sign_in),
            (oauth.replace(TRIPLE[0], "sk-secret"), sign_in),
            (oauth.replace("DEFAULT_PORT = 1455", "DEFAULT_PORT = 8080"), sign_in),
            (oauth.replace('"/auth/callback"', '"/other"'), sign_in),
            (oauth.replace('"http://localhost:$DEFAULT_PORT$CALLBACK_PATH"', '"https://skyphone.dev/cb"'), sign_in),
            (oauth, sign_in.replace('CALLBACK_SCHEME = "skyphone"', 'CALLBACK_SCHEME = "https"')),
            (oauth, sign_in.replace('CALLBACK_HOST = "auth"', 'CALLBACK_HOST = "other"')),
        ]
        with tempfile.TemporaryDirectory() as tmp:
            for index, (bad_oauth, bad_sign_in) in enumerate(mutations):
                with self.subTest(index=index), self.assertRaises(ValueError):
                    first, second = Path(tmp) / "oauth.kt", Path(tmp) / "signin.kt"
                    first.write_text(bad_oauth, encoding="utf-8")
                    second.write_text(bad_sign_in, encoding="utf-8")
                    login.source_registration(first, second)

    def test_manifest(self):
        login.check_manifest(MANIFEST, TRIPLE)
        login.check_manifest(MANIFEST.replace("0x40000000", "specialUse"), TRIPLE)
        bad_manifests = [
            MANIFEST.replace("FOREGROUND_SERVICE_SPECIAL_USE", "INTERNET"),
            MANIFEST.replace('android:exported="true"', 'android:exported="false"', 1),
            MANIFEST.replace('android:scheme="skyphone"', 'android:scheme="other"'),
            MANIFEST.replace('android:host="auth"', 'android:host="other"'),
            MANIFEST.replace("BROWSABLE", "LAUNCHER"),
            MANIFEST.replace("0x40000000", "0xa0"),
            MANIFEST.replace("oauth_loopback_callback", "other"),
            MANIFEST.replace('android:name="com.skyphone.overlay.service.SignInService"\n      android:exported="false"',
                             'android:name="com.skyphone.overlay.service.SignInService"\n      android:exported="true"'),
            MANIFEST.replace("</application>", '<activity-alias android:name="com.skyphone.overlay.ChatGptCallback"/></application>'),
            MANIFEST.replace('<data android:scheme="skyphone" android:host="auth"/>',
                             '<data android:scheme="skyphone" android:host="auth"/><data android:scheme="https" android:host="skyphone.dev" android:path="/oauth/android/callback"/>'),
        ]
        for bad in bad_manifests:
            with self.subTest(bad=bad[:80]), self.assertRaises(ValueError):
                login.check_manifest(bad, TRIPLE)

    def test_implementation(self):
        login.check_code(sample_classes(), TRIPLE)

    def test_disabled_and_legacy_switches_rejected(self):
        escaped = "".join(f"\\u{ord(c):04x}" for c in login.DISABLED_NOTICE)
        for payload in (login.DISABLED_NOTICE, escaped, login.LEGACY_CALLBACK, "ChatGptOidc", "DomainVerificationManager"):
            for name in sample_classes():
                with self.subTest(payload=payload[:16], cls=name), self.assertRaises(ValueError):
                    classes = sample_classes()
                    classes[name] += f'\n    const-string v9, "{payload}"'
                    login.check_code(classes, TRIPLE)

    def test_missing_components_rejected(self):
        classes = sample_classes()
        missing = dict(classes)
        del missing["cipher"]
        with self.assertRaises(ValueError):
            login.check_code(missing, TRIPLE)
        mutations = [
            ("oauth", TRIPLE[0], "other"),
            ("oauth", TRIPLE[1], "http://localhost:9999/auth/callback"),
            ("oauth", "S256", "plain"),
            ("oauth", "SHA-256", "MD5"),
            ("oauth", "ChatGptOAuth;->exchangeCode(", "stub"),
            ("loopback", f"{TRIPLE[2]}/done", "other://done"),
            ("loopback", "ServerSocket;-><init>", "stub"),
            ("cipher", "AndroidKeyStore", "other"),
            ("cipher", "AES/GCM/NoPadding", "plain"),
            ("store", "skyphone.chatgpt.vault", "other"),
            ("store", f"{TRIPLE[0]}|{TRIPLE[1]}", "other"),
            ("store", "KeyStoreTokenCipher;-><init>", "stub"),
            ("service", "0x40000000", "0x0"),
            ("service", "startForeground(", "stub"),
            ("sign_in", "LoopbackServer;-><init>", "stub"),
            ("sign_in", "ChatGptOAuth;->buildAuthorizeUrl", "stub"),
            ("sign_in", "ChatGptOAuth;->exchangeCode", "stub"),
            ("sign_in", "TokenStore$Companion;->create(", "stub"),
            ("main", "SignIn;->start$default(", "stub"),
            ("main", "SignIn$Companion;->isAuthReturn(", "stub"),
        ]
        for name, old, new in mutations:
            with self.subTest(cls=name, marker=old), self.assertRaises(ValueError):
                changed = sample_classes()
                changed[name] = changed[name].replace(old, new)
                login.check_code(changed, TRIPLE)
