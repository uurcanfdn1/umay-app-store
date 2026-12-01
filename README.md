# Umay Market

Windows 10/11 için Rust + eframe/egui ile hazırlanmış hafif bir masaüstü uygulama mağazası.

## Kullanım

GitHub Releases sayfasından `Umay-Market-v0.1.8-Setup.exe` dosyasını indirin ve çalıştırın. Setup, uygulamayı varsayılan olarak `%LOCALAPPDATA%\Programs\Umay\Market` klasörüne kurar; Başlat menüsünde ve masaüstünde **Umay Market** kısayolu oluşturur ve Windows'un **Yüklü Uygulamalar** ekranına kaldırma seçeneği ekler. Uygulama arama ve yönetme işlemleri için Windows'un winget paket yöneticisini kullanır. Winget'in (App Installer) sistemde kurulu olması gerekir. İşlemler arka planda çalışır; izin isteyen üçüncü taraf kurulumlarda Windows onayı gerekebilir.

## v0.1.8 - Orijinal BedikOcr ikonu

Market, BedikOcr icin gecici simge yerine resmi v0.1.12 BedikOcr.exe icindeki 256x256 Windows simgesini gomuyor. PNG, SHA-256 ile dogrulanan BedikOcr-windows-x64.zip paketinden elde edilip assets/icons/bedik.ocr.png altina kaydedildi; kaynak Windows EXE dagitima eklenmiyor.

## v0.1.7 - BedikOcr ve surum denetimi

- **Umay uygulamalari** bolumune Farketmezzz/BedikOcr-releases eklendi. Windows x64 Setup dosyasi GitHub Releases API ile bulunur; SHA-256 ve boyut dogrulanarak indirilir.
- Windows kaldirma kaydinda BedikOcr kuruluysa Market yeni GitHub surumlerini karsilastirip **Guncelle** gosterir. Tasinabilir ZIP kurulumlari kaldirma kaydi olusturmuyorsa Market otomatik algilayamaz.
- Farkli GitHub sahibi olan depolar destekleniyor; yeni Market icine dogrulanmis BedikOcr v0.1.12 ve Dock v0.2.45 yedek surumleri gomuldu. Eski disk onbellegi daha yeni yedek surumu bastiramaz.

## v0.1.6 — dışarıdan silinmiş uygulamalar

Market'in **Yüklü Uygulamalar** taraması, Inno Setup kaldırma programı kaybolmuş ve kurulum klasörü silinmiş/boş kalmış uygulamaları yanlışlıkla **Yüklü** göstermiyor. Bu tür kayıtlar ayrı **Kalıntı kaldırma kayıtları** bölümünde listeleniyor. **Kalıntı kaydını temizle** ve ikinci onay ile yalnızca ilgili Windows kaldırma kaydı, silinme durumu yeniden doğrulanarak temizleniyor. Kurulu uygulamaların dosyalarına, ayarlara ve kayıtlarına dokunulmuyor. MSI, Microsoft Store ve şüpheli/eksik bilgili kayıtlar otomatik olarak kalıntı sayılmıyor. Genel winget uygulamaları ve GitHub'dan kurulan Umay uygulamaları için geçerlidir.

## Özellikler

- **Umay Market kendini güncelleyebilir:** Güncellemeler ekranında
  **Güncellemeleri Denetle** düğmesi Market'in kendi GitHub Release sürümünü
  sorgular. Daha yüksek sürüm bulunursa **Market'i Güncelle** görünür. Setup
  yalnızca resmi `uurcanfdn1/umay-app-store` GitHub deposundan indirilir ve
  GitHub Release dosya boyutu ile SHA-256 `digest` alanı doğrulanır. Market
  kapandığında geçici yardımcı süreç Inno Setup paketini kurar ve kurulu
  uygulamayı yeniden açar. Tema ve kullanıcı ayarları korunur.

### Market'in GitHub'dan kendi güncellemesini alabilmesi

