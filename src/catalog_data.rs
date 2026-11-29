// Umay Market built-in application catalog.
// First 80 entries: user-supplied four groups of 20 (Games, Internet, Media, Developer).
// Last 20: user-supplied System & Hardware applications (81–100).
// Accent is the application's recognizable brand colour (used for vector fallback badges).
pub fn built_in() -> Vec<AppInfo> {
    use Category::*;
    const ENTRIES: &[(&str, &str, &str, &str, Category, u32)] = &[
        // OYUN & İLETİŞİM — 20
        ("Discord.Discord", "Discord", "Discord", "Oyuncular ve topluluklar için sesli, görüntülü ve yazılı sohbet platformu.", Games, 0x5865F2),
        ("Valve.Steam", "Steam", "Valve", "Dijital PC oyun mağazası ve oyuncu topluluğu.", Games, 0x1B2838),
        ("EpicGames.EpicGamesLauncher", "Epic Games Launcher", "Epic Games", "Haftalık ücretsiz oyunlar ve Unreal Engine oyun platformu.", Games, 0x3D4045),
        ("ElectronicArts.EADesktop", "EA App", "Electronic Arts", "Electronic Arts oyunlarının resmi masaüstü başlatıcısı.", Games, 0xF55735),
        ("Ubisoft.Connect", "Ubisoft Connect", "Ubisoft", "Ubisoft oyunları ve bulut kayıtlarını yöneten istemci.", Games, 0x0066FF),
        ("GOG.Galaxy", "GOG Galaxy", "GOG", "DRM'siz oyunlar ve farklı oyun kütüphanelerini birleştiren başlatıcı.", Games, 0x8A2B91),
        ("Blizzard.BattleNet", "Battle.net", "Blizzard Entertainment", "World of Warcraft, Overwatch ve Diablo için resmi Blizzard istemcisi.", Games, 0x237AC0),
        ("OBSProject.OBSStudio", "OBS Studio", "OBS Project", "Canlı yayın ve yüksek kaliteli ekran kaydı için açık kaynaklı araç.", Games, 0x3B3B49),
        ("Spotify.Spotify", "Spotify", "Spotify", "Milyonlarca şarkı ve podcast sunan müzik akış servisi.", Games, 0x1DB954),
        ("TeamSpeakSystems.TeamSpeakClient", "TeamSpeak 3", "TeamSpeak Systems", "Düşük gecikmeli sesli iletişim yazılımı.", Games, 0x2580C3),
        ("Telegram.TelegramDesktop", "Telegram Desktop", "Telegram", "Hızlı ve bulut tabanlı masaüstü mesajlaşma uygulaması.", Games, 0x26A5E4),
        ("9NKSQGP7F2NH", "WhatsApp", "Meta", "Bilgisayarda anlık mesajlaşma ve görüntülü görüşmeler.", Games, 0x25D366),
        ("Playnite.Playnite", "Playnite", "Playnite", "Farklı platformlardaki oyunları tek kütüphanede toplayan açık kaynak başlatıcı.", Games, 0x0679C3),
        ("HeroicGamesLauncher.HeroicGamesLauncher", "Heroic Games Launcher", "Heroic", "Epic, GOG ve Amazon oyunları için açık kaynaklı başlatıcı.", Games, 0x8A58F8),
        ("PrismLauncher.PrismLauncher", "Prism Launcher", "Prism Launcher", "Minecraft mod paketlerini yöneten açık kaynak başlatıcı.", Games, 0x835CC7),
        ("MoonlightGameStreamingProject.Moonlight", "Moonlight", "Moonlight Project", "PC oyunlarını düşük gecikmeyle diğer cihazlara aktarma istemcisi.", Games, 0x30A0AA),
        ("Parsec.Parsec", "Parsec", "Parsec", "Uzaktan masaüstü ve düşük gecikmeli co-op oyun paylaşımı.", Games, 0xF59D3D),
        ("Streamlabs.Streamlabs", "Streamlabs Desktop", "Streamlabs", "Yayıncılar için temalı canlı yayın ve kayıt stüdyosu.", Games, 0x80F5D2),
        ("Vencord.Vesktop", "Vesktop", "Vencord", "Vencord özellikleriyle genişletilmiş alternatif Discord istemcisi.", Games, 0x747AD1),
        ("MedalB.V.Medal", "Medal", "Medal", "Oyun anlarını klip olarak kaydedip paylaşma aracı.", Games, 0xE9AD36),

        // İNTERNET & TARAYICI — 20
        ("Brave.Brave", "Brave Browser", "Brave Software", "Dahili reklam engelleyicili, gizlilik odaklı hızlı web tarayıcısı.", Internet, 0xFB542B),
        ("Google.Chrome", "Google Chrome", "Google", "Geniş eklenti ekosistemine sahip popüler web tarayıcısı.", Internet, 0x4285F4),
        ("Mozilla.Firefox", "Mozilla Firefox", "Mozilla", "Açık kaynaklı, bağımsız ve gizlilik odaklı web tarayıcısı.", Internet, 0xFF7139),
        ("Zen-Team.Zen-Browser", "Zen Browser", "Zen Team", "Modern kenar çubuklu Firefox tabanlı tarayıcı.", Internet, 0x756DF4),
        ("Opera.OperaGX", "Opera GX", "Opera", "RAM ve CPU sınırlandırma araçlarına sahip oyuncu tarayıcısı.", Internet, 0xF137A6),
        ("Vivaldi.Vivaldi", "Vivaldi", "Vivaldi Technologies", "Geniş özelleştirme seçenekleri sunan web tarayıcısı.", Internet, 0xEF3939),
        ("TorProject.TorBrowser", "Tor Browser", "Tor Project", "Gizlilik ve anonimlik odaklı tarayıcı.", Internet, 0x7D4698),
        ("LibreWolf.LibreWolf", "LibreWolf", "LibreWolf", "Telemetrisiz, sıkı gizlilik ayarlı Firefox tabanlı tarayıcı.", Internet, 0x00ACFF),
        ("Ablaze.Floorp", "Floorp", "Ablaze", "Yüksek özelleştirme sunan Firefox tabanlı tarayıcı.", Internet, 0x4698D2),
        ("qBittorrent.qBittorrent", "qBittorrent", "qBittorrent", "Reklamsız ve açık kaynaklı BitTorrent istemcisi.", Internet, 0x2F67BA),
        ("SoftDeluxe.FreeDownloadManager", "Free Download Manager", "SoftDeluxe", "Dosya indirmelerini yöneten ücretsiz indirme hızlandırıcısı.", Internet, 0x44A2ED),
        ("AppWork.JDownloader", "JDownloader 2", "AppWork", "Çoklu bağlantılar için otomatik dosya indirme yöneticisi.", Internet, 0xEFA93C),
        ("Tonec.InternetDownloadManager", "Internet Download Manager", "Tonec", "Tarayıcılarla entegre dosya indirme yöneticisi.", Internet, 0x189B61),
        ("Proton.ProtonVPN", "Proton VPN", "Proton", "İsviçre merkezli şifreli bağlantı sağlayan VPN istemcisi.", Internet, 0x6645D8),
        ("Cloudflare.Warp", "Cloudflare WARP", "Cloudflare", "İnternet trafiğini şifreleyen DNS ve bağlantı hizmeti.", Internet, 0xF38020),
        ("Tailscale.Tailscale", "Tailscale", "Tailscale", "Cihazların arasında güvenli özel ağ kuran Mesh VPN aracı.", Internet, 0x5C5CE3),
        ("Mozilla.Thunderbird", "Mozilla Thunderbird", "Mozilla", "Birden fazla e-posta hesabını yöneten açık kaynaklı istemci.", Internet, 0x0A84FF),
        ("Zoom.Zoom", "Zoom", "Zoom", "Çevrimiçi toplantı ve video konferans platformu.", Internet, 0x2D8CFF),
        ("Nextcloud.NextcloudDesktop", "Nextcloud Desktop", "Nextcloud", "Özel bulut sunucusuyla dosyaları eşitleme istemcisi.", Internet, 0x0082C9),
        ("LocalSend.LocalSend", "LocalSend", "LocalSend", "Aynı yerel ağdaki cihazlar arasında kablosuz dosya aktarımı.", Internet, 0x3C97E8),

        // MULTİMEDYA & TASARIM — 20
        ("VideoLAN.VLC", "VLC Media Player", "VideoLAN", "Ek codec gerektirmeden video ve ses dosyalarını oynatır.", Media, 0xFF8800),
        ("mpv.net", "mpv", "mpv.net", "Donanım hızlandırmalı, minimal ve yüksek görüntü kaliteli medya oynatıcı.", Media, 0x745A9D),
        ("Daum.PotPlayer", "PotPlayer", "Daum", "Gelişmiş altyazı, 4K ve HDR desteği sunan medya oynatıcı.", Media, 0xE7B94A),
        ("GIMP.GIMP.3", "GIMP", "GIMP Team", "Ücretsiz ve açık kaynaklı profesyonel fotoğraf düzenleme aracı.", Media, 0x756B55),
        ("BlenderFoundation.Blender", "Blender", "Blender Foundation", "3D modelleme, animasyon, render ve video kurgu yazılımı.", Media, 0xF5792A),
        ("KDE.Krita", "Krita", "KDE", "Dijital çizim, illüstrasyon ve konsept tasarım programı.", Media, 0xA66AC7),
        ("Inkscape.Inkscape", "Inkscape", "Inkscape", "SVG ve vektörel grafik tasarımı için açık kaynak araç.", Media, 0x545D70),
        ("Audacity.Audacity", "Audacity", "Audacity Team", "Çok kanallı ses kaydı, temizleme ve düzenleme programı.", Media, 0x615FDA),
        ("HandBrake.HandBrake", "HandBrake", "HandBrake Team", "Açık kaynaklı video dönüştürme ve sıkıştırma aracı.", Media, 0x80A14B),
        ("KDE.Kdenlive", "Kdenlive", "KDE", "Çok kanallı zaman çizelgesine sahip video kurgu programı.", Media, 0x3BA66C),
        ("Meltytech.Shotcut", "Shotcut", "Meltytech", "Geniş format destekli açık kaynak video düzenleyici.", Media, 0x34A8BA),
        // DaVinci Resolve currently has no official installer in the Winget source.
        // OpenShot is the verified Winget alternative, not an invented Resolve ID.
        ("OpenShot.OpenShot", "OpenShot Video Editor", "OpenShot Studios", "Ücretsiz ve açık kaynaklı çok kanallı video kurgu programı.", Media, 0xD16B60),
        ("ShareX.ShareX", "ShareX", "ShareX Team", "Ekran görüntüsü, GIF ve metin tanıma araçları.", Media, 0x289AD5),
        ("Flameshot.Flameshot", "Flameshot", "Flameshot", "Ok ve açıklamalar eklenebilen ekran görüntüsü aracı.", Media, 0xD858A3),
        ("IrfanSkiljan.IrfanView", "IrfanView", "Irfan Škiljan", "Hafif resim görüntüleyici ve toplu görsel dönüştürücü.", Media, 0xE44653),
        ("DuongDieuPhap.ImageGlass", "ImageGlass", "ImageGlass", "RAW ve WebP destekli modern fotoğraf görüntüleyici.", Media, 0x438DD8),
        ("Gyan.FFmpeg", "FFmpeg", "FFmpeg", "Ses ve video işleme için güçlü komut satırı aracı.", Media, 0x3FB64A),
        ("yt-dlp.yt-dlp", "yt-dlp", "yt-dlp", "Desteklenen platformlardan video ve ses kaydetme aracı.", Media, 0x7D879A),
        ("File-New-Project.EarTrumpet", "EarTrumpet", "File-New-Project", "Uygulamaların ses düzeylerini ayrı yöneten Windows mikseri.", Media, 0x537FEB),
        ("FxSound.FxSound", "FxSound", "FxSound", "Sistem sesi için ekolayzır ve ses geliştirme aracı.", Media, 0x3379DD),

        // GELİŞTİRİCİ & OFİS — 20
        ("Microsoft.VisualStudioCode", "Visual Studio Code", "Microsoft", "Eklentilerle genişletilebilen modern kod editörü.", Developer, 0x007ACC),
        ("Git.Git", "Git", "Git", "Dağıtık sürüm kontrol sistemi ve geliştirici aracı.", Developer, 0xF05032),
        ("GitHub.GitHubDesktop", "GitHub Desktop", "GitHub", "Git depolarını görsel arayüzden yönetme istemcisi.", Developer, 0x794ABC),
        ("Rustlang.Rustup", "Rustup", "Rust Foundation", "Rust derleyicisi ve Cargo araç zinciri yöneticisi.", Developer, 0xB27756),
        ("Python.Python.3.12", "Python 3", "Python Software Foundation", "Otomasyon, yapay zekâ ve veri bilimi için programlama dili.", Developer, 0x3776AB),
        ("OpenJS.NodeJS.LTS", "Node.js (LTS)", "OpenJS Foundation", "JavaScript çalışma ortamı ve web geliştirme platformu.", Developer, 0x339933),
        ("Docker.DockerDesktop", "Docker Desktop", "Docker", "Konteyner tabanlı uygulama geliştirme ve çalıştırma platformu.", Developer, 0x2496ED),
        ("Microsoft.WindowsTerminal", "Windows Terminal", "Microsoft", "Sekmeli, GPU hızlandırmalı modern Windows terminali.", Developer, 0x4D5F91),
        ("Microsoft.PowerShell", "PowerShell 7", "Microsoft", "Çapraz platform komut satırı ve betik kabuğu.", Developer, 0x5391FE),
        ("Notepad++.Notepad++", "Notepad++", "Notepad++", "Hafif, hızlı ve sözdizimi renklendirmeli metin editörü.", Developer, 0x80B34E),
        ("SublimeHQ.SublimeText.4", "Sublime Text", "Sublime HQ", "Yüksek performanslı ve minimalist kod editörü.", Developer, 0xFF9800),
        ("Neovim.Neovim", "Neovim", "Neovim", "Klavye odaklı modern terminal metin editörü.", Developer, 0x57A143),
        ("Postman.Postman", "Postman", "Postman", "REST ve GraphQL API test ve dokümantasyon platformu.", Developer, 0xFF6C37),
        ("DBeaver.DBeaver.Community", "DBeaver Community", "DBeaver", "Çok sayıda veritabanını yöneten evrensel araç.", Developer, 0x5A4A42),
        ("Obsidian.Obsidian", "Obsidian", "Obsidian", "Markdown tabanlı bağlantılı not ve bilgi bankası.", Developer, 0x7C3AED),
        ("Notion.Notion", "Notion", "Notion", "Not, proje ve veritabanları için ortak çalışma alanı.", Developer, 0x494949),
        ("TheDocumentFoundation.LibreOffice", "LibreOffice", "The Document Foundation", "Açık kaynaklı belge, tablo ve sunum ofis paketi.", Developer, 0x18A303),
        ("ONLYOFFICE.DesktopEditors", "OnlyOffice Desktop", "ONLYOFFICE", "Microsoft Office biçimlerini destekleyen masaüstü ofis araçları.", Developer, 0xEC4D56),
        ("SumatraPDF.SumatraPDF", "SumatraPDF", "SumatraPDF", "Hafif PDF, EPUB ve çizgi roman okuyucusu.", Developer, 0xE6A244),
        ("Bitwarden.Bitwarden", "Bitwarden", "Bitwarden", "Uçtan uca şifreli açık kaynak parola yöneticisi.", Developer, 0x175DDC),

        // SİSTEM & DONANIM — 20
        ("Microsoft.PowerToys", "Windows PowerToys", "Microsoft", "Ekran bölme, renk seçici ve toplu yeniden adlandırma gibi gelişmiş Windows araçları.", System, 0x0078D4),
        ("7zip.7zip", "7-Zip", "Igor Pavlov", "Yüksek sıkıştırma oranı sunan açık kaynaklı arşiv yöneticisi.", System, 0x80A24F),
        ("M2Team.NanaZip", "NanaZip", "M2Team", "Windows 11 sağ tık menüsüyle uyumlu modern 7-Zip tabanlı arşiv yöneticisi.", System, 0x18A5A2),
        ("voidtools.Everything", "Everything", "voidtools", "Bilgisayardaki milyonlarca dosya arasında milisaniyeler içinde arama yapar.", System, 0xD6A442),
        ("AntibodySoftware.WizTree", "WizTree", "Antibody Software", "Diskte en çok yer kaplayan klasör ve dosyaları hızlıca görselleştirir.", System, 0x53AA62),
        ("RevoUninstaller.RevoUninstaller", "Revo Uninstaller", "VS Revo Group", "Programları kayıt defteri kalıntılarıyla birlikte kaldırmaya yardımcı olur.", System, 0x387DD1),
        ("BleachBit.BleachBit", "BleachBit", "BleachBit", "Sistem önbelleğini ve gereksiz geçici dosyaları temizleyen açık kaynak araç.", System, 0x319D66),
        ("Rufus.Rufus", "Rufus", "Pete Batard", "Windows ve Linux ISO dosyalarından önyüklenebilir USB bellek oluşturur.", System, 0x3875C8),
        ("Ventoy.Ventoy", "Ventoy", "Ventoy", "Tek bir USB belleğe birden fazla ISO ekleyerek açılış yapmayı sağlar.", System, 0x3B74C6),
        ("CPUID.CPU-Z", "CPU-Z", "CPUID", "İşlemci, anakart, RAM ve önbellek ayrıntılarını gösterir.", System, 0x8659AE),
        ("TechPowerUp.GPU-Z", "GPU-Z", "TechPowerUp", "Ekran kartı sensörleri, VRAM türü ve BIOS bilgilerini gösterir.", System, 0xDD6A48),
        ("REALiX.HWiNFO", "HWiNFO", "REALiX", "Donanım sensörlerini, voltajları ve sıcaklıkları anlık izler.", System, 0x498FC8),
        ("CrystalDewWorld.CrystalDiskInfo", "CrystalDiskInfo", "Crystal Dew World", "SSD ve HDD sağlık durumunu, sıcaklığını ve çalışma saatini gösterir.", System, 0x4C8BCB),
        ("CrystalDewWorld.CrystalDiskMark", "CrystalDiskMark", "Crystal Dew World", "SSD ve disklerin okuma ve yazma hızlarını test eder.", System, 0x68A1C8),
        ("Rem0o.FanControl", "FanControl", "Rem0o", "Kasa, CPU ve GPU fan eğrilerini sıcaklık sensörlerine göre özelleştirir.", System, 0x29B4A6),
        ("xanderfrangos.twinkletray", "Twinkle Tray", "Xander Frangos", "Harici monitörlerin parlaklığını görev çubuğundan kontrol eder.", System, 0xF6B949),
        ("CharlesMilette.TranslucentTB", "TranslucentTB", "Charles Milette", "Windows görev çubuğuna şeffaf veya buzlu cam görünümü verir.", System, 0x3C8BDF),
        ("Flow-Launcher.Flow-Launcher", "Flow Launcher", "Flow Launcher", "Klavye odaklı hızlı uygulama ve dosya başlatıcısı.", System, 0x5086DC),
        ("AutoHotkey.AutoHotkey", "AutoHotkey", "AutoHotkey Foundation", "Klavye kısayolları ve otomasyon makroları yazmayı sağlar.", System, 0x3B9A72),
        // MartiCliment.UniGetUI is not found in the current Winget stable source;
        // Devolutions.UniGetUI is the verified stable package identity.
        ("Devolutions.UniGetUI", "WingetUI (UniGetUI)", "Devolutions", "Gelişmiş paket yöneticisi arayüzü ve toplu güncelleme yardımcısı.", System, 0x4F7CDA),
    ];

    ENTRIES
        .iter()
        .map(|(id, name, publisher, summary, category, accent)| {
            AppInfo::new(id, name, publisher, summary, *category, *accent)
        })
        .collect()
}
