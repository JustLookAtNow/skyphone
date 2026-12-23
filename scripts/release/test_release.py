import hashlib
import json
import os
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest.mock import patch

from android_login import fingerprint, source_registration
from prepare import inventory, version
from publish import publish


class ReleaseTest(unittest.TestCase):
    def setUp(self):
        self.version = version()
        self.tag = "v" + self.version
        self.sha = "a" * 40
        self.apk, *others = inventory(self.version)
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path.cwd()
        for name in ("app/package.json", "app/src-tauri/tauri.conf.json", "Cargo.toml",
                     "app/src-tauri/Cargo.toml", "scripts/release/notes.md",
                     "scripts/release/android-cert.sha256",
                     "android/app/src/main/java/com/skyphone/overlay/net/ChatGptOAuth.kt",
                     "android/app/src/main/java/com/skyphone/overlay/net/SignIn.kt"):
            dest = Path(tmp.name) / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(name, dest)
        os.chdir(tmp.name)
        self.addCleanup(os.chdir, root)
        self.pin = Path(tmp.name) / "android-login.sha256"
        self.pin.write_text(fingerprint(source_registration()) + "\n")
        pin_patch = patch("publish.PIN", self.pin)
        pin_patch.start()
        self.addCleanup(pin_patch.stop)
        self.raw = Path("release-raw")
        self.raw.mkdir()
        for name in others:
            (self.raw / name).write_bytes(name.encode())
        self.assets = [self.asset(self.apk)]
        self.public = False
        self.matches = b"123\n"
        self.annotated = False
        self.env = dict(ANDROID_BROWSER_LOGIN="true",
                        GITHUB_REPOSITORY="owner/project", GITHUB_REF_NAME=self.tag,
                        GITHUB_SHA=self.sha, DRAFT_ID="123", APK_SHA256=self.assets[0]["digest"][7:])

    def asset(self, name):
        content = name.encode() if name == self.apk else (Path("release-assets") / name).read_bytes()
        return dict(name=name, id=1234, state="uploaded",
                    digest="sha256:" + hashlib.sha256(content).hexdigest())

    def api(self, path, *args):
        if "PATCH" in args:
            self.assertIn("draft=false", args)
            notes = next(a for a in args if a.startswith("body="))
            self.assertEqual(len(self.assets), 12)
            base = f"https://github.com/owner/project/releases/download/{self.tag}/"
            self.assertIn(base + self.apk, notes)
            self.assertIn("One-Sentence Setup", notes.splitlines()[0])
            self.assertLess(notes.index("One-Sentence Setup"), notes.index(base + self.apk))
            for asset in self.assets:
                self.assertIn(base + asset["name"], notes)
            self.public = True
        elif "/releases?" in path:
            self.assertIn("--paginate", args)
            return self.matches
        elif "/git/ref/tags/" in path and self.annotated:
            return json.dumps({"object": dict(type="tag", sha="c" * 40)})
        elif "/git/" in path:
            return json.dumps({"object": dict(type="commit", sha=self.sha)})
        elif "uploads.github.com" in path:
            self.assets.append(self.asset(path.split("=")[-1]))
        elif "/assets/" in path:
            return self.apk.encode()
        else:
            return json.dumps(dict(assets=self.assets, draft=not self.public, tag_name=self.tag, prerelease=False))

    def simulate(self):
        with patch.dict(os.environ, self.env, clear=True), patch("publish.api", self.api), \
                patch("publish.subprocess.run") as verify:
            publish()
            verify.assert_called_once()

    def must_stop(self):
        with self.assertRaises(ValueError):
            self.simulate()
        self.assertFalse(self.public)

    def test_complete(self):
        self.simulate()
        self.assertTrue(self.public)
        manifest = Path("release-assets/SHA256SUMS.txt").read_text().splitlines()
        self.assertEqual(len(manifest), 11)
        for line in manifest:
            digest, name = line.split("  ")
            self.assertEqual(digest, hashlib.sha256(name.encode()).hexdigest())

    def test_moved_tag(self):
        self.sha = "b" * 40
        self.must_stop()

    def test_annotated_tag(self):
        self.annotated = True
        self.simulate()
        self.assertTrue(self.public)

    def test_partial_retry(self):
        self.assets.append(dict(self.assets[0], name="stale.zip"))
        self.must_stop()
        self.assertEqual(len(self.assets), 2)

    def test_duplicate_release(self):
        self.matches = b"123\n456\n"
        self.must_stop()
        self.assertEqual(len(self.assets), 1)

    def test_replay_after_publication(self):
        self.public = True
        with self.assertRaises(ValueError):
            self.simulate()
        self.assertEqual(len(self.assets), 1)

    def test_tag_changed_during_upload(self):
        def move_tag(*args, **kwargs):
            self.sha = "b" * 40
            return original(*args, **kwargs)
        original = self.asset
        self.asset = move_tag
        self.must_stop()
        self.assertEqual(len(self.assets), 12)

    def test_browser_login_confirmation_required(self):
        for value in (None, "false"):
            with self.subTest(value=value):
                if value is None:
                    self.env.pop("ANDROID_BROWSER_LOGIN", None)
                else:
                    self.env["ANDROID_BROWSER_LOGIN"] = value
                self.must_stop()
                self.assertEqual(len(self.assets), 1)

    def test_unverified_device_gates_forbidden(self):
        for gate in ("DOMAIN_VERIFIED", "USER_AUTHORIZED", "SESSION_VERIFIED"):
            with self.subTest(gate=gate):
                self.env[gate] = "true"
                self.must_stop()
                self.env[gate] = "false"
                self.assertEqual(len(self.assets), 1)

    def test_unapproved_or_mismatched_pin_stops(self):
        for bad_pin in ("UNAPPROVED\n", "0" * 64 + "\n"):
            with self.subTest(pin=bad_pin.strip()):
                self.pin.write_text(bad_pin)
                self.must_stop()
                self.assertEqual(len(self.assets), 1)

    def test_enabled_login_forbids_disabled_flag(self):
        self.env["ANDROID_LOGIN_DISABLED"] = "true"
        self.must_stop()

    def test_wrong_digest(self):
        self.env["APK_SHA256"] = "0" * 64
        self.must_stop()

    def test_duplicate(self):
        nested = self.raw / "extra"
        nested.mkdir()
        shutil.copy(next(self.raw.glob("*.zip")), nested)
        self.must_stop()

    def test_missing(self):
        next(self.raw.glob("*.zip")).unlink()
        self.must_stop()

    def test_wrong_tag(self):
        self.env["GITHUB_REF_NAME"] = "v9.9.9"
        self.must_stop()

    def test_corrupt_upload(self):
        original = self.asset
        self.asset = lambda name: dict(original(name), digest="sha256:bad")
        self.must_stop()

    def test_failed_upload(self):
        with patch.object(self, "asset", side_effect=OSError), self.assertRaises(OSError):
            self.simulate()
        self.assertFalse(self.public)


