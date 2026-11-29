"""Rebuild the small icon overlay required by the current Market catalog.

The original four-part, checksummed market-assets archive is retained. This
script stores only new or changed icons so GitHub Actions can reproduce the
same icon set without checking 113 generated PNG files into Git.
"""

from io import BytesIO
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo


ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
OUTPUT = ASSETS / "market-icons-overlay-v0.1.3.zip"


def main() -> None:
    original = BytesIO(
        b"".join((ASSETS / f"market-assets.part{index}").read_bytes() for index in range(1, 5))
    )
    with ZipFile(original) as baseline:
        existing = {entry.filename.replace("\\", "/"): baseline.read(entry) for entry in baseline.infolist()}

    count = 0
    with ZipFile(OUTPUT, "w", compression=ZIP_DEFLATED, compresslevel=9) as archive:
        for icon in sorted((ASSETS / "icons").glob("*.png")):
            name = f"icons/{icon.name}"
            data = icon.read_bytes()
            if existing.get(name) == data:
                continue
            entry = ZipInfo(name, date_time=(2020, 1, 1, 0, 0, 0))
            entry.compress_type = ZIP_DEFLATED
            archive.writestr(entry, data, compress_type=ZIP_DEFLATED, compresslevel=9)
            count += 1
    print(f"Wrote {OUTPUT.name}: {count} updated icons ({OUTPUT.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
