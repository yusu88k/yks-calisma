# YKS Çalışma

Kişisel YKS 2028 çalışma uygulaması. Rust + Tauri, çevrimdışı, tek kullanıcı. Hata defteri, optik test çözme, aralıklı tekrar, deneme takibi, rota, Claude köprüsü.

## Kurulum

`target\release\bundle\nsis\YKS-Calisma_0.1.0_x64-setup.exe` dosyasını çalıştır. Başlat menüsünde "YKS-Calisma" olarak çıkar. Verilerin `%APPDATA%\YKSApp` klasöründe durur.

## Günlük kullanım

1. **Bugün**: listeyi tikle (miktar yazarsan kaynağın ilerler). Kötü günde "Minimum gün". Akşam "Günün özeti"ne iki cümle yaz.
2. **Test çözünce**: Kitaplar > kitap > test > Çöz. Kitaptan çöz, şıkları gir (ya da hızlı alana `ABCD_E...` yaz), Bitir. Yanlışlar kırpılıp önüne gelir, B/D/Ş/Z etiketini bas.
3. **Kitaptan değil de defterden yanlış**: Hata defteri > + Hata kaydı (fotoğraf opsiyonel).
4. **Her gün**: Tekrar ekranı (günü gelen yanlışlar, cevap gizli).
5. **Haftada bir**: Yanlışlardan deneme + Claude köprüsü > Haftalık rapor > kopyala > Claude'a yapıştır > cevabı Planı içe al'a yapıştır.

Kısayollar: `g` sonra `b` bugün, `h` hatalar, `t` tekrar, `k` kitaplar, `d` denemeler, `o` odak, `a` analiz, `c` Claude. Optikte `↑ ↓` ve `A-E`/`1-5`.

## Telefon

1. `YKS-Calisma.apk` dosyasını telefona at (USB, Drive ya da kendine WhatsApp), aç, "bilinmeyen kaynaklara izin ver" de, kur.
2. PC'de **Eşitleme > Telefonla eşitlemeyi aç**. Windows ağ izni sorarsa **Özel ağlar** için izin ver.
3. Telefonda **Eşitleme** ekranına PC'deki adresi ve 6 haneli kodu yaz, **Şimdi eşitle**. İlk seferde her şey (PDF'ler dahil) telefona iner.
4. Okulda telefonda gir (tik, soru takibi, hata kaydı, tekrar). Eve gelince aynı Wi-Fi'de tekrar eşitle.

## Yeni kitap

Uygulamada kitabı ekleyip Sayfa editöründe kutuları sürükleyerek çiz, cevap anahtarını yaz.

## Yedek

Ayarlar > Yedek (JSON + SQLite). Tam yedek: `%APPDATA%\YKSApp` klasörünü kopyala.

## Geliştirici

Kısaca:

```
npm install
araclar\vs.cmd cargo test -p yks_core     # çekirdek testleri
araclar\vs.cmd npx tauri dev              # geliştirme
araclar\vs.cmd npx tauri build            # kurulum dosyası
araclar\vs.cmd cargo build -p yks --release   # CLI: target\release\yks.exe
```

## Lisans

© Yusuf Ziya Ayabakan, tüm hakları saklıdır. Yapay zeka destekli geliştirildi. Kitap PDF'leri ve kişisel veriler repoda yoktur.
