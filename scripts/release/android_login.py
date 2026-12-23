"""Browser + loopback ChatGPT OAuth release gate. Only public client metadata is inspected."""
import hashlib
import os
from pathlib import Path
import re
import subprocess
import sys
import xml.etree.ElementTree as ET

import notices

PIN = Path(__file__).with_name("android-login.sha256")
OAUTH_SOURCE = Path("android/app/src/main/java/com/skyphone/overlay/net/ChatGptOAuth.kt")
SIGN_IN_SOURCE = Path("android/app/src/main/java/com/skyphone/overlay/net/SignIn.kt")
LEGACY_ENV = (
    "ANDROID_PUBLIC_CLIENT_ID",
    "ANDROID_PUBLIC_REDIRECT",
    "ORG_GRADLE_PROJECT_skyphoneChatGptClientId",
    "ORG_GRADLE_PROJECT_skyphoneChatGptRedirect",
)
ANDROID = "{http://schemas.android.com/apk/res/android}"
PACKAGE = "com.skyphone.overlay"
LEGACY_CALLBACK = "https://skyphone.dev/oauth/android/callback"
DISABLED_NOTICE = "当前版本尚未开放登录"
ESCAPED_DISABLED_NOTICE = "".join(f"\\u{ord(c):04x}" for c in DISABLED_NOTICE)


def _const(source, name):
    match = re.search(rf'^\s*const val {re.escape(name)}\s*=\s*(.+?)\s*$', source, re.M)
    if not match:
        raise ValueError(f"Missing public OAuth constant {name}")
    return match.group(1)


def _int_const(source, name):
    raw = _const(source, name)
    if not re.fullmatch(r"\d+", raw):
        raise ValueError(f"Invalid integer OAuth constant {name}")
    return int(raw)


def _str_const(source, name):
    raw = _const(source, name)
    match = re.fullmatch(r'"([^"]*)"', raw)
    if not match:
        raise ValueError(f"Invalid string OAuth constant {name}")
    return match.group(1)


def source_registration(oauth_source=OAUTH_SOURCE, sign_in_source=SIGN_IN_SOURCE):
    oauth = Path(oauth_source).read_text(encoding="utf-8")
    sign_in = Path(sign_in_source).read_text(encoding="utf-8")
    client = _str_const(oauth, "CLIENT_ID")
    port = _int_const(oauth, "DEFAULT_PORT")
    path = _str_const(oauth, "CALLBACK_PATH")
    redirect_template = _const(oauth, "DEFAULT_REDIRECT_URI")
    scheme = _str_const(sign_in, "CALLBACK_SCHEME")
    host = _str_const(sign_in, "CALLBACK_HOST")
    if (not re.fullmatch(r"app_[A-Za-z0-9]{16,64}", client)
            or re.search(r"mock|fake|sample|fixture|placeholder|dummy|example|debug|sandbox|test|^sk-", client, re.I)
            or port != 1455 or path != "/auth/callback"
            or redirect_template != '"http://localhost:$DEFAULT_PORT$CALLBACK_PATH"'
            or scheme != "skyphone" or host != "auth"):
        raise ValueError("Missing or invalid public Android browser OAuth registration")
    return client, f"http://localhost:{port}{path}", f"{scheme}://{host}"


def fingerprint(triple):
    return hashlib.sha256("\n".join(triple).encode("ascii")).hexdigest()


def configured():
    for key in LEGACY_ENV:
        if os.getenv(key, ""):
            raise ValueError(f"Legacy App-Link variable {key} is forbidden for browser-loopback login")
    triple = source_registration()
    if PIN.read_text(encoding="utf-8").strip() != fingerprint(triple):
        raise ValueError("Android browser OAuth registration does not match the reviewed pin")
    return triple


def _has_disabled_switch(code):
    return (DISABLED_NOTICE in code or ESCAPED_DISABLED_NOTICE in code
            or LEGACY_CALLBACK in code or "ChatGptOidc" in code
            or "DomainVerificationManager" in code)


def _has_special_use(value):
    if not value:
        return False
    if value.startswith(("0x", "0X")) or value.isdecimal():
        return bool(int(value, 0) & 0x40000000)
    return "specialUse" in value.split("|")


def check_manifest(xml, triple):
    scheme, host = triple[2].split("://", 1)
    root = ET.fromstring(xml)
    app = root.find("application")

    def require(ok):
        if not ok:
            raise ValueError("Missing, disabled or incorrect Android browser OAuth manifest")

    require(app is not None and app.get(ANDROID + "enabled", "true") == "true")
    permissions = {p.get(ANDROID + "name") for p in root.findall("uses-permission")}
    require("android.permission.FOREGROUND_SERVICE_SPECIAL_USE" in permissions)
    main = PACKAGE + ".MainActivity"
    activities = [a for a in app.findall("activity")
                  if a.get(ANDROID + "name") == main and a.get(ANDROID + "enabled", "true") == "true"
                  and a.get(ANDROID + "exported") == "true"]
    require(len(activities) == 1)
    callback_filters = []
    for intent in activities[0].findall("intent-filter"):
        if [a.get(ANDROID + "name") for a in intent.findall("action")] != ["android.intent.action.VIEW"]:
            continue
        if {c.get(ANDROID + "name") for c in intent.findall("category")} != {
                "android.intent.category.DEFAULT", "android.intent.category.BROWSABLE"}:
            continue
        if [d.attrib for d in intent.findall("data")] == [{ANDROID + "scheme": scheme, ANDROID + "host": host}]:
            callback_filters.append(intent)
    require(len(callback_filters) == 1)
    for alias in app.findall("activity-alias"):
        require(alias.get(ANDROID + "name") != PACKAGE + ".ChatGptCallback")
    for data in app.iter("data"):
        require(not (data.get(ANDROID + "scheme") == "https"
                     and data.get(ANDROID + "host") == "skyphone.dev"
                     and data.get(ANDROID + "path") == "/oauth/android/callback"))
    services = [s for s in app.findall("service")
                if s.get(ANDROID + "name") == PACKAGE + ".service.SignInService"]
    require(len(services) == 1)
    service = services[0]
    require(service.get(ANDROID + "enabled", "true") == "true")
    require(service.get(ANDROID + "exported", "false") == "false")
    require(_has_special_use(service.get(ANDROID + "foregroundServiceType") or ""))
    props = {p.get(ANDROID + "name"): p.get(ANDROID + "value") for p in service.findall("property")}
    require(props.get("android.app.PROPERTY_SPECIAL_USE_FGS_SUBTYPE") == "oauth_loopback_callback")


