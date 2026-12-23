<p align="center">
  <img src="docs/images/drawt.png" width="84" alt="">
</p>
<h1 align="center">Drawt</h1>
<p align="center">
  Windows ve macOS’te çizim yapmak ve not almak için sonsuz bir tuval.<br>
  Drawt çizimlerini bilgisayarına otomatik olarak kaydeder. Her açılışta kaldığın yerden devam edersin.
</p>
<p align="center">
  <strong><a href="https://github.com/TarkanIsHere/drawt/releases/download/v0.2.0/Drawt-Windows-x64.zip">Windows x64 için indir</a></strong>
  ·
  <strong><a href="https://github.com/TarkanIsHere/drawt/releases/download/v0.2.0/Drawt-macOS-arm64.zip">macOS Apple Silicon için indir</a></strong>
  <br>
  <a href="https://github.com/TarkanIsHere/drawt/releases/tag/v0.2.0">v0.2.0 sürüm notları</a>
</p>

![Drawt’ın açık temasında noktalı tuvale çizilmiş yelkenli, deniz feneri ve kıyı rotası](docs/images/kiyi-rotasi.png)

## Kurulum

### Windows x64

1. [Windows ZIP’ini indir](https://github.com/TarkanIsHere/drawt/releases/download/v0.2.0/Drawt-Windows-x64.zip).
2. Dosya Gezgini’nde ZIP’e sağ tıkla ve **Tümünü Ayıkla** seçeneğini kullan.
3. Çıkardığın klasördeki `Drawt.exe` dosyasını aç. Kurulum gerekmez.

Paket dijital olarak imzalanmadığı için Windows yayıncıyı doğrulayamadığını bildirebilir.

### macOS · Apple Silicon

1. [macOS ZIP’ini indir](https://github.com/TarkanIsHere/drawt/releases/download/v0.2.0/Drawt-macOS-arm64.zip) ve Finder’da çift tıklayarak aç.
2. `Drawt.app` dosyasını **Uygulamalar** klasörüne sürükle ve aç.

Paket M serisi Mac’ler için yerel olarak imzalandı. Apple Developer ID imzası ve Apple noter onayı yok. macOS geliştiriciyi doğrulayamadığını bildirirse yalnızca kaynağa güveniyorsan [Apple’ın yönergelerini](https://support.apple.com/tr-tr/102445) izle.

## İlk çizimin

- **Çiz ve not ekle.** Kalem için `P`, fırça için `B`, fosforlu kalem için `M` tuşuna bas. Bir yere not düşmek için `T` ile tuvale tıkla. Yazmayı Windows’ta `Ctrl+Enter`, macOS’te `⌘Enter` ile bitir.
- **Tuvali düzenle.** Sonsuz tuvalde boşluk tuşunu basılı tutarak sürükle. Sabit boyutta çalışmak için üst çubuktan 1600 × 1000 piksellik sayfaya geç. **Arka plan** menüsünden düz, noktalı, çizgili veya kareli zemin seç.
- **Görsel ekle.** Görselleri tuvale sürükle ya da Windows’ta `Ctrl+V`, macOS’te `⌘V` ile yapıştır. Boyutunu değiştirmek için `V` ile tek bir görsel seçip sağ alt köşesinden sürükle.
- **Birlikte taşı.** `Q` ile nesnelerin çevresine kement çiz. Seçimi başka bir sekmeye kopyaladığında öğeleri ayrı ayrı düzenleyebilirsin.
- **Paylaş.** Çizimi ekrana sığdırmak için Windows’ta `Ctrl+0`, macOS’te `⌘0` kullan. **Dışa aktar** menüsünden PNG veya JPEG seç. Karelerin, noktaların ya da çizgilerin çıktıda görünmesi için **Deseni dahil et** seçeneğini işaretle.

| Koyu tema ve dışa aktarma | Kareli tuval ve renk paleti |
| :---: | :---: |
| [![Satürn çizimi ve PNG ile JPEG seçeneklerini gösteren dışa aktarma menüsü](docs/images/gece-gozlemi.png)](docs/images/gece-gozlemi.png) | [![Kareli zeminde dört fırça örneği ve HEX/RGB alanlarını gösteren renk paleti](docs/images/renk-paleti.png)](docs/images/renk-paleti.png) |

<details>
<summary><strong>Klavye kısayolları</strong></summary>

| Araç | Kısayol |
| --- | --- |
| Kalem, fırça, fosforlu kalem, silgi | P, B, M, E |
| Çizgi, ok, dikdörtgen, daire | L, A, R, O |
| Kare, tam daire veya sabit açılı çizgi | Shift basılıyken sürükle |
| Kalınlığı azalt, artır | `[`, `]` |
| Tuvalden renk al | I tuşuna basıp tıkla |
| Seç ve taşı | V |
| Seçime nesne ekle veya seçimden çıkar | Seçim aracıyla Shift + tık |
| Kementle seç | Q |
| Metin ekle veya düzenle | T ile tıkla veya seçim aracıyla metne çift tıkla |
| Yeni satır, metni bitir, değişiklikten vazgeç | Enter, Ctrl+Enter (Mac’te ⌘Enter), Esc |

| Düzenleme ve gezinme | Windows | macOS |
| --- | --- | --- |
| Tüm nesneleri seç | Ctrl+A | ⌘A |
| Kopyala, kes, yapıştır | Ctrl+C, Ctrl+X, Ctrl+V | ⌘C, ⌘X, ⌘V |
| Çoğalt | Ctrl+D | ⌘D |
| Seçimi sil | Delete | Delete |
| Geri al, yinele | Ctrl+Z, Ctrl+Shift+Z | ⌘Z, ⇧⌘Z |
| Tuvali kaydır | H veya boşlukla sürükle | H, boşlukla sürükle veya iki parmakla kaydır |
| Yakınlaştır, uzaklaştır | Ctrl ve +/− veya fare tekerleği | ⌘+ ve ⌘− veya iki parmakla kıstır |
| İçeriği ekrana sığdır | Ctrl+0 | ⌘0 |
| Yeni sekme aç, son kapatılanı geri getir | Ctrl+T, Ctrl+Shift+T | ⌘T, ⇧⌘T |
| Sekmeyi adlandır | F2 veya adına çift tıkla | F2 veya adına çift tıkla |
| Sekme değiştir | Ctrl+1–9 veya Ctrl+Tab | ⌘1–9 veya Control + Tab |
| Sekmeyi kapat (son sekmede pencere kapanır) | Ctrl+W | ⌘W |
| PNG, JPEG olarak dışa aktar | Ctrl+S, Ctrl+Shift+S | ⌘S, ⇧⌘S |

</details>

## Kayıt ve yedekleme

Drawt açık sekmeleri ve son 10 kapalı sekmeyi otomatik kaydeder.

| Sistem | Oturum dosyası |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Drawt\oturum.json` |
| macOS | `~/Library/Application Support/Drawt/oturum.json` |

Düzenlenebilir bir yedek almak için Drawt’ı kapat ve `oturum.json` dosyasını kopyala. Geri alma geçmişi yalnızca oturum boyunca tutulur.

<details>
<summary><strong>Dosya biçimleri, çıktı sınırları ve kullanım ipuçları</strong></summary>

- **Görseller.** PNG, JPEG, GIF, WebP, TIFF ve BMP desteklenir. Sürükleyerek eklenen her dosya en fazla 128 MB olabilir. Büyük görsellerin uzun kenarı içe aktarılırken 4096 piksele indirilir.
- **Renkler.** Palete altı haneli HEX veya 0–255 arası RGB değerleri girebilirsin. Tab ile alan değiştir, Enter ile uygula. Damlalık çizimin çıktıda görünecek rengini alır.
- **Pano.** Drawt son kopyaladığın nesneleri aynı oturum içinde düzenlenebilir tutar. Diğer uygulamalara yapıştırmak için panoya şeffaf PNG yazar.
- **Sabit sayfa.** Sayfa dışındaki nesneler gizlenir. Sonsuz tuvale dönünce tekrar görünürler. Tuvali temizlemek, sayfa dışındakiler dahil etkin sekmedeki tüm nesneleri kaldırır.
- **Dışa aktarma.** Sonsuz tuvalde çıktı tüm çizimi kapsar. Koyu tema ve seçim çerçeveleri çıktıya eklenmez. Zemin beyazdır. Uzun kenar en fazla 8192 pikseldir. Ölçeklendirmeden sonra 42 megapikseli aşan çıktılar kaydedilemez.
- **Silgi.** Silgi izleri çizim sırasına kaydedilir. Daha önce sildiğin bir nesneyi taşırsan silgi izi aynı konumda kalır.
- **Metin.** Drawt sistem yazı tipini kullanır. Türkçe ve Latin alfabesiyle yazılan metinler için tasarlanmıştır. Emoji ve karmaşık yazı sistemlerinin desteği sınırlıdır.
- **Eski kayıtlar.** `oturum.json` yoksa Drawt eski `tuval.json` dosyasını ilk sekmede açar. Eski dosya değişmez.

</details>

## Kaynaktan çalıştırma

Drawt arayüz için GPUI 0.3, çizim ve dışa aktarma için tiny-skia kullanır. Derlemek için Cargo ve 2024 Edition destekli bir Rust derleyicisi gerekir.

- **Windows x64** için Rust’ın MSVC araç zincirini, Visual Studio Build Tools içindeki C++ masaüstü geliştirme araçlarını ve Windows SDK’yı (`fxc.exe` dahil) kur.
- **macOS** için Xcode’u kur. Metal gölgelendiricileri uygulama çalışırken derlenir.

```sh
git clone https://github.com/TarkanIsHere/drawt.git
cd drawt
cargo test --release --locked
cargo run --release --locked
```

<details>
<summary><strong>Uygulamayı paketleme ve arayüz testi</strong></summary>

**Windows x64** paketini oluşturmak için [Windows x64 iş akışını](https://github.com/TarkanIsHere/drawt/actions/workflows/windows.yml) elle çalıştırabilirsin. İş akışı birim testlerini çalıştırır, ZIP’ten çıkardığı uygulamayı açıp kapatır ve arayüzü test eder. Başarılı çalışmanın `Drawt-Windows-x64` çıktısı dağıtım ZIP’ini içerir. GitHub Releases’a yükleme ayrı bir adımdır.

**macOS** paketini oluşturmak için önce açık Drawt penceresini kapat. Uygulama simgesi Swift ile üretilir.

```sh
./package.sh
open Drawt.app
```

Apple Silicon bir Mac’te `./package.sh --dist` komutu dağıtım ZIP’ini oluşturur, arşivi açıp uygulama imzasını doğrular ve proje kökündeki `Drawt-macOS-arm64.zip` dosyasını yeniler. Yeni sürüm yayımlarken iki ZIP’i de GitHub Releases’a yükle ve README’deki sürüm bağlantılarını güncelle.

macOS’te arayüz testini kişisel çizimlerinden ayrı, boş bir klasörde çalıştırmak için aşağıdaki komutları kullan.

```sh
qa=$(mktemp -d)
DRAWT_VISUAL_TEST="$qa" DRAWT_DATA_DIR="$qa" cargo run --release --locked --features visual-test
open "$qa"
```

Test açık ve koyu temada ekran görüntüleri üretir. Dar pencereyi denemek için yeni bir geçici klasör oluşturup çalıştırma komutunun başına `DRAWT_SMALL=1` ekle.

</details>
