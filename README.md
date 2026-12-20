# Drawt 0.2.0

Drawt, Mac’te hızlı çizim ve not almak için Rust ve GPUI ile geliştirilmiş bir uygulamadır.

**[Drawt’ı indir · macOS · Apple Silicon (M serisi)](https://github.com/TarkanIsHere/drawt/raw/refs/heads/main/Drawt-macOS-arm64.zip)**

## Kurulum

1. Yukarıdaki ZIP’i indir ve Finder’da çift tıkla. Tüm projeyi indirdiysen ana klasördeki `Drawt-macOS-arm64.zip` dosyasını aç.
2. `Drawt.app` dosyasını **Uygulamalar** klasörüne sürükle.
3. Drawt’ı aç. Rust veya Xcode kurman gerekmez.

Bu paket Apple Silicon işlemcili Mac’ler içindir. Intel Mac ve Windows için hazır paket bulunmuyor. Çizimler kendi Mac’inde saklanır.

Paket yerel olarak imzalanmıştır. Apple Developer ID imzası ve Apple noter onayı yoktur. macOS geliştiriciyi doğrulayamadığını bildirirse yalnızca kaynağa güveniyorsan [Apple’ın açılış yönergelerini](https://support.apple.com/tr-tr/102445) izle.

## Kullanım

| İşlem | Kısayol |
| --- | --- |
| Yeni sekme, son kapatılan sekmeyi geri getir | ⌘T, ⇧⌘T |
| Sekmeyi adlandır | Adına çift tıkla veya F2, sonra Enter |
| Sekme değiştir | ⌘1–9 veya Control + Tab |
| Aktif sekmeyi kapat | Sekmedeki × veya ⌘W (son sekmede pencereyi kapatır) |
| Kementle seç | Q ile nesnelerin etrafını çiz |
| Seçime nesne ekle veya çıkar | V ile Shift + tıkla |
| Tüm nesneleri seç | ⌘A |
| Kopyala, kes, yapıştır, çoğalt | ⌘C, ⌘X, ⌘V, ⌘D |
| Tuvalden renk örnekle | I ile tıkla |
| Kalem, fırça, fosforlu kalem, silgi | P, B, M, E |
| Çizgi, ok, dikdörtgen, daire | L, A, R, O |
| Kare, tam daire veya açısı sabit çizgi | Shift ile sürükle |
| Seç ve taşı | V |
| Tuvali kaydır | H, boşluk ile sürükle veya iki parmakla kaydır |
| Yakınlaştır ve uzaklaştır | İki parmakla kıstır, ⌘+ veya ⌘− |
| İçeriği ekrana sığdır | ⌘0 |
| Metin ekle veya düzenle | T ile tıkla ya da seçim aracıyla metne çift tıkla |
| Yeni satır, metni bitir, değişiklikten vazgeç | Enter, ⌘Enter, Esc |
| Görsel veya metin yapıştır | ⌘V |
| Seçimi sil | Delete |
| Geri al ve yinele | ⌘Z ve ⇧⌘Z |
| PNG ve JPEG kaydet | ⌘S ve ⇧⌘S |

## Yeni araçlar

- Kement, çevrelediğin veya çizgisine değdiğin nesneleri seçer. Seçimi taşıyabilir, çoğaltabilir ve diğer sekmelere yapıştırabilirsin. Son kopyalanan nesneler açık Drawt oturumunda düzenlenebilir kalır. Diğer uygulamalar için panoya şeffaf PNG yazılır.
- Palet simgesine tıklayarak renk alanı ve ton şeridinden seçim yap. Altı haneli HEX veya 0–255 arası RGB değerleri de girebilirsin. Tab ile alan değiştir, Enter ile uygula. Damlalık çizimin çıktı rengini örnekler.
- Sekme şeridinin sağındaki **Arka plan** menüsünde düz, noktalı, çizgili ve kareli seçenekleri bulunur. **Dışa aktar** menüsündeki **Deseni dahil et** seçeneği bu deseni PNG ve JPEG çıktılarına ekler.
- Finder’dan PNG, JPEG, GIF, WebP, TIFF veya BMP görsellerini doğrudan tuvale sürükle. Birden fazla görsel birlikte eklenebilir. Tek bir görseli V ile seçip sağ alt köşesinden boyutlandırabilirsin. Dosya başına üst sınır 128 MB.

## Kayıt ve çıktı

- Açık sekmeler ve son 10 kapalı sekme `~/Library/Application Support/Drawt/oturum.json` dosyasına otomatik kaydedilir. Bu dosya yoksa eski `tuval.json` ilk sekme olarak açılır. Eski dosya değiştirilmez. Düzenlenebilir yedek için uygulamayı kapatıp bu dosyayı kopyala. Geri alma geçmişi oturum boyunca tutulur.
- Üstteki tuval düğmesi, sonsuz alan ve 1600 × 1000 piksel sabit sayfa arasında geçiş yapar. Sabit görünüm sayfa dışındaki öğeleri saklar. Temizleme, etkin sekmede sayfa dışındakiler dahil tüm nesneleri kaldırır.
- Sonsuz tuval çıktısı nesnelerin sınırlarını kapsar. Seçim çerçeveleri ve koyu tema çıktıya eklenmez. Çıktı beyaz zeminlidir. Siyah ve beyaz mürekkep ekranda koyu temaya uyarlanır.
- Büyük görsellerin uzun kenarı yapıştırılırken 4096 piksele indirilir. Çıktı uzun kenarı en fazla 8192 pikseldir. 42 megapiksel üzerindeki çıktılar sınırlandırılır.
- Silgi tuvalde üzerinden geçtiği alanı temizler. Silgi izleri de çizim sırasına kaydedilir. Önceden silinen bir nesneyi taşırsan silgi izi aynı konumda kalır.
- Notlar Mac’in yerel yazı tipinden çizilir. Türkçe ve Latin metinler için tasarlanmıştır. Emoji ve karmaşık yazı sistemlerinin desteği sınırlıdır.

## Geliştirme

Rust 2024, Cargo ve Xcode gerektirir. Arayüz ve pencere olayları GPUI 0.3, 2B çizim ve dosya çıktısı tiny-skia ile çalışır. Metal gölgelendiricileri çalıştırma sırasında derlenir. Swift yalnızca macOS simgesini üretir.

```sh
cd ~/Desktop/drawt
export PATH="$HOME/.cargo/bin:$PATH"
cargo test --release --locked
./package.sh
open Drawt.app
```

Yerel uygulamayı yeniden paketlemeden önce açık Drawt penceresini kapat. Paylaşım ZIP’ini güncellemek için Apple Silicon bir Mac’te `./package.sh --dist` çalıştır. Komut yalnızca uygulamayı arşivler, ZIP’i açıp imzayı doğrular ve proje kökündeki `Drawt-macOS-arm64.zip` dosyasını yeniler. ZIP’i kaynak kodla birlikte commit’e ekle.

İzole görsel test için boş bir klasörde açık ve koyu görünümü üret.

```sh
qa=$(mktemp -d)
DRAWT_VISUAL_TEST="$qa" DRAWT_DATA_DIR="$qa" cargo run --release --locked --features visual-test
echo "$qa"
```

`DRAWT_SMALL=1` ile dar pencere denetimi yapılabilir. Kaynakla birlikte `PRODUCT.md`, `DESIGN.md` ve `.impeccable/surfaces/` tasarım kayıtlarını sürüm kontrolüne alabilirsin.
