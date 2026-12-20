# Drawt • macOS

Çizim alanı her iki temada da pencerenin merkezinde. Yerel pencere düğmeleri için 88 birim ayrılır. İlk şerit belge işlemlerini, ikinci şerit seçili araç veya nesneyi düzenler. Solda seçim ve taşıma, serbest çizim, şekiller ve metin grupları yer alır. Alt şerit kayıt durumunu ve yakınlaştırmayı gösterir.

Arayüz sistem yazı tipini kullanır. 13 punto denetim metni, 12 punto durum metni, 18 punto uygulama adı. Seçili araç, vurgu rengi ve zemin dolgusu ile belirtilir. Koyu temada kâğıt ve nötr mürekkep birlikte değişir. Görsel çıktı açık kâğıda göre oluşturulur.

Araç simgeleri src/ui.rs içinde özgün, 24 birimlik SVG yollarıdır. Uygulama simgesi macos/icon.swift içindeki aynı el yazısı d işaretinden üretilir. Harici görsel kullanılmaz.

GPUI görüntü denetimi 1110 × 740 ve 815 × 618 pencere boyutlarında gerçekleştirildi. İlk kontrolde eksik arayüz metinleri GPUI platformunun font-kit özelliği açılarak giderildi. Türkçe not, seçim, dışa aktarma menüsü, renk ve kalınlık kontrolleri iki temada denetlendi.
