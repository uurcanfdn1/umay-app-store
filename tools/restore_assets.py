"""Restore the pinned Flathub screenshots required by Rust include_bytes!()."""

import concurrent.futures
import json
import pathlib
import time
import urllib.parse
import urllib.request


ROOT = pathlib.Path(__file__).resolve().parent.parent
DEST = ROOT / "assets" / "screenshots"
MANIFEST = DEST / "sources.json"
PNG_MAGIC = b"\x89PNG\r\n\x1a\n"
MAX_BYTES = 8 * 1024 * 1024


def restore(image):
    filename = image["filename"]
    if pathlib.Path(filename).name != filename or not filename.endswith(".png"):
        raise ValueError(f"Invalid screenshot filename: {filename}")
    url = image["url"]
    parsed = urllib.parse.urlparse(url)
    if parsed.scheme != "https" or parsed.hostname != "dl.flathub.org":
        raise ValueError(f"Untrusted screenshot source: {url}")
    target = DEST / filename
    if target.is_file() and target.stat().st_size > 8:
        with target.open("rb") as source:
            if source.read(8) == PNG_MAGIC:
                return filename
    for attempt in range(4):
        try:
            request = urllib.request.Request(url, headers={"User-Agent": "UmayMarket-ReleaseBuilder/0.1.1"})
            with urllib.request.urlopen(request, timeout=40) as response:
                content = response.read(MAX_BYTES + 1)
            if len(content) > MAX_BYTES or not content.startswith(PNG_MAGIC):
                raise ValueError(f"Invalid PNG for {filename} ({len(content)} bytes)")
            temporary = target.with_suffix(".png.tmp")
            temporary.write_bytes(content)
            temporary.replace(target)
            return filename
        except Exception:
            if attempt == 3:
                raise
            time.sleep(attempt + 1)


def main():
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    images = [image for item in manifest.values() for image in item["images"]]
    filenames = [image["filename"] for image in images]
    if len(filenames) != 95 or len(set(filenames)) != 95:
        raise ValueError(f"Expected 95 unique screenshots; got {len(filenames)}")
    DEST.mkdir(parents=True, exist_ok=True)
    with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:
        restored = list(pool.map(restore, images))
    print(f"Restored/verified {len(restored)} Flathub screenshots")


if __name__ == "__main__":
    main()
