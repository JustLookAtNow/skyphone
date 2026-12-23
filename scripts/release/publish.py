"""Promote one existing APK-only draft. Never create tags or overwrite assets."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

from android_login import PIN, fingerprint, source_registration
from prepare import prepare, version


def check_acceptance():
    if os.environ.get("ANDROID_BROWSER_LOGIN") != "true":
        raise ValueError("Android browser login publication requires explicit ANDROID_BROWSER_LOGIN=true")
    if os.environ.get("ANDROID_LOGIN_DISABLED", "false") != "false":
        raise ValueError("Enabled Android browser login forbids ANDROID_LOGIN_DISABLED")
    if PIN.read_text(encoding="utf-8").strip() != fingerprint(source_registration()):
        raise ValueError("Android browser OAuth registration does not match the reviewed pin")
    for gate in ("DOMAIN_VERIFIED", "USER_AUTHORIZED", "SESSION_VERIFIED"):
        if os.environ.get(gate, "false") != "false":
            raise ValueError(f"Cannot claim unverified device acceptance gate {gate}")


def api(path, *args):
    return subprocess.check_output(["gh", "api", path, *args])


def check_draft(data, tag, expected):
    if not data["draft"] or data["tag_name"] != tag or data["prerelease"]:
        raise ValueError("Expected an unpublished stable release for this tag")
    assets = data["assets"]
    actual = {a["name"]: a["digest"] for a in assets if a["state"] == "uploaded"}
    if len(assets) != len(expected) or actual != expected:
        raise ValueError("Unexpected or incomplete draft, or SHA-256 mismatch")


def check_target(repo, tag, sha, draft):
    # Include unpublished drafts visible to the write token, across all pages.
    ids = api(f"repos/{repo}/releases?per_page=100", "--paginate", "--jq",
              f".[] | select(.tag_name == {json.dumps(tag)}) | .id")
    if ids.decode().split() != [draft]:
        raise ValueError("Expected exactly one release for this tag and draft ID")
    ref = json.loads(api(f"repos/{repo}/git/ref/tags/{tag}"))["object"]
    if ref["type"] == "tag":
        ref = json.loads(api(f"repos/{repo}/git/tags/{ref['sha']}"))["object"]
    if ref.get("type") != "commit" or ref.get("sha") != sha:
        raise ValueError("Tag does not resolve to the workflow commit")


def publish():
    check_acceptance()
    repo, tag, sha = (os.environ["GITHUB_" + k] for k in ("REPOSITORY", "REF_NAME", "SHA"))
    draft, digest = os.environ["DRAFT_ID"], os.environ["APK_SHA256"]
    if tag != "v" + version() or not draft.isdecimal() or not re.fullmatch("[a-f0-9]{64}", digest):
        raise ValueError("Invalid tag, draft ID or APK digest")
    base = f"repos/{repo}/releases"
    endpoint = f"{base}/{draft}"
    raw, out = Path("release-raw"), Path("release-assets")
    apk = raw / f"skyphone-{tag}-android.apk"
    check_target(repo, tag, sha, draft)
    data = json.loads(api(endpoint))
    check_draft(data, tag, {apk.name: "sha256:" + digest})
    asset = data["assets"][0]["id"]
    with apk.open("xb") as file:
        file.write(api(f"{base}/assets/{asset}", "-H", "Accept: application/octet-stream"))
    if hashlib.sha256(apk.read_bytes()).hexdigest() != digest:
        raise ValueError("Downloaded APK differs from local build")
    subprocess.run(["scripts/release/android.sh", "verify"], check=True,
                   env={**os.environ, "SIGNED_APK": str(apk)})
    notes = prepare(raw, out, repo, tag)
    expected = {}
    for path in sorted(out.iterdir()):
        expected[path.name] = "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()
        if path.name != apk.name:
            api(f"https://uploads.github.com/{endpoint}/assets?name={path.name}",
                "-X", "POST", "-H", "Content-Type: application/octet-stream", "--input", str(path))
    check_draft(json.loads(api(endpoint)), tag, expected)
    check_target(repo, tag, sha, draft)
    api(endpoint, "-X", "PATCH", "-f", f"name=Skyphone {tag}", "-f", f"body={notes}",
        "-F", "draft=false")


if __name__ == "__main__":
    publish()
