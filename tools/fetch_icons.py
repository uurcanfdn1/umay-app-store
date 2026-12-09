"""Download PNG brand marks for the built-in Umay Market catalog.

Dependencies: Python 3 standard library only.
Sources: multi-colour community brand artworks (SuperTinyIcons), Simple Icons
         monochrome marks, and official-site favicons as a fallback.
The PNGs are embedded in the Rust executable; the store does not depend on
these services while running.
"""
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.parse import quote
from urllib.request import Request, urlopen
import struct

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets" / "icons"
GENERATED = ROOT / "src" / "icon_assets.rs"

# (winget package ID, Simple Icons slug, developer/product's website domain)
APPS = [
    ("Microsoft.PowerToys", "microsoftpowertoys", "learn.microsoft.com"),
    ("Discord.Discord", "discord", "discord.com"),
    ("Valve.Steam", "steam", "store.steampowered.com"),
    ("EpicGames.EpicGamesLauncher", "epicgames", "epicgames.com"),
    ("Spotify.Spotify", "spotify", "spotify.com"),
    ("Brave.Brave", "brave", "brave.com"),
    ("Google.Chrome", "googlechrome", "google.com"),
    ("Mozilla.Firefox", "firefoxbrowser", "mozilla.org"),
    ("Zen-Team.Zen-Browser", "zenbrowser", "zen-browser.app"),
    ("OBSProject.OBSStudio", "obsstudio", "obsproject.com"),
    ("VideoLAN.VLC", "vlcmediaplayer", "videolan.org"),
    ("GIMP.GIMP", "gimp", "gimp.org"),
    ("BlenderFoundation.Blender", "blender", "blender.org"),
    ("Microsoft.VisualStudioCode", "visualstudiocode", "code.visualstudio.com"),
    ("Git.Git", "git", "git-scm.com"),
    ("Rustlang.Rustup", "rust", "rust-lang.org"),
    ("Docker.DockerDesktop", "docker", "docker.com"),
    ("Microsoft.WindowsTerminal", "windowsterminal", "learn.microsoft.com"),
    ("7zip.7zip", "7zip", "7-zip.org"),
    ("voidtools.Everything", "everything", "voidtools.com"),
    ("Notepad++.Notepad++", "notepadplusplus", "notepad-plus-plus.org"),
    ("qBittorrent.qBittorrent", "qbittorrent", "qbittorrent.org"),
    ("ShareX.ShareX", "sharex", "getsharex.com"),
    ("RevoUninstaller.RevoUninstaller", "revouninstaller", "revouninstaller.com"),
    ("Telegram.TelegramDesktop", "telegram", "telegram.org"),
    ("Zoom.Zoom", "zoom", "zoom.us"),
    ("Microsoft.Teams", "microsoftteams", "microsoft.com"),
    ("Opera.Opera", "opera", "opera.com"),
    ("Vivaldi.Vivaldi", "vivaldi", "vivaldi.com"),
    ("TorProject.TorBrowser", "torbrowser", "torproject.org"),
    ("Audacity.Audacity", "audacity", "audacityteam.org"),
    ("Inkscape.Inkscape", "inkscape", "inkscape.org"),
    ("KDE.Krita", "krita", "krita.org"),
    ("HandBrake.HandBrake", "handbrake", "handbrake.fr"),
    ("JetBrains.Toolbox", "jetbrains", "jetbrains.com"),
    ("Python.Python.3.13", "python", "python.org"),
    ("OpenJS.NodeJS.LTS", "nodedotjs", "nodejs.org"),
    ("CPUID.CPU-Z", "cpuz", "cpuid.com"),
    ("CrystalDewWorld.CrystalDiskInfo", "crystaldiskinfo", "crystalmark.info"),
    ("WiresharkFoundation.Wireshark", "wireshark", "wireshark.org"),
    ("Bitwarden.Bitwarden", "bitwarden", "bitwarden.com"),
    ("Obsidian.Obsidian", "obsidian", "obsidian.md"),
    ("SumatraPDF.SumatraPDF", "sumatrapdf", "sumatrapdfreader.org"),
]

# Product-specific official artwork where the site's favicon is too generic.
SPECIAL = {
    "Microsoft.PowerToys": (
        "https://raw.githubusercontent.com/microsoft/PowerToys/main/doc/images/icons/"
        "PowerToys%20icon/PNG/PowerToysAppList.targetsize-256.png"
    ),
    "Microsoft.WindowsTerminal": (
        "https://wsrv.nl/?url=raw.githubusercontent.com/microsoft/terminal/"
        "main/res/terminal.ico&output=png&w=128"
    ),
    "Microsoft.Teams": "https://icon.horse/icon/teams.microsoft.com",
}

# A number of Simple Icons assets are intentionally monochrome (notably
# Chrome and Firefox), so they don't look like the familiar desktop app icons.
# Prefer recognizable full-colour brand illustrations for these applications.
FULL_COLOR_SLUGS = {
    "Google.Chrome": "chrome",
    "Mozilla.Firefox": "firefox",
    "Valve.Steam": "steam",
    "Brave.Brave": "brave",
    "Spotify.Spotify": "spotify",
    "VideoLAN.VLC": "vlc",
}

