"""Run python3 docs/readme/test_check.py with markdown-it-py and Pillow installed."""
import hashlib
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

from PIL import Image

import check


class ReleaseCheck(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.assets = self.root / "release"
        self.assets.mkdir()
        self.packages = check.inventory("0.3.1")
        manifest = []
        for name in self.packages:
            data = name.encode()
            (self.assets / name).write_bytes(data)
            manifest.append(f"{hashlib.sha256(data).hexdigest()}  {name}\n")
        self.sums = self.assets / check.SUMS
        self.sums.write_text("".join(manifest))

        docs = self.root / "docs/readme"
        docs.mkdir(parents=True)
        self.script = docs / "check.py"
        shutil.copyfile(check.__file__, self.script)
        pictures = self.root / "docs/assets"
        pictures.mkdir()
        (pictures / "logo.svg").write_text('<svg xmlns="http://www.w3.org/2000/svg"/>')
        for i in range(4):
            Image.new("RGB", (2, 2), (i, 0, 0)).save(pictures / f"{['android', 'desktop'][i // 2]}-{i}.png")
        self.page = self.root / "README.md"
        pages = [self.page, *(docs / f"README_{lang}.md" for lang in "de es fr ja ko ru zh".split())]
        self.base = f"{check.REPO}/releases/download/v0.3.1/"
        for page in pages:
            prefix = "" if page == self.page else "../../"
            lines = [f"[lang]({prefix}{other.relative_to(self.root)})" for other in pages if page != other]
            lines += [f'[link]({url})' for url in ("https://skyphone.dev", "https://linux.do",
                                                   check.REPO + "/discussions")]
            lines += ['[setup](#one-sentence-setup) · [android](#android)']
            lines += [f'<a id="{key}"></a>' for key in ("one-sentence-setup", "android", "desktop-app", "downloads", "quick-start")]
            lines += [f"![image]({prefix}{img.relative_to(self.root)})" for img in pictures.iterdir()]
            lines += [f"[file]({self.base}{name})" for name in [*self.packages, check.SUMS]]
            page.write_text("\n\n".join(lines))

    def run_check(self, expected=None):
        result = subprocess.run([sys.executable, self.script, "0.3.1", "--released", "--assets",
                                 self.assets], capture_output=True, text=True)
        if expected:
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(expected, result.stderr)
        else:
            self.assertEqual(result.returncode, 0, result.stderr)

    def test_complete(self):
        self.run_check()

    def test_missing_and_wrong_version(self):
        apk = self.assets / self.packages[0]
        apk.rename(apk.with_name(apk.name.replace("0.3.1", "0.2.0")))
        self.run_check("0.2.0")
        self.sums.unlink()
        self.run_check("SHA256SUMS.txt")

    def test_bad_manifest(self):
        lines = self.sums.read_text().splitlines(True)
        for bad in (lines[:-1], lines + lines[:1], lines[::-1]):
            self.sums.write_text("".join(bad))
            self.run_check("does not match")

    def test_modified_payload(self):
        (self.assets / self.packages[2]).write_bytes(b"changed")
        self.run_check("does not match")

    def test_duplicate_and_hidden_links(self):
        body = self.page.read_text()
        apk = f"[file]({self.base}{self.packages[0]})"
        self.page.write_text(body + "\n\n" + apk)
        self.run_check("extra Counter")
        self.page.write_text(body.replace(apk, f"`{apk}`"))
        self.run_check("missing Counter")
        self.page.write_text(body.replace(self.base, self.base.replace("0.3.1", "0.2.0")))
        self.run_check("missing Counter")

    def test_missing_desktop(self):
        self.page.write_text(self.page.read_text().replace("desktop-2.png", "android-0.png"))
        self.run_check("expected two distinct desktop")

    def test_desktop_first_order(self):
        body = self.page.read_text()
        self.page.write_text(body.replace('<a id="one-sentence-setup"></a>\n\n<a id="android"></a>',
                                          '<a id="android"></a>\n\n<a id="one-sentence-setup"></a>'))
        self.run_check("section order")
        self.page.write_text(body.replace('<a id="one-sentence-setup"></a>', ""))
        self.run_check("section missing")
        self.page.write_text(body.replace('[setup](#one-sentence-setup) · [android](#android)',
                                          '[android](#android) · [setup](#one-sentence-setup)'))
        self.run_check("desktop-first primary link")

    def test_offline_direct_and_index_links(self):
        body = self.page.read_text()
        tag = f"[release]({check.REPO}/releases/tag/v0.3.1)"
        self.page.write_text(body + "\n\n" + tag)
        direct = subprocess.run([sys.executable, self.script, "0.3.1"], capture_output=True, text=True)
        self.assertNotEqual(direct.returncode, 0)  # other locales still lack the tag link
        for other in (self.root / "docs/readme").glob("README_*.md"):
            other.write_text(other.read_text() + "\n\n" + tag)
        direct = subprocess.run([sys.executable, self.script, "0.3.1"], capture_output=True, text=True)
        self.assertEqual(direct.returncode, 0, direct.stderr)

        for page in [self.page, *(self.root / "docs/readme").glob("README_*.md")]:
            lines = [line for line in page.read_text().splitlines()
                     if not line.startswith("[file](") and line != tag]
            lines += [f"[releases]({check.REPO}/releases)",
                      *(f"`{name}`" for name in [*self.packages, check.SUMS])]
            page.write_text("\n\n".join(lines))
        preview = subprocess.run([sys.executable, self.script, "0.3.1"], capture_output=True, text=True)
        self.assertEqual(preview.returncode, 0, preview.stderr)

    def test_picture_color_scheme_sources(self):
        pictures = self.root / "docs/assets"
        dark = pictures / "desktop-guide-dark.png"
        Image.new("RGB", (2, 2)).save(dark)
        Image.new("RGB", (2, 2)).save(pictures / "desktop-guide-light.png")
        pages = [self.page, *(self.root / "docs/readme").glob("README_*.md")]
        for page in pages:
            prefix = "docs/assets/" if page == self.page else "../assets/"
            block = (
                "<details>\n<summary>Demo</summary>\n\n"
                "<picture>\n"
                f'  <source media="(prefers-color-scheme: dark)" srcset="{prefix}desktop-guide-dark.png" />\n'
                f'  <source media="(prefers-color-scheme: light)" srcset="{prefix}desktop-guide-light.png" />\n'
                f'  <img src="{prefix}desktop-guide-light.png" alt="Guide" width="880" height="597" loading="lazy" decoding="async" />\n'
                "</picture>\n"
                "</details>"
            )
            page.write_text(page.read_text() + "\n\n" + block)
        self.run_check()
        dark.unlink()
        self.run_check("missing or empty")

    def test_invalid_picture(self):
        picture = self.root / "docs/assets/android-0.png"
        picture.write_bytes(b"broken")
        self.run_check("cannot identify image")
        picture.unlink()
        self.run_check("missing or empty")


if __name__ == "__main__":
    unittest.main()