Market'in gerçek güncelleme kaynağı **`uurcanfdn1/umay-app-store`** deposudur.
Bu depo ve bir GitHub Release oluşturulmadan uygulama güncelleme indirmez;
ekranda bağlantı/yayın bulunamadı açıklaması gösterir. Yeni bir sürüm
yayımlanırken:

1. `Cargo.toml` içindeki `version` değerini artırın.
2. Windows üzerinde `cargo build --release --target x86_64-pc-windows-msvc` komutuyla uygulamayı derleyin, ardından Inno Setup `installer/setup.iss` dosyasından **`Umay-Market-vX.Y.Z-Setup.exe`** paketini oluşturun.
3. GitHub Releases üzerinde eşleşen `vX.Y.Z` etiketini kullanın; **Setup**
   dosyasını Release'e yükleyin. Release taslak veya prerelease olmamalıdır.
4. Release `assets[].digest` alanının `sha256:...` biçiminde gerçek dosyanın
   SHA-256 değeriyle yayınlandığını doğrulayın. Eksik veya hatalı özet için
   Market kurulum yapmayı reddeder. Güncel sürüm Setup dosyasını tercih eder;
   tarihsel taşınabilir EXE varlıklarını da geriye dönük tanır.

GitHub Actions `.github/workflows/release.yml` akışı `main` dalına yapılan
gönderimlerde otomatik çalışır. Yeni sürüm için `Cargo.toml` sürümünü artırıp
güncel kaynakları `main` dalına gönderin; Windows üzerinde test, derleme ve SHA-256 kontrollü
GitHub Release yüklemesi yapılır. İstenirse Actions üzerinden manuel
`workflow_dispatch` da kullanılabilir. Mevcut sürüme ait Release yeniden
oluşturulmamalıdır.

**Taşınabilir eski sürümlerden geçiş:** v0.1.1–v0.1.4 taşınabilir EXE sürümlerinin
güncelleyicisi yalnızca taşınabilir EXE varlığıyla çalışır. v0.1.4 Release artık
yalnızca Setup sunduğu için bu kullanıcıların son Setup dosyasını **bir kez
doğrudan indirip kurması gerekir**; eski uygulamanın içindeki güncelleme düğmesi
Setup'a geçiş yapamaz. Yeni kurulu Market gelecek Setup sürümlerini doğrulayarak
kurabilir. Eski taşınabilir EXE dosyaları kullanıcı tarafından gerektiğinde silinebilir;
Setup bunları kullanıcı onayı olmadan silmez.

Eski sürümlere otomatik geçiş yapılmaz. Kurulu Market aynı kullanıcı klasöründe
güncellenir ve Başlat menüsü/masaüstü kısayolları mevcut sürümü açar.

- Deepin tasarımlı açık/koyu tema ve 100 hazır, doğrulanmış Winget uygulaması.
- Sol menünün ilk kategori sırasında **Umay Uygulamaları** yer alır. Bağlı
  GitHub hesabı `uurcanfdn1` üzerindeki herkese açık, Windows kurulum dosyası
  yayınlanmış beş uygulama gösterilir: Hesap Makinesi, Hızlı Komut Paleti,
  Not Defteri, Paint ve Performans. Özel depolar varsayılan katalogda bulunmaz.
- Bu beş programın gerçek uygulama ikonları kaynak depolarından alınarak
  `assets/icons/umay.*.png` dosyalarında saklanır ve Market EXE'sine gömülür.
  Paint ikonu yeni Umay Paint tasarımıyla aynı görseldir. İkonlar bağlantısızken
  de uygulama kartlarında ve detay ekranında görünür.
- Umay uygulamaları için Market, GitHub Releases `latest` API'sinden en son
  kararlı sürümü ve `Setup.exe` dosyasını alır. Dosya SHA-256 özeti ve
  bildirilen boyutu doğrulanmadan çalıştırılmaz. İndirme iptal edilebilir,
  kurulum Windows'ta Inno Setup sessiz moduyla yürütülür ve geçici kurulum
  dosyası işlem sonunda silinir.
