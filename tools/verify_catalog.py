"""Read catalog_data.rs and check its package IDs against local winget sources.

This performs read-only Winget searches. No applications are installed.
"""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "src" / "catalog_data.rs"
ENTRY = re.compile(r'^\s*\("([^"]+)", "([^"]+)", "([^"]+)", "([^"]+)", (Games|Internet|Media|Developer|System), 0x[0-9A-Fa-f]+\),\s*$')


def verify(entry):
    package_id, name, category = entry
    source = "msstore" if re.fullmatch(r"[0-9A-Z]{12}", package_id) else "winget"
    args = ["winget", "search", "--id", package_id, "--exact",
            "--source", source, "--accept-source-agreements", "--disable-interactivity"]
    detail = ""
    # The Winget source occasionally returns an empty transient response
    # under parallel requests; retry before treating an ID as unavailable.
    for attempt in range(3):
        try:
            flags = getattr(subprocess, "CREATE_NO_WINDOW", 0)
            result = subprocess.run(args, text=True, capture_output=True,
                                    timeout=45, errors="replace", creationflags=flags)
            found = result.returncode == 0 and package_id.lower() in result.stdout.lower()
            if found:
                return package_id, name, category, source, True, ""
            detail = (result.stdout + result.stderr).strip()[:160]
        except (OSError, subprocess.TimeoutExpired) as exc:
            detail = str(exc)[:160]
    return package_id, name, category, source, False, detail


def main():
    entries = []
    for line in SOURCE.read_text(encoding="utf-8").splitlines():
        match = ENTRY.match(line)
        if match:
            package_id, name, _, _, category = match.groups()
            entries.append((package_id, name, category))
    ids = [entry[0].casefold() for entry in entries]
    print(f"Catalog size: {len(entries)} | Unique IDs: {len(set(ids))}", flush=True)
    print(f"Categories: {dict(Counter(row[2] for row in entries))}", flush=True)
    if len(entries) != 100 or len(set(ids)) != len(ids):
        raise SystemExit("Catalog must contain exactly 100 unique IDs.")

    results = []
    with ThreadPoolExecutor(max_workers=5) as executor:
        tasks = [executor.submit(verify, entry) for entry in entries]
        for future in as_completed(tasks):
            results.append(future.result())
    failures = sorted([row for row in results if not row[4]])
    for package_id, name, category, source, _, detail in failures:
        print(f"NOT FOUND [{source}] {package_id} ({name}): {detail}", flush=True)
    print(f"Verified: {len(results)-len(failures)}/{len(entries)}", flush=True)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
