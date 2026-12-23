"""Offline README checks. Run from any directory.

python3 docs/readme/check.py 0.3.1
python3 docs/readme/check.py 0.3.1 --released --assets release-assets

Use a fresh directory containing only the files downloaded from the release
to check publication completeness. A staging directory checks staging only.
Install markdown-it-py for --released and Pillow for raster screenshots.
"""
import argparse
from collections import Counter
import hashlib
from html.parser import HTMLParser
from pathlib import Path
import re
import sys
import xml.etree.ElementTree as ET

REPO = "https://github.com/qybaihe/skyphone"
SUMS = "SHA256SUMS.txt"


def inventory(v):
    # Keep in checksum order, independently of the release packager.
    return [
        f"skyphone-v{v}-android.apk",
        f"skyphone_{v}_aarch64.dmg",
        f"skyphone_{v}_aarch64.app.tar.gz",
        f"skyphone_{v}_x64.dmg",
        f"skyphone_{v}_x64.app.tar.gz",
        f"skyphone_{v}_x64_en-US.msi",
        f"skyphone_{v}_x64-setup.exe",
        f"skyphone-v{v}-aarch64-apple-darwin.tar.gz",
        f"skyphone-v{v}-x86_64-apple-darwin.tar.gz",
        f"skyphone-v{v}-x86_64-pc-windows-msvc.zip",
        f"skyphone-v{v}-x86_64-unknown-linux-gnu.tar.gz",
    ]


def verify_assets(directory, packages):
    expected = {*packages, SUMS}
    actual = {p.name for p in directory.iterdir()}
    if expected != actual:
        sys.exit(f"Missing {expected - actual}, unexpected {actual - expected}")
    manifest = []
    for name in [*packages, SUMS]:
        path = directory / name
        if path.is_symlink() or not path.is_file() or not path.stat().st_size:
            sys.exit(f"Expected nonempty regular file: {name}")
        if name != SUMS:
            digest = hashlib.sha256()
            with path.open("rb") as stream:
                for chunk in iter(lambda: stream.read(1024 * 1024), b""):
                    digest.update(chunk)
            manifest.append(f"{digest.hexdigest()}  {name}\n")
    if (directory / SUMS).read_bytes() != "".join(manifest).encode():
        sys.exit(f"{SUMS} does not match package contents, names, order or format")


class References(HTMLParser):
    def __init__(self):
        super().__init__()
        self.links = []
        self.images = []
        self.anchors = []

    def handle_starttag(self, tag, attrs):
        for key, value in attrs:
            if tag == "a" and key == "href":
                self.links.append(value or "")
            if tag in ("img", "source") and key in ("src", "srcset"):
                self.images.append(value or "")
            if key == "id":
                self.anchors.append(value)


def references(body, released):
    refs = References()
    if released:
        from markdown_it import MarkdownIt
        refs.feed(MarkdownIt().enable("table").render(body))
    else:
        # Keep the text-only preview check usable without third-party modules.
        text = re.sub(r"^```.*?^```|<!--.*?-->", "", body, flags=re.M | re.S)
        refs.feed(text)
        for image, url in re.findall(r"(!?)\[[^\]\n]*\]\(([^)\s]+)\)", text):
            (refs.images if image else refs.links).append(url)
        refs.links.extend(re.findall(r"\)\]\(([^)\s]+)\)", text))
    return refs


