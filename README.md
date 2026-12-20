# Drawt 0.1.0

Mac için Rust ve GPUI ile geliştirilmiş çizim ve not uygulaması. Finder’da **Drawt.app** dosyasına çift tıkla. İlk açılışta boş bir sonsuz tuval gelir. Sonrasında en son çalışma ve görünüm yüklenir.

## Kullanım

| İşlem | Kısayol |
| --- | --- |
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

Rengi ve boyutu üst şeritten seç. Görseli yapıştırdıktan sonra sürükleyebilir, sağ alt köşesinden orantılı boyutlandırabilirsin. Finder’dan kopyalanan birden çok dosyanın ilki kullanılır.

## Kayıt ve çıktı

- Tek çalışma otomatik olarak `~/Library/Application Support/Drawt/tuval.json` konumuna kaydedilir. Düzenlenebilir yedek için uygulamayı kapatıp bu dosyayı kopyala. Geri alma geçmişi oturum boyunca tutulur.
- Üstteki tuval düğmesi, sonsuz alan ve 1600 × 1000 piksel sabit sayfa arasında geçiş yapar. Sabit görünüm sayfa dışındaki öğeleri saklar. Temizleme iki görünümdeki tüm nesneleri kaldırır.
- Sonsuz tuval çıktısı nesnelerin sınırlarını kapsar. Kılavuz noktaları, seçim ve koyu tema çıktıya eklenmez. Çıktı beyaz zeminlidir. Siyah ve beyaz mürekkep ekranda koyu temaya uyarlanır.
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

Paketleme öncesi açık uygulamayı kapat. Yerel paket bu Mac için geçici imzayla oluşturulur. Başka bir Mac’e dağıtım için Developer ID imzası ve Apple onayı ayrıca hazırlanmalıdır.

İzole görsel test için boş bir klasörde açık ve koyu görünümü üret.

```sh
qa=$(mktemp -d)
DRAWT_VISUAL_TEST="$qa" DRAWT_DATA_DIR="$qa" cargo run --release --locked --features visual-test
echo "$qa"
```

`DRAWT_SMALL=1` ile dar pencere denetimi yapılabilir. Kaynakla birlikte `PRODUCT.md`, `DESIGN.md` ve `.impeccable/surfaces/` tasarım kayıtlarını sürüm kontrolüne alabilirsin.