class PrereleaseWorkflowTest(unittest.TestCase):
    def test_prerelease_workflow_is_read_only_and_never_publishes(self):
        root = Path(__file__).resolve().parents[2]
        workflow = (root / ".github/workflows/prerelease-verify.yml").read_text(encoding="utf-8")
        self.assertIn("workflow_dispatch:", workflow)
        self.assertIn("push:\n    branches:\n      - tmp/prerelease-verify-b77285b\n", workflow)
        self.assertEqual(workflow.count("persist-credentials: false"), 2)
        self.assertIn("runs-on: ubuntu-latest", workflow)
        self.assertIn("runs-on: windows-latest", workflow)
        self.assertNotIn("self-hosted", workflow)
        for forbidden in ("tags:", "pull_request", "pull_request_target", "secrets.",
                          "contents: write", "packages: write", "id-token: write",
                          "gh release", "gh pr", "git push", "android.sh sign",
                          "android_login.py build", "publish.py", "prepare.py",
                          "actions/deploy-pages"):
            self.assertNotIn(forbidden, workflow)
        self.assertIn("contents: read", workflow)
        for required in ("--locked", "scripts/release/notices.py", "scripts/release/archive.sh",
                         "skyphone.exe\" --version", "skyphone.exe\" --help",
                         "--version)", "--help >/dev/null", "msiexec.exe", "7z x"):
            self.assertIn(required, workflow)


class AndroidTest(unittest.TestCase):
    def test_wrong_source_stops_before_signature_check(self):
        import subprocess
        from zipfile import ZipFile
        with tempfile.TemporaryDirectory() as tmp:
            apk = Path(tmp) / "wrong.apk"
            with ZipFile(apk, "w") as archive:
                archive.writestr("assets/skyphone-commit", "0" * 40)
            result = subprocess.run(
                ["scripts/release/android.sh", "verify"], capture_output=True, text=True,
                env={**os.environ, "ANDROID_HOME": tmp, "SIGNED_APK": str(apk)})
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("APK commit mismatch", result.stderr)