def _literals(code):
    return re.findall(r'^\s*const-string(?:/jumbo)? \w+, "([^"]*)"', code, re.M)


def check_code(classes, triple):
    expected = {"oauth", "loopback", "store", "cipher", "service", "sign_in", "main"}
    if set(classes) != expected or any(not body for body in classes.values()):
        raise ValueError("Missing Android browser OAuth classes in APK")
    if any(_has_disabled_switch(body) for body in classes.values()):
        raise ValueError("APK contains a disabled or legacy App-Link sign-in switch")

    oauth = classes["oauth"]
    oauth_literals = _literals(oauth)
    if (not all(value in oauth_literals for value in (
            triple[0], triple[1], "https://auth.openai.com/oauth/authorize",
            "https://auth.openai.com/oauth/token", "S256", "SHA-256", "codex_cli_rs"))
            or "ChatGptOAuth;->exchangeCode(" not in oauth
            or "ChatGptOAuth;->refresh(" not in oauth):
        raise ValueError("APK ChatGptOAuth public client or PKCE constants mismatch")
    loopback_literals = _literals(classes["loopback"])
    if (f"{triple[2]}/done" not in loopback_literals
            or "ServerSocket;-><init>" not in classes["loopback"]
            or "ChatGptOAuth;->parseCallbackQuery(" not in classes["loopback"]):
        raise ValueError("APK LoopbackServer callback or deep link missing")
    cipher_literals = _literals(classes["cipher"])
    if "AndroidKeyStore" not in cipher_literals or "AES/GCM/NoPadding" not in cipher_literals:
        raise ValueError("APK AndroidKeyStore token encryption missing")
    store_literals = _literals(classes["store"])
    if ("skyphone.chatgpt.vault" not in store_literals
            or f"{triple[0]}|{triple[1]}" not in store_literals
            or "KeyStoreTokenCipher;-><init>" not in classes["store"]):
        raise ValueError("APK TokenStore missing")
    if not all(marker in classes["service"] for marker in (
            "startForeground(", "0x40000000", "ContextCompat;->startForegroundService(")):
        raise ValueError("APK SignInService specialUse foreground handling missing")
    sign_in = classes["sign_in"]
    if not all(marker in sign_in for marker in (
            "SignInService$Companion;->start(", "LoopbackServer;-><init>", "LoopbackServer;->start()",
            "ChatGptOAuth;->newAttempt", "ChatGptOAuth;->buildAuthorizeUrl",
            "ChatGptOAuth;->exchangeCode", "TokenStore$Companion;->create(",
            "CustomTabsIntent;->launchUrl(")):
        raise ValueError("APK SignIn browser OAuth flow missing")
    main = classes["main"]
    if not re.search(r"SignIn;->start(?:\$default)?\(", main) or "SignIn$Companion;->isAuthReturn(" not in main:
        raise ValueError("APK MainActivity sign-in entry points missing")


def inspect(apk, triple):
    tool = Path(os.environ["ANDROID_HOME"]) / "cmdline-tools/latest/bin/apkanalyzer"

    def read(*args):
        return subprocess.check_output([tool, *args, apk], text=True, stderr=subprocess.PIPE)

    def dex(*names):
        return "\n".join(read("dex", "code", "--class", PACKAGE + "." + name) for name in names)

    notices.verify(Path(apk))
    check_manifest(read("manifest", "print"), triple)
    check_code({
        "oauth": dex("net.ChatGptOAuth"),
        "loopback": dex("net.LoopbackServer"),
        "store": dex("net.TokenStore", "net.TokenStore$Companion"),
        "cipher": dex("net.KeyStoreTokenCipher"),
        "service": dex("service.SignInService", "service.SignInService$Companion"),
        "sign_in": dex("net.SignIn", "net.SignIn$beginExchange$2$result$1"),
        "main": dex("MainActivity"),
    }, triple)


def main():
    if sys.argv[1:] == ["fingerprint"]:
        print(fingerprint(source_registration()))
        return
    triple = configured()
    if sys.argv[1:] == ["build"]:
        subprocess.run(["scripts/release/android.sh", "build"], check=True)
        inspect("android/app/build/outputs/apk/release/app-release-unsigned.apk", triple)
    elif len(sys.argv) == 3 and sys.argv[1] == "verify":
        inspect(sys.argv[2], triple)
    else:
        raise ValueError("Expected build, verify or fingerprint")


if __name__ == "__main__":
    try:
        main()
    except ValueError as error:
        sys.exit(str(error))
    except (OSError, subprocess.CalledProcessError, ET.ParseError):
        sys.exit("Android login build or APK inspection failed")
