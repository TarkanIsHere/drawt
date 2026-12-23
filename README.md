<p align="center">
  <img src="docs/images/drawt.png" width="84" alt="">
</p>
<h1 align="center">Drawt</h1>
<p align="center">
  Mac’te çizim yapmak ve not almak için sonsuz bir tuval.<br>
  Çizimlerin Mac’inde otomatik kaydedilir. Her açılışta kaldığın yerden devam edersin.
</p>
<p align="center">
  <strong><a href="https://github.com/TarkanIsHere/drawt/raw/refs/heads/main/Drawt-macOS-arm64.zip">Drawt’ı indir · v0.2.0</a></strong> · macOS · Apple Silicon · ZIP (5,3 MB)
</p>

![Drawt’ın açık temasında noktalı tuvale çizilmiş yelkenli, deniz feneri ve kıyı rotası](docs/images/kiyi-rotasi.png)

## Kurulum

1. [ZIP dosyasını indir](https://github.com/TarkanIsHere/drawt/raw/refs/heads/main/Drawt-macOS-arm64.zip) ve Finder’da çift tıklayarak aç.
2. `Drawt.app` dosyasını **Uygulamalar** klasörüne sürükle.
3. Drawt’ı aç. Hazır paketi kullanmak için Rust veya Xcode kurman gerekmez.

Hazır paket yalnızca Apple Silicon (M serisi) Mac’lerde çalışır. Intel Mac ve Windows için hazır paket yoktur.

> [!NOTE]
> Paket yerel olarak imzalandı. Apple Developer ID imzası ve Apple noter onayı yok. macOS geliştiriciyi doğrulayamadığını bildirirse yalnızca kaynağa güveniyorsan [Apple’ın yönergelerini](https://support.apple.com/tr-tr/102445) izle.

## İlk çizimin

- **Çiz ve not ekle.** Kalem için `P`, fırça için `B`, fosforlu kalem için `M` tuşuna bas. Bir yere not düşmek için `T` ile tuvale tıkla. Yazmayı ⌘Enter ile bitir.
- **Tuvali düzenle.** Sonsuz tuvalde boşluk tuşunu basılı tutarak sürükle. Sabit boyutta çalışmak için üst çubuktan 1600 × 1000 piksellik sayfaya geç. **Arka plan** menüsünden düz, noktalı, çizgili veya kareli zemin seç.
- **Görsel ekle.** Finder’dan bir veya daha fazla görseli sürükle ya da ⌘V ile yapıştır. Boyutunu değiştirmek için `V` ile tek bir görsel seçip sağ alt köşesinden sürükle.
- **Birlikte taşı.** `Q` ile nesnelerin çevresine kement çiz. Seçimi başka bir sekmeye kopyaladığında öğeleri ayrı ayrı düzenleyebilirsin.
- **Paylaş.** ⌘0 ile çizimi ekrana sığdır. **Dışa aktar** menüsünden PNG veya JPEG seç. Karelerin, noktaların ya da çizgilerin çıktıda görünmesi için **Deseni dahil et** seçeneğini işaretle.

| Koyu tema ve dışa aktarma | Kareli tuval ve renk paleti |
| :---: | :---: |
| [![Satürn çizimi ve PNG ile JPEG seçeneklerini gösteren dışa aktarma menüsü](docs/images/gece-gozlemi.png)](docs/images/gece-gozlemi.png) | [![Kareli zeminde dört fırça örneği ve HEX ve RGB alanlarını gösteren renk paleti](docs/images/renk-paleti.png)](docs/images/renk-paleti.png) |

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
| Yeni satır, metni bitir, değişiklikten vazgeç | Enter, ⌘Enter, Esc |

| Düzenleme ve gezinme | Kısayol |
| --- | --- |
| Tüm nesneleri seç | ⌘A |
| Kopyala, kes, yapıştır, çoğalt | ⌘C, ⌘X, ⌘V, ⌘D |
| Seçimi sil | Delete |
| Geri al, yinele | ⌘Z, ⇧⌘Z |
| Tuvali kaydır | H, boşluk tuşuyla sürükleme veya iki parmakla kaydırma |
| Yakınlaştır, uzaklaştır | İki parmakla kıstırma hareketi veya ⌘+ ve ⌘− |
| İçeriği ekrana sığdır | ⌘0 |
| Yeni sekme aç, son kapatılanı geri getir | ⌘T, ⇧⌘T |
| Sekmeyi adlandır | Adına çift tıkla veya F2’ye bas, ardından Enter |
| Sekme değiştir | ⌘1–9 veya Control + Tab |
| Sekmeyi kapat | ⌘W (son sekmede pencereyi kapatır) |
| PNG, JPEG olarak dışa aktar | ⌘S, ⇧⌘S |

</details>

## Kayıt ve yedekleme

Drawt açık sekmeleri ve son 10 kapalı sekmeyi otomatik olarak şu dosyaya kaydeder.

```text
~/Library/Application Support/Drawt/oturum.json
```

Düzenlenebilir bir yedek almak için Drawt’ı kapat ve `oturum.json` dosyasını kopyala. Finder’da ⇧⌘G ile klasöre gidebilirsin. Geri alma geçmişi yalnızca oturum boyunca tutulur.

<details>
<summary><strong>Dosya biçimleri, çıktı sınırları ve kullanım ipuçları</strong></summary>

- **Görseller.** PNG, JPEG, GIF, WebP, TIFF ve BMP desteklenir. Finder’dan eklenen her dosya en fazla 128 MB olabilir. Büyük görsellerin uzun kenarı içe aktarılırken 4096 piksele indirilir.
- **Renkler.** Palete altı haneli HEX veya 0–255 arası RGB değerleri girebilirsin. Tab ile alan değiştir, Enter ile uygula. Damlalık çizimin çıktıda görünecek rengini alır.
- **Pano.** Drawt son kopyaladığın nesneleri aynı oturum içinde düzenlenebilir tutar. Diğer uygulamalara yapıştırmak için panoya şeffaf PNG yazar.
- **Sabit sayfa.** Sayfa dışındaki nesneler gizlenir. Sonsuz tuvale dönünce tekrar görünürler. Tuvali temizlemek, sayfa dışındakiler dahil etkin sekmedeki tüm nesneleri kaldırır.
- **Dışa aktarma.** Sonsuz tuvalde çıktı tüm çizimi kapsar. Koyu tema ve seçim çerçeveleri çıktıya eklenmez. Zemin beyazdır. Uzun kenar en fazla 8192 pikseldir. Ölçeklendirmeden sonra 42 megapikseli aşan çıktılar kaydedilemez.
- **Silgi.** Silgi izleri çizim sırasına kaydedilir. Daha önce sildiğin bir nesneyi taşırsan silgi izi aynı konumda kalır.
- **Metin.** Drawt, Mac’in sistem yazı tipini kullanır. Türkçe ve Latin alfabesiyle yazılan metinler için tasarlanmıştır. Emoji ve karmaşık yazı sistemlerinin desteği sınırlıdır.
- **Eski kayıtlar.** `oturum.json` yoksa Drawt eski `tuval.json` dosyasını ilk sekmede açar. Eski dosya değişmez.

</details>

## Kaynaktan çalıştırma

macOS’te Xcode, Cargo ve 2024 Edition destekli bir Rust derleyicisi gerekir. Drawt arayüz için GPUI 0.3, çizim ve dışa aktarma için tiny-skia kullanır. Metal gölgelendiricileri uygulama çalışırken derlenir.

```sh
git clone https://github.com/TarkanIsHere/drawt.git
cd drawt
cargo test --release --locked
cargo run --release --locked
```

<details>
<summary><strong>Uygulamayı paketleme ve arayüz testi</strong></summary>

Yerel uygulamayı yeniden paketlemeden önce açık Drawt penceresini kapat. Uygulama simgesi Swift ile üretilir.

```sh
./package.sh
open Drawt.app
```

Apple Silicon bir Mac’te `./package.sh --dist` komutu dağıtım ZIP’ini oluşturur, arşivi açıp uygulama imzasını doğrular ve proje kökündeki `Drawt-macOS-arm64.zip` dosyasını yeniler. README’deki indirme bağlantısı bu dosyayı kullandığı için yeni sürümde ZIP’i de güncelle.

Arayüz testini kişisel çizimlerinden ayrı, boş bir klasörde çalıştırmak için aşağıdaki komutları kullan.

```sh
qa=$(mktemp -d)
DRAWT_VISUAL_TEST="$qa" DRAWT_DATA_DIR="$qa" cargo run --release --locked --features visual-test
open "$qa"
```

Test açık ve koyu temada ekran görüntüleri üretir. Dar pencereyi denemek için yeni bir geçici klasör oluşturup çalıştırma komutunun başına `DRAWT_SMALL=1` ekle.

</details>