# GitHub apps have their own official artwork; keep these entries when the
# generated Rust icon table is refreshed.
UMAY_ARTWORK = {
    "github:farketmezzz/bedikocr-releases": "bedik.ocr.png",
    "github:uurcanfdn1/umay-dock": "umay.dock.png",
    "github:uurcanfdn1/umay-ekran-alinti-araci": "umay.winss.png",
    "bundled:umay-dock/winss": "umay.winss.png",
    "github:uurcanfdn1/umay-hesap-makinesi": "umay.hesap-makinesi.png",
    "github:uurcanfdn1/umay-hizli-komut-paleti": "umay.hizli-komut-paleti.png",
    "github:uurcanfdn1/umay-not-defteri": "umay.not-defteri.png",
    "github:uurcanfdn1/umay-paint": "umay.paint.png",
    "github:uurcanfdn1/performans-gosterge-araci": "umay.performans.png",
}


# Committed official app icons; unlike assets/icons these cannot be restored
# to the old artwork by the historical market-assets archives in CI.
CURATED_UMAY_ICONS = {
    "github:uurcanfdn1/umay-dock": "branding/umay-apps/umay.dock.png",
    "github:uurcanfdn1/umay-hizli-komut-paleti": "branding/umay-apps/umay.hizli-komut-paleti.png",
    "github:uurcanfdn1/umay-not-defteri": "branding/umay-apps/umay.not-defteri.png",
    "github:uurcanfdn1/umay-paint": "branding/umay-apps/umay.paint.png",
}


def full_color_url(slug: str):
    return (
        "https://wsrv.nl/?url=raw.githubusercontent.com/edent/SuperTinyIcons/"
        f"master/images/svg/{slug}.svg&w=128&h=128&fit=contain&output=png"
    )


def png_dimensions(data: bytes):
    if data[:8] != b"\x89PNG\r\n\x1a\n" or len(data) < 24:
        return None
    return struct.unpack(">II", data[16:24])


def download(url: str):
    request = Request(url, headers={"User-Agent": "UmayMarket-Asset-Builder/1.0"})
    with urlopen(request, timeout=14) as response:
        if response.status != 200:
            return None
        data = response.read(2_000_000)
        if data and png_dimensions(data):
            return data
    return None


def fetch_one(entry):
    package_id, slug, domain = entry
    path = ASSETS / (package_id.lower() + ".png")
    if path.exists() and png_dimensions(path.read_bytes()):
        return package_id, "cached", png_dimensions(path.read_bytes())
    # The rasterizer preserves the brand logo's original SVG transparency.
    source = quote(f"cdn.simpleicons.org/{slug}", safe="/")
    urls = [SPECIAL[package_id]] if package_id in SPECIAL else [
        *([full_color_url(FULL_COLOR_SLUGS[package_id])]
          if package_id in FULL_COLOR_SLUGS else []),
        f"https://wsrv.nl/?url={source}&w=128&h=128&fit=contain&output=png",
        f"https://icon.horse/icon/{domain}",
    ]
    errors = []
    for url in urls:
        try:
            data = download(url)
            if data:
                path.write_bytes(data)
                kind = "official" if package_id in SPECIAL else (
                    "simpleicons" if "wsrv.nl" in url else "favicon"
                )
                return package_id, kind, png_dimensions(data)
        except (HTTPError, URLError, TimeoutError, OSError) as exc:
            errors.append(str(exc)[:65])
    return package_id, "missing: " + "; ".join(errors), None


def main():
    ASSETS.mkdir(parents=True, exist_ok=True)
    results = []
    with ThreadPoolExecutor(max_workers=8) as pool:
        futures = [pool.submit(fetch_one, entry) for entry in APPS]
        for future in as_completed(futures):
            result = future.result()
            results.append(result)
            print(f"{result[0]:43} {result[1]:16} {result[2]}", flush=True)

    available = sorted((item_id.lower() for item_id, _, size in results if size))
    lines = [
        "// Generated by tools/fetch_icons.py. Do not edit by hand.",
        "pub fn embedded_icon(id: &str) -> Option<&'static [u8]> {",
        "    match id {",
    ]
    for item_id in available:
        lines.append(
            f'        "{item_id}" => Some(include_bytes!("../assets/icons/{item_id}.png")),'
        )
    for item_id, file_name in UMAY_ARTWORK.items():
        asset_rel = CURATED_UMAY_ICONS.get(item_id, f"icons/{file_name}")
        asset = ROOT / "assets" / asset_rel
        if not asset.is_file() or not png_dimensions(asset.read_bytes()):
            raise RuntimeError(f"Missing or invalid Umay app artwork: {asset}")
        lines.append(
            f'        "{item_id}" => Some(include_bytes!("../assets/{asset_rel}")),'
        )
    lines.extend(["        _ => None,", "    }", "}", ""])
    GENERATED.write_text("\n".join(lines), encoding="utf-8")
    print(f"\nEmbedded icons: {len(available)} / {len(APPS)}.", flush=True)


if __name__ == "__main__":
    main()
