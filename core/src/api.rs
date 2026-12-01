//! Tek giris noktasi: calistir(komut, veri). Arayuz (Tauri), CLI ve yapay zeka ajanlari ayni komutlari kullanir.
use crate::db::{t, Db};
use crate::util::*;
use crate::*;
use anyhow::{anyhow, Result};
use serde_json::{json, Value};

/// (komut, aciklama, ornek veri)
pub const KOMUTLAR: &[(&str, &str, &str)] = &[
    // genel
    ("komutlar", "Tüm komutları listeler", "{}"),
    ("ayarlar", "Tüm ayarlar (varsayılanlarla birleşik)", "{}"),
    ("ayar_kaydet", "Bir ayarı değiştirir", r#"{"anahtar":"ceza_orani","deger":3}"#),
    ("veri_dizini", "Veri klasörü yolları", "{}"),
    ("sema", "Veritabanı tabloları ve kolonları", "{}"),
    ("sql_oku", "Salt-okunur SQL (SELECT/WITH)", r#"{"sql":"SELECT * FROM hata LIMIT 5"}"#),
    ("liste", "Genel tablo listesi", r#"{"tablo":"kalip","nerede":{"ders":"Matematik"},"limit":50}"#),
    ("getir", "Tek kayıt", r#"{"tablo":"kaynak","id":1}"#),
    ("kaydet", "Genel ekle/güncelle (id varsa günceller)", r#"{"tablo":"takvim","veri":{"baslik":"Okul sınav haftası","tur":"sinav_haftasi","bas":"2026-12-07","bit":"2026-12-11","mod":"sinav"}}"#),
    ("sil", "Genel silme", r#"{"tablo":"gorev","id":3}"#),
    // bugun
    ("bugun", "Bugün ekranı: görevler, zincir, tekrarlar, öneriler", r#"{"tarih":"2026-11-16"}"#),
    ("gorev_tik", "Görevi tikle/geri al (miktar kaynağa ilerleme yazar)", r#"{"id":1,"miktar":3}"#),
    ("gorev_ekle", "Güne görev ekle", r#"{"baslik":"10 paragraf sorusu","kaynak_id":4}"#),
    ("gun_mod", "Gün modu: normal/sinav/hasta/tatil (null = otomatik)", r#"{"mod":"sinav"}"#),
    ("minimum_gun", "Minimum gün işaretini aç/kapat", "{}"),
    ("gun_ozet", "Günün özetini yaz", r#"{"ozet":"Fonksiyonlar 3 video, bileşke kafa karıştırdı"}"#),
    ("zincir", "Zincir durumu", "{}"),
    ("gun_gecmisi", "Son N günün ısı haritası", r#"{"gun":90}"#),
    // kaynak & rota
    ("kaynaklar", "Kaynaklar + tempo", r#"{"hepsi":true}"#),
    ("kaynak_detay", "Kaynak, konular, ilerleme, 30 günlük seri", r#"{"id":1}"#),
    ("ilerleme_ekle", "İlerleme (miktar ya da yeni konum)", r#"{"kaynak_id":1,"miktar":4}"#),
    ("konu_toplu_ekle", "Satır satır konu ekle (# ile tema)", r##"{"kaynak_id":1,"satirlar":"# Tema 3\nAlgoritma\nİstatistik"}"##),
    ("konu_durum", "Konu kutusu (vdk/soru/tekrar)", r#"{"id":2,"alan":"soru"}"#),
    ("soru_kaydi_ekle", "Hızlı doğru/yanlış kaydı (paragraf fasikülü vb.), ilerleme:true kaynağa +1", r#"{"ders":"Paragraf","kaynak_id":4,"soru":30,"dogru":28,"yanlis":2,"sure_dk":35,"ilerleme":true}"#),
    ("soru_kaydi_ozet", "Soru takibi: ders bazında başarı %, net serisi, 7/30 gün özeti", r#"{"ders":"Paragraf","gun":90}"#),
    ("rota", "Yol haritası: aşamalar, kaynak çubukları, olaylar", "{}"),
    ("takvim", "Tarih aralığının takvim verisi", r#"{"bas":"2026-11-01","bit":"2026-11-30"}"#),
    // kitap
    ("kitaplar", "Kitap listesi + istatistik", "{}"),
    ("kitap_ekle", "Kitap ekle (pdf_yolu kopyalanır)", r#"{"ad":"Rehber Orijinal","ders":"Matematik","pdf_yolu":"C:/.../kitap.pdf"}"#),
    ("kitap_paketi_ice_al", "Kitap paketi JSON'u içe al (docs/KITAP_PAKETI.md)", r#"{"yol":"kitap-paketleri/rehber/paket.json"}"#),
    ("kitap_detay", "Kitap + testler", r#"{"id":1}"#),
    ("kitap_disa_aktar", "Kitabı paket formatında ver", r#"{"id":1}"#),
    ("test_olustur", "Kitaba test ekle (soru sayısı + anahtar)", r#"{"kitap_id":1,"ad":"Test 5","soru_sayisi":12,"anahtar":"ABCDEABCDEAB"}"#),
    ("test_detay", "Test + sorular + çözümler", r#"{"id":1}"#),
    ("cevap_anahtari_gir", "Cevap anahtarı (ABCD.. ya da 1-A 2-B)", r#"{"test_id":1,"anahtar":"CADBE"}"#),
    ("soru_kaydet", "Soru kutusu/cevap/konu kaydet", r#"{"test_id":1,"no":3,"sayfa":12,"x":0.05,"y":0.1,"w":0.42,"h":0.25}"#),
    ("cozum_kaydet", "Optik çözümü puanla, yanlışları hata defterine at", r#"{"test_id":1,"cevaplar":{"1":"A","2":"C"},"sure_sn":900}"#),
    // hata
    ("hatalar", "Hata listesi (filtre)", r#"{"filtre":{"ders":"Matematik","etiket":"D","durum":"aktif"}}"#),
    ("hata_detay", "Hata + tekrar geçmişi", r#"{"id":1}"#),
    ("hata_ekle", "Elle hata kaydı", r#"{"ders":"Matematik","konu":"Fonksiyonlar","kaynak":"Mikro","sayfa":45,"soru_no":7,"secilen":"B","dogru_cevap":"D","etiket":"D","kaliplar":["Soru kökünü kaçırma"]}"#),
    ("hata_guncelle", "Hata güncelle (etiket, neden, kalıplar...)", r#"{"id":1,"etiket":"B","neden":"E şıkkı metinde geçiyordu"}"#),
    ("hata_tekrar_sonuc", "Tekrarda çözebildim/çözemedim", r#"{"id":1,"sonuc":true}"#),
    ("hata_analiz", "Kalıplar, B/D/Ş dağılımı, ısı haritası, şık analizi", "{}"),
    ("foto_kaydet", "Fotoğraf (base64) kaydet", r#"{"base64":"...","uzanti":"jpg"}"#),
    ("karma_olustur", "Yanlışlardan deneme oluştur", r#"{"adet":20,"filtre":{"ders":"Matematik"},"oncelik":"zayif"}"#),
    ("karma_detay", "Karma deneme + soruları", r#"{"id":1}"#),
    ("karma_bitir", "Karma denemeyi puanla", r#"{"id":1,"cevaplar":{"12":"A"},"kendi":{"15":true}}"#),
    ("karma_liste", "Karma denemeler", "{}"),
    // deneme & puan
    ("denemeler", "Deneme listesi + netler", r#"{"tur":"TYT"}"#),
    ("deneme_detay", "Deneme + hataları", r#"{"id":1}"#),
    ("deneme_kaydet", "Deneme ekle/güncelle", r#"{"ad":"Hız ve Renk 1","tur":"TYT","yayin":"Hız ve Renk","testler":[{"ders":"Türkçe","soru_sayisi":40,"dogru":30,"yanlis":6,"sure_dk":44}]}"#),
    ("deneme_optik_kaydet", "Deneme kitabından optik deneme", r#"{"kitap_id":2,"tur":"TYT","testler":[{"test_id":5,"cevaplar":{"1":"A"},"sure_dk":45}]}"#),
    ("deneme_grafik", "Net gelişim serileri", r#"{"tur":"TYT"}"#),
    ("puan_hesapla", "SAY puanı + yerleştirme + hedef farkı", r#"{"netler":{"tyt_turkce":30,"tyt_mat":27,"ayt_mat":21},"obp":470}"#),
    ("puan_senaryolar", "Senaryo karşılaştırma", r#"{"senaryolar":[{"ad":"A","netler":{"tyt_turkce":30}}]}"#),
    ("guncel_netler", "Son denemelerden netler vs hedef", "{}"),
    // kart, odak, uyku
    ("kartlar_bugun", "Günü gelen kartlar (hepsi/karisik/tema)", r#"{"karisik":true}"#),
    ("kart_puanla", "Kartı puanla (0-3)", r#"{"id":1,"puan":2,"yazilan":"..."}"#),
    ("kart_hatadan", "Hatadan kart üret", r#"{"hata_id":1,"arka":"kural"}"#),
    ("kart_istatistik", "Kutu dağılımı, temalar", "{}"),
    ("oturum_bas", "Odak oturumu başlat", r#"{"kaynak_id":1,"telefon":true,"plan_dk":45}"#),
    ("oturum_bitir", "Odak oturumunu bitir", r#"{"miktar":2}"#),
    ("oturum_tamamla", "Kronometreyi bitir: süre + doğru/yanlış (soru takibi) + kaynak ilerlemesi + Bugün tiki tek seferde", r#"{"miktar":1,"soru":30,"dogru":28,"yanlis":2}"#),
    ("odak_ozet", "Günlük/haftalık odak süresi", "{}"),
    ("uyku_kaydet", "Yatış/kalkış", r#"{"tarih":"2026-11-16","yatis":"23:40","kalkis":"07:05"}"#),
    ("uyku_ozet", "Uyku ortalaması, bant dışı günler", r#"{"gun":14}"#),
    // rapor & kopru
    ("rapor_haftalik", "Haftalık rapor (markdown, Claude'a yapıştır)", "{}"),
    ("rapor_hatalar", "Hata raporu (markdown)", r#"{"filtre":{"bas":"2026-11-01"}}"#),
    ("rapor_deneme", "Deneme raporu (markdown)", r#"{"id":1}"#),
    ("rapor_genel", "Genel durum (yeni sohbet için)", "{}"),
    ("rapor_kaydet", "Raporu raporlar/ klasörüne .md yazar", r#"{"tur":"haftalik"}"#),
    ("plan_sema", "Claude'un döneceği plan JSON formatı", "{}"),
    ("plan_ice_al", "Claude cevabındaki plan JSON'unu uygula", r#"{"metin":"...```json {...} ```","onizleme":true}"#),
    // esitleme (telefon <-> PC, ayni Wi-Fi)
    ("esitleme_sunucu_baslat", "PC: eşitleme sunucusu (uygulama açılınca kendiliğinden açılır), adres + kalıcı kod", r#"{"port":47800}"#),
    ("esitleme_sunucu_durdur", "PC: eşitleme sunucusunu kapat", "{}"),
    ("esitleme_durum", "Sunucu durumu, son eşitleme, yerel IP", "{}"),
    ("eslestir", "Telefon: ilk eşleştirme, sadece kod (PC ağda kendiliğinden bulunur)", r#"{"kod":"123456"}"#),
    ("otomatik_esitle", "Telefon: eşleştiyse PC'yi bul ve sessizce eşitle", "{}"),
    ("esitle", "Telefon: belirli adresteki PC ile eşitle", r#"{"adres":"192.168.1.5:47800","kod":"123456"}"#),
    ("esitleme_paketi", "Belirli zamandan sonra değişenler (hata ayıklama)", r#"{"son":"0"}"#),
    // yedek
    ("yedek_al", "JSON + SQLite yedeği", "{}"),
    ("yedek_yukle", "JSON yedekten geri yükle (önce otomatik yedek alır)", r#"{"yol":"C:/.../yedek.json"}"#),
    ("hatalar_csv", "Hataları CSV'ye aktar", "{}"),
];

fn id(v: &Value) -> Result<i64> {
    ri(v, "id")
}

pub fn calistir(db: &Db, komut: &str, v: &Value) -> Result<Value> {
    let bos = json!({});
    let v = if v.is_null() { &bos } else { v };
    match komut {
        "komutlar" => Ok(Value::Array(KOMUTLAR.iter().map(|(k, a, o)| json!({"komut": k, "aciklama": a, "ornek": serde_json::from_str::<Value>(o).unwrap_or(json!(o))})).collect())),
        "ayarlar" => ayar::ayarlar(db),
        "ayar_kaydet" => {
            ayar::ayar_kaydet(db, &rs(v, "anahtar")?, v.get("deger").unwrap_or(&Value::Null))?;
            ayar::ayarlar(db)
        }
        "veri_dizini" => Ok(json!({"dizin": db.dizin.to_string_lossy(), "db": db.dizin.join("yks.db").to_string_lossy(),
            "kitaplar": db.dizin.join("kitaplar").to_string_lossy(), "fotolar": db.dizin.join("fotolar").to_string_lossy(),
            "yedekler": db.dizin.join("yedekler").to_string_lossy(), "raporlar": db.dizin.join("raporlar").to_string_lossy()})),
        "sema" => diger::sema(db),
        "sql_oku" => diger::sql_oku(db, v),
        "liste" => {
            let tablo = rs(v, "tablo")?;
            if db::kolonlar(&tablo).is_none() && !db::TARIHLI.iter().any(|(x, _)| *x == tablo) {
                return Err(anyhow!("bilinmeyen tablo: {tablo}"));
            }
            let mut kos = vec!["1=1".to_string()];
            let mut p = vec![];
            if let Some(o) = v.get("nerede").and_then(|x| x.as_object()) {
                for (k, x) in o {
                    if !k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                        return Err(anyhow!("gecersiz kolon: {k}"));
                    }
                    kos.push(format!("{k}=?"));
                    p.push(db::json_to_sql(x));
                }
            }
            let sira = s(v, "sirala").filter(|x| x.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == ' ' || c == ',')).unwrap_or_else(|| "rowid".into());
            let limit = i(v, "limit").unwrap_or(1000);
            Ok(Value::Array(db.sorgu(&format!("SELECT * FROM {tablo} WHERE {} ORDER BY {sira} LIMIT {limit}", kos.join(" AND ")), &p)?))
        }
        "getir" => db.getir(&rs(v, "tablo")?, id(v)?),
        "kaydet" => {
            let tablo = rs(v, "tablo")?;
            let veri = v.get("veri").ok_or_else(|| anyhow!("eksik alan: veri"))?;
            if db::TARIHLI.iter().any(|(x, _)| *x == tablo) {
                let tr = rs(veri, "tarih")?;
                db.tarihli_kaydet(&tablo, &tr, veri)?;
                return Ok(json!({"tarih": tr}));
            }
            let yeni = db.kaydet(&tablo, veri)?;
            db.getir(&tablo, yeni)
        }
        "sil" => Ok(json!({"silinen": db.sil(&rs(v, "tablo")?, id(v)?)?})),

        "bugun" => gun::bugun_ekrani(db, v),
        "gorev_tik" => gun::gorev_tik(db, v),
        "gorev_ekle" => gun::gorev_ekle(db, v),
        "gun_mod" => gun::gun_mod(db, v),
        "minimum_gun" => gun::minimum_gun(db, v),
        "gun_ozet" => gun::gun_ozet(db, v),
        "zincir" => gun::zincir(db),
        "gun_gecmisi" => gun::gun_gecmisi(db, i(v, "gun").unwrap_or(90).clamp(1, 800)),

        "kaynaklar" => Ok(Value::Array(kaynak::kaynaklar_tempolu(db, !b(v, "hepsi").unwrap_or(false))?)),
        "kaynak_detay" => kaynak::kaynak_detay(db, id(v)?),
        "ilerleme_ekle" => kaynak::ilerleme_ekle(db, v),
        "konu_toplu_ekle" => kaynak::konu_toplu_ekle(db, v),
        "konu_durum" => kaynak::konu_durum(db, v),
        "soru_kaydi_ekle" => kaynak::soru_kaydi_ekle(db, v),
        "soru_kaydi_ozet" => kaynak::soru_kaydi_ozet(db, v),
        "rota" => kaynak::rota(db),
        "takvim" => kaynak::takvim_aralik(db, v),

        "kitaplar" => kitap::kitaplar(db),
        "kitap_ekle" => kitap::kitap_ekle(db, v),
        "kitap_paketi_ice_al" => kitap::paket_ice_al(db, v),
        "kitap_detay" => kitap::kitap_detay(db, id(v)?),
        "kitap_disa_aktar" => kitap::kitap_disa_aktar(db, id(v)?),
        "test_olustur" => kitap::test_olustur(db, v),
        "test_detay" => kitap::test_detay(db, id(v)?),
        "cevap_anahtari_gir" => kitap::cevap_anahtari_gir(db, v),
        "soru_kaydet" => {
            let sid = kitap::soru_upsert(db, ri(v, "test_id")?, v)?;
            db.getir("soru", sid)
        }
        "cozum_kaydet" => kitap::cozum_kaydet(db, v),

        "hatalar" => hata::hatalar(db, v),
        "hata_detay" => hata::hata_detay(db, id(v)?),
        "hata_ekle" => hata::hata_ekle(db, v),
        "hata_guncelle" => hata::hata_guncelle(db, v),
        "hata_tekrar_sonuc" => hata::tekrar_sonuc(db, v),
        "hata_analiz" => hata::analiz(db, v),
        "foto_kaydet" => hata::foto_kaydet(db, v),
        "karma_olustur" => hata::karma_olustur(db, v),
        "karma_detay" => hata::karma_detay(db, id(v)?),
        "karma_bitir" => hata::karma_bitir(db, v),
        "karma_liste" => Ok(Value::Array(db.sorgu("SELECT id, ad, tarih, sure_dk, bitti, sonuc, json_array_length(hata_ids) AS adet FROM karma ORDER BY id DESC LIMIT 50", &[])?)),

        "denemeler" => deneme::denemeler(db, v),
        "deneme_detay" => deneme::deneme_detay(db, id(v)?),
        "deneme_kaydet" => deneme::deneme_kaydet(db, v),
        "deneme_optik_kaydet" => deneme::deneme_optik_kaydet(db, v),
        "deneme_grafik" => deneme::deneme_grafik(db, v),
        "puan_hesapla" => deneme::puan_hesapla(db, v),
        "puan_senaryolar" => deneme::puan_senaryolar(db, v),
        "guncel_netler" => deneme::guncel_netler(db),

        "kartlar_bugun" => diger::kartlar_bugun(db, v),
        "kart_puanla" => diger::kart_puanla(db, v),
        "kart_hatadan" => diger::kart_hatadan(db, v),
        "kart_istatistik" => diger::kart_istatistik(db),
        "oturum_bas" => diger::oturum_bas(db, v),
        "oturum_bitir" => diger::oturum_bitir(db, v),
        "oturum_tamamla" => diger::oturum_tamamla(db, v),
        "odak_ozet" => diger::odak_ozet(db),
        "uyku_kaydet" => diger::uyku_kaydet(db, v),
        "uyku_ozet" => diger::uyku_ozet(db, v),

        "rapor_haftalik" => rapor::rapor_haftalik(db, v),
        "rapor_hatalar" => rapor::rapor_hatalar(db, v),
        "rapor_deneme" => rapor::rapor_deneme(db, v),
        "rapor_genel" => rapor::rapor_genel(db, v),
        "rapor_kaydet" => {
            let tur = s(v, "tur").unwrap_or_else(|| "haftalik".into());
            let r = calistir(db, &format!("rapor_{tur}"), v)?;
            let yol = db.dizin.join("raporlar").join(format!("{tur}_{}.md", chrono::Local::now().format("%Y%m%d_%H%M%S")));
            std::fs::write(&yol, r["markdown"].as_str().unwrap_or(""))?;
            Ok(json!({"yol": yol.to_string_lossy(), "markdown": r["markdown"]}))
        }
        "plan_sema" => Ok(json!({"metin": rapor::plan_sema()})),
        "plan_ice_al" => rapor::plan_ice_al(db, v),

        "esitleme_sunucu_baslat" => esitle::sunucu_baslat(db.dizin.clone(), i(v, "port").map(|p| p as u16).unwrap_or(esitle::VARSAYILAN_PORT), esitle::sunucu_kodu(db)?),
        "otomatik_esitle" => esitle::otomatik_esitle(db),
        "eslestir" => esitle::eslestir(db, &rs(v, "kod")?, s(v, "adres").as_deref()),
        "esitleme_sunucu_durdur" => esitle::sunucu_durdur(),
        "esitleme_durum" => esitle::durum(db),
        "esitle" => esitle::esitle(db, &rs(v, "adres")?, &rs(v, "kod")?),
        "esitleme_paketi" => esitle::degisenler(db, &s(v, "son").unwrap_or_else(|| "0".into())),
        "yedek_al" => diger::yedek_al(db, v),
        "yedek_yukle" => diger::yedek_yukle(db, v),
        "hatalar_csv" => diger::hatalar_csv(db),
        _ => Err(anyhow!("bilinmeyen komut: {komut}. 'komutlar' ile listeyi gör.")),
    }
}

/// Uygulama acilisinda bir kez: ilk kurulum verisi.
pub fn baslat(db: &Db) -> Result<bool> {
    let _ = t("");
    ayar::ilk_kurulum(db)
}

/// Telefon: tohum veri olusturma (cift kayit olmasin), her sey ilk esitlemede PC'den gelir.
pub fn baslat_bos(db: &Db) -> Result<()> {
    db.calis("INSERT OR IGNORE INTO ayar(anahtar, deger) VALUES('_kurulum', '\"telefon\"')", &[])?;
    db.calis("INSERT OR IGNORE INTO ayar(anahtar, deger) VALUES('_cihaz', '\"telefon\"')", &[])?;
    Ok(())
}