- Kurulu Umay uygulamalarının sürümleri Windows Inno Setup kaldırma
  kayıtlarından okunur. GitHub'da daha yüksek bir sürüm yayınlandığında
  **Güncellemeler** ekranında **Güncelle** düğmesi görünür. Umay kategorisindeki
  **GitHub Sürümlerini Yenile** düğmesiyle sürümler tekrar denetlenebilir.
  **Güncellemeleri Denetle** artık GitHub sürümlerini de yeniden sorgular.
  Güncelleme sırasında Market, yalnızca ilgili uygulamanın Windows'a kayıtlı
  kurulum klasöründeki çalışan süreçlerini kapatır, doğrulanmış Setup.exe
  dosyasını çalıştırır, kurulan sürümü kontrol eder ve daha önce açıksa
  uygulamayı tekrar başlatır. Kurulum başarısız olursa eski uygulamayı yeniden
  açmayı dener. Dock güncellenirken önizleme/taşınabilir konumlarda çalışan
  `Umay-Dock.exe` süreçleri de kapatılır; başarılı kurulumda kayıtlı dizindeki
  yeni Dock açılır. Bu önizleme dosyaları diskten silinmez. Diğer uygulamaların
  farklı klasörlerdeki taşınabilir kopyalarına dokunulmaz.
  Bir güncellemenin algılanması için GitHub üzerinde yeni sürüm numarasıyla
  (örneğin v0.2.42) yayınlanmış, SHA-256 özeti bulunan bir Setup.exe gerekir;
  yalnızca kodu depoya göndermek güncelleme oluşturmaz.
  Umay Dock da katalogda yer alır. Dock'un kurulu durumu Windows kaldırma
  kaydı, kurulum dizinindeki ana EXE/DLL ve sürüm bilgisi doğrulanarak
  belirlenir; GitHub'da yalnızca kaynak bulunması bir kurulum sayılmaz.
  Dock 0.2.40 ve üstü gerçekten kuruluysa WinSS ve bağımsız kurulmamış
  Hızlı Komut Paleti "Dock üzerinden yüklü" gösterilir; gömülü bileşenler
  ayrı ayrı kaldırılamaz veya güncellenemez. Bağımsız Palet kurulumu
  varsa kendi sürümü ve kurulum işlemleri korunur.
  Henüz doğrulanmış GitHub Setup Release dosyası olmayan Dock için
  Market kurulum veya güncelleme sunmaz.
  Sürüm etiketi sayısal `v1.2.3` biçiminde olmalıdır ve yayınlanan sürümde
  Windows `*Setup.exe` dosyasının GitHub SHA-256 `digest` bilgisi bulunmalıdır.
  Özel depolar ve henüz yayınlanmamış kaynak kodu paketleri yüklenmez.
  Yeni kurulumlarda koyu tema varsayılandır. Üst çubuktan yapılan açık/koyu
  tema değişikliği Windows kullanıcı ayarları altında
  %LOCALAPPDATA%\UmayMarket\theme.txt dosyasına kaydedilir ve bir sonraki
  açılışta otomatik geri yüklenir. Ayar dosyası silinirse koyu tema kullanılır.
- Önceden edinilmiş 43 marka ikon dosyası EXE içine gömülüdür. Chrome,
  Firefox, Steam, Brave, Spotify ve VLC için renkli marka çizimleri kullanılır;
  diğer bazı marka ikonları tek renkli logolardır. İkonlar artık renkli
  bir zeminle yapay olarak tonlanmadan nötr bir kutucukta görünür. Genişletilen
  katalogdaki diğer markalar renklerine uygun, vektör çizimli harf rozetleriyle
  gösterilir; ikonların görünmesi için internet gerekmez.
- Hazır katalog dışındaki canlı arama sonuçlarında renkli vektör harf rozeti gösterilir.
- Kategoriler, uygulama kartları, detay sayfaları ve paket kimlikleri.
- Detay sayfasında 42 uygulama için toplam 95 gerçek ekran görüntüsü bulunur.
  Görseller yatay galeride gezilebilir ve tıklanarak büyütülebilir. 95 PNG dosyası
  EXE içine gömülüdür; galerinin görüntülenmesi için internet gerekmez.
  Görseli doğrulanamayan uygulamalarda yanıltıcı temsili görüntü gösterilmez.
  Flathub AppStream kaynaklı görüntülerin bir kısmı Linux arayüzünü gösterir;
  Windows sürümü farklı görünebilir.