def verify_image(path):
    if path.suffix == ".svg":
        if ET.parse(path).getroot().tag != "{http://www.w3.org/2000/svg}svg":
            raise ValueError("invalid SVG")
    else:
        from PIL import Image
        with Image.open(path) as image:
            image.verify()
        with Image.open(path) as image:
            image.load()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("version", help="release number without v")
    parser.add_argument("--released", action="store_true", help="require direct links and screenshots")
    parser.add_argument("--assets", type=Path, help="directory with packages and SHA256SUMS.txt")
    args = parser.parse_args()
    if args.released and not args.assets:
        parser.error("--released requires --assets")
    v = args.version
    packages = inventory(v)
    if args.assets:
        verify_assets(args.assets, packages)
    names = [*packages, SUMS]
    downloads = Counter(f"{REPO}/releases/download/v{v}/{name}" for name in names)
    root = Path(__file__).resolve().parents[2]
    english = root / "README.md"
    pages = {english, *(root / "docs/readme").glob("README_*.md")}
    errors = []
    reference = None
    verified = set()
    for page in sorted(pages):
        body = page.read_text(encoding="utf-8")
        refs = references(body, args.released)
        links = refs.links + refs.images
        local = [(page.parent / url).resolve() for url in links
                 if not url.startswith(("https://", "#"))]
        images = {(page.parent / url).resolve() for url in refs.images
                  if not url.startswith("https://")}
        anchors = set(refs.anchors)

        def check(ok, reason):
            if not ok:
                errors.append(f"{page.name}: {reason}")

        check(len(pages) == 8 and Counter(p for p in local if p in pages) == Counter(pages - {page}),
              "language navigation")
        for path in set(local):
            if root not in path.parents or not path.is_file() or not path.stat().st_size:
                check(False, f"missing or empty {path}")
            elif path in images and path not in verified:
                try:
                    verify_image(path)
                    verified.add(path)
                except (OSError, ValueError, SyntaxError) as exc:
                    check(False, f"{path}: {exc}")
        check(len(anchors) == len(refs.anchors), "duplicate anchor")
        for url in links:
            if url.startswith("#"):
                check(url[1:] in anchors, url)
        check({"https://skyphone.dev", "https://linux.do", REPO + "/discussions"} <= set(refs.links),
              "missing community link")
        check(root / "docs/assets/logo.svg" in images, "missing logo")
        order = ("one-sentence-setup", "android", "desktop-app", "downloads", "quick-start")
        check(set(order) <= anchors, "section missing")
        if set(order) <= anchors:
            check([refs.anchors.index(key) for key in order]
                  == sorted(refs.anchors.index(key) for key in order), "section order")
        check("#one-sentence-setup" in refs.links and "#android" in refs.links
              and refs.links.index("#one-sentence-setup") < refs.links.index("#android"),
              "desktop-first primary link")
        check(not re.search(r'(?:app-(?:connected|signin|idle)\.png|hero(?:-dark)?\.svg)', body),
              "old artwork")
        check(set(re.findall(r'skyphone[-_]v?(\d+\.\d+\.\d+)', body)) == {v}, "version mismatch")
        release_links = Counter(url for url in refs.links if url.startswith(REPO + "/releases/"))
        tag_count = release_links.pop(f"{REPO}/releases/tag/v{v}", 0)
        if args.released:
            check(tag_count <= 1 and release_links == downloads,
                  f"missing {downloads - release_links}, extra {release_links - downloads}")
            for platform in ("android", "desktop"):
                screens = {path.stem.removesuffix("-dark").removesuffix("-light")
                           for path in images if path.name.startswith(platform + "-")}
                check(len(screens) >= 2, f"expected two distinct {platform} screens")
        elif release_links or tag_count:
            # Direct release links are checked offline without package hashes until
            # --released --assets is available.
            check(tag_count == 1 and release_links == downloads,
                  f"missing {downloads - release_links}, extra {release_links - downloads}")
        else:
            check(REPO + "/releases" in refs.links, "use release index only")
            for name in names:
                check(f"`{name}`" in body, f"missing {name}")
        signature = (images, anchors, set(local) | {page})
        if reference is None:
            reference = signature
        check(signature == reference, "local files, images or anchors differ from English")

    if errors:
        sys.exit("\n".join(errors))
    status = "verified package hashes" if args.assets else "names only, no package verification"
    print(f"Checked {len(pages)} READMEs for v{v} offline ({status})")


if __name__ == "__main__":
    main()