- Görüntüler yalnızca ilgili uygulamanın detay sayfası açılınca çözülerek
  RAM/GPU dokularına yüklenir. Detay sayfasından geri dönüldüğünde, başka
  sekmeye geçildiğinde veya başka bir uygulamanın detayına girildiğinde
  önceki ekran görüntüleri önbellekten hemen çıkarılır. Tek uygulamanın
  galerisi tutulur; farklı uygulamalar gezildikçe RAM'de birikmez.
- Yerel sonuçlarla birlikte canlı winget araması.
- Yüklü uygulamalar, kullanılabilir güncellemeler ve toplu güncelleme.
- Kurulu uygulamalar winget ID'leri ve adlarıyla eşleştirilir; Windows 32/64-bit
  ve kullanıcı kaldırma kayıtları da okunur. Başlat menüsündeki kullanıcı
  ve sistem kısayollarının gerçek EXE hedefleri kontrol edilir. Microsoft Store
  uygulamaları da kayıtlı paketlerinden taranır. Discord gibi farklı konumlara
  kurulan uygulamalar algılanabilir. Yüklü Uygulamalar bölümünden liste
  yenilenebilir ve tekrar eden uygulamalar tek kartta gösterilir.
- Konsol penceresi açmadan yapılan sıralı yükleme, kaldırma ve güncelleme işlemleri.
- Kartların sağ üst köşesinden birden fazla uygulama seçip tek tıkla toplu kurulum kuyruğuna ekleme.
- Winget'in canlı çıktısından indirme yüzdesi, aktarılan miktar ve kurulum aşaması gösterimi.
  Winget kesin yüzde vermediğinde belirsiz ilerleme animasyonu kullanılır.
- Güncellemeler altındaki İndirilenler ekranında etkin yükleme/güncelleme,
  sıradaki uygulamalar ve bu oturumda tamamlanan/başarısız işlemler gösterilir.
  Bekleyen her işlem tek tek sıradan çıkarılabilir veya bütün bekleyenler
  temizlenebilir. Çalışan winget işlemi onayla iptal edilebilir; kurulum
  başlamışsa bir alt yükleyicinin değişiklikleri geri alınmayabilir.
  İşlemler ancak sırası gelince başlatıldığından kuyruktan çıkarılan
  yazılımlar yüklenmez. İptaller geçmişte ayrıca işaretlenir.
  Alt durum çubuğunda tekrarlanan animasyon yerine yalnızca gerçek yüzde
  bildirildiğinde ilerleme çubuğu gösterilir.
  Yükleme başlatıldığında bu ekran otomatik açılır. Winget indirme miktarını
  bildirdiğinde indirme hızı gerçek aktarılan bayt/zaman farkından hesaplanır;
  miktar gelmezse tahmini hız uydurulmaz. İşlem geçmişi uygulama kapatılınca
  sıfırlanır ve ekrandan elle temizlenebilir.
- Koyu katmanlı kartlar, yumuşak hover vurgusu, kategori etiketleri ve premium afiş.
- Deepin tarzı açık tema (#F3F5F8 sol menü, beyaz ana alan) ve
  üst çubuktaki ay/güneş düğmesiyle anında koyu tema (#18191D / #1F2127).
- 210 piksel yan menü: Popüler Öneriler, Temel Yazılımlar, kategori sayfaları,
  Tüm Kategoriler, Uygulama Güncellemeleri ve Uygulama Yönetimi; mevcut
  İndirilenler sekmesi de korunur.
- Üst bölümde geri/ileri, canlı arama kutusu ve toplu kurulum sepeti.
- Ana vitrinde iki adet 150 piksel tıklanabilir tanıtım afişi, iki sütunlu
  İndirme Sıralaması ve üç öneri kartı; detaylarda özellik kartları.
- Katalog src/catalog_data.rs içinde 100 benzersiz ID, yayıncı, Türkçe özet,
  kategori ve marka rengiyle ayrı tutulur. Katalog beş adet 20'li blok olarak
  Oyun & İletişim, İnternet & Tarayıcı, Multimedya & Tasarım, Geliştirici &
  Ofis ve Sistem & Donanım kategorilerinden oluşur.
- 81–100 arasındaki Sistem & Donanım listesi kullanıcı tarafından sağlandı.
  Güncel kararlı Winget kaynağı MartiCliment.UniGetUI kimliğini bulamadığından
  UniGetUI için doğrulanan Devolutions.UniGetUI paket kimliği kullanıldı.
- 28 Kasım 2026 Winget kaynak kontrolünde Medal için geçerli ID
  MedalB.V.Medal olduğundan kullanıcının eski Medal.Medal kaydı değiştirildi.
  DaVinci Resolve'un resmi Winget kaydı bulunamadığı için bu tek kayıt yerine
  doğrulanmış OpenShot.OpenShot eklendi. DaVinci'nin üçüncü taraf RPC
  yardımcı uygulaması, yanlışlıkla ana uygulama olarak tanıtılmadı.

## Kaynak koddan derleme

Rust MSVC araç zinciri ve Visual Studio C++ Build Tools kurulu Windows bilgisayarda proje klasöründe şu komutu çalıştırın:

GitHub kaynak arşivinde ikili ikonlar `assets/market-assets.part1`–
`part4` parçaları içinde bulunur. Derlemeden önce parçaları sırayla
`assets/market-assets.zip` olarak birleştirip SHA-256 değerini
`6C6BC013553D9A642D43091CEADC0C9B3CE1AEB47D7541C657F5D7265E77E9E3`
ile karşılaştırın ve ZIP'i `assets` klasörüne açın. Ardından
`python tools/restore_assets.py` komutu 95 ekran görüntüsünü
`assets/screenshots/sources.json` içindeki özgün HTTPS kaynaklarından
geri yükler. GitHub Actions bu adımları otomatik uygular.

    cargo +stable-x86_64-pc-windows-msvc build --locked --release --target x86_64-pc-windows-msvc

Derlenen dosya `target\x86_64-pc-windows-msvc\release\umay-market.exe` konumunda bulunur. Kurulum için Inno Setup 6 yüklü Windows bilgisayarda `ISCC.exe installer\setup.iss` komutu kullanılır. Oluşan Setup `dist` klasöründedir. Test için:

    cargo +stable-x86_64-pc-windows-msvc test --release

Kaynak dosyalar: Cargo.toml ve src/main.rs.

Paket ID'lerini yeniden kontrol etmek için (Winget kaynaklarına internet erişimi gerekir):

    python tools/verify_catalog.py

Eski derleme önbelleği ve kaynaklar gerektiğinde `cargo build` ile yeniden oluşturulur.
Dağıtılan çalıştırılabilir dosya Setup'tır; kullanıcı kurulumunda uygulama adı
`Umay Market.exe` olarak sabit tutulur.

## İkon kaynakları

İkon dosyaları assets/icons klasöründedir. Marka işaretlerinin çoğu Simple Icons
projesinden alınmıştır; bazı uygulamalarda üreticinin kendi ikon dosyası veya
resmî web sitesi simgesi kullanılır. Üretim için tools/fetch_icons.py betiği
ikonları indirir ve src/icon_assets.rs dosyasını yeniden oluşturur.

## Ekran görüntüsü kaynakları

Gerçek program arayüzü görselleri Flathub AppStream üzerinden indirilmiştir.
Her uygulamanın Flathub kimliği, görselin özgün URL'si ve varsa açıklaması
`assets/screenshots/sources.json` içinde kayıtlıdır. Kaynak uygulamaların
lisansları ve görsellerin kullanım hakları birbirinden farklı olabilir.
Galeriyi güncellemek için `python tools/fetch_screenshots.py` çalıştırılır;
dosyalar `assets/screenshots/` altına indirilir ve
`src/screenshot_assets.rs` otomatik oluşturulur.
