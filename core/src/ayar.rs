//! Ayarlar (hepsi degistirilebilir, koda gomulu deger yok) ve ilk kurulum verisi.
use crate::db::{t, Db};
use crate::util::*;
use anyhow::Result;
use serde_json::{json, Value};

pub fn varsayilanlar() -> Value {
    json!({
        "ceza_orani": 4,
        "gun_baslangic_saat": 4,
        "katsayilar": {
            "yil": 2026, "sabit": 132.87,
            "tyt_turkce": 1.32, "tyt_mat": 1.32, "tyt_sosyal": 1.36, "tyt_fen": 1.36,
            "ayt_mat": 3.00, "ayt_fizik": 2.85, "ayt_kimya": 3.07, "ayt_biyoloji": 3.07,
            "obp_katsayi": 0.12
        },
        "obp": 470,
        "hedef_puan": 430,
        "hedef_sira": 80000,
        "puan_sira_tablosu": [ { "puan": 430, "sira": 80000, "not": "2026 verisiyle tahmin" } ],
        "hedef_bolumler": [
            { "ad": "Marmara Üni. Bilgisayar Müh. (M.T.O.K.)", "kontenjan": 19, "taban_sira": 88193,
              "gecmis": { "2022": 82867, "2023": 84084, "2024": 101806, "2025": 111881, "2026": 88193 } },
            { "ad": "Marmara Üni. Siber Güvenlik Müh. (M.T.O.K.)", "kontenjan": 3, "taban_sira": 96004 },
            { "ad": "Gazi Üni. Teknoloji Fak. Bilgisayar Müh. (M.T.O.K.)", "taban_sira": 112582 }
        ],
        "hedef_netler": {
            "tyt_turkce": 30, "tyt_sosyal": 16, "tyt_mat": 27, "tyt_fen": 9,
            "ayt_mat": 21, "ayt_fizik": 6.5, "ayt_kimya": 6.5, "ayt_biyoloji": 7.5
        },
        "sure_hedefleri": {
            "Türkçe": { "tavan": 45 }, "Sosyal": { "tavan": 20 }, "Fen": { "tavan": 25 }, "Matematik": { "taban": 75 }
        },
        "tekrar_araliklari": {
            "D": [2, 7, 21, 42], "Ş": [2, 7, 42], "B": [7, 14, 30, 42], "Z": [3, 10, 30], "?": [1, 7, 42]
        },
        "kart_araliklari": [1, 3, 7, 14, 30],
        "odak": { "blok_dk": 45, "mola_dk": 10, "uzun_mola_dk": 20, "uzun_mola_her": 3, "telefon_sorusu": true },
        "uyku": { "yatis_bas": "23:00", "yatis_bit": "00:00", "kalkis": "07:00", "sekerleme_max": 20 },
        "uc_b_esigi": 3,
        "dersler": ["Türkçe", "Paragraf", "Matematik", "Geometri", "Fizik", "Kimya", "Biyoloji", "Tarih", "Coğrafya", "Felsefe", "Din", "AYT Matematik"],
        "deneme_sablonlari": {
            "TYT": [ {"ders":"Türkçe","soru":40}, {"ders":"Sosyal","soru":20}, {"ders":"Matematik","soru":40}, {"ders":"Fen","soru":20} ],
            "AYT": [ {"ders":"Matematik","soru":40}, {"ders":"Fizik","soru":14}, {"ders":"Kimya","soru":13}, {"ders":"Biyoloji","soru":13} ]
        },
        "etiketler": { "B": "Bilgi", "D": "Dikkat", "Ş": "Şık", "Z": "Zaman / boş" },
        "sik_harfleri": "ABCDE",
        "tema": "sistem",
        "rapor_ust_metin": "Ben Yusuf, 2028 YKS (Maarif, SAY) hazırlanıyorum, hedef M.T.O.K. kontenjanıyla bilgisayar mühendisliği (ilk ~80 bin). Samimi Türkçe konuş, uzun tire kullanma, kısa ve net ol, hatamı söyle."
    })
}

pub fn ayarlar(db: &Db) -> Result<Value> {
    let mut v = varsayilanlar();
    for r in db.sorgu("SELECT anahtar, deger FROM ayar", &[])? {
        let k = r["anahtar"].as_str().unwrap_or("").to_string();
        if k.starts_with('_') {
            continue;
        }
        v[k] = r["deger"].clone();
    }
    Ok(v)
}

pub fn ayar(db: &Db, k: &str) -> Result<Value> {
    Ok(ayarlar(db)?.get(k).cloned().unwrap_or(Value::Null))
}

pub fn ayar_kaydet(db: &Db, k: &str, deger: &Value) -> Result<()> {
    db.calis(
        "INSERT INTO ayar(anahtar, deger) VALUES(?,?) ON CONFLICT(anahtar) DO UPDATE SET deger=excluded.deger",
        &[t(k), t(deger.to_string())],
    )?;
    Ok(())
}

pub fn gun_bas(db: &Db) -> u32 {
    ayar(db, "gun_baslangic_saat").ok().and_then(|v| v.as_u64()).unwrap_or(4) as u32
}

pub fn bugun_str(db: &Db) -> String {
    ts(bugun(gun_bas(db)))
}

pub fn ceza(db: &Db) -> f64 {
    ayar(db, "ceza_orani").ok().and_then(|v| v.as_f64()).filter(|x| *x > 0.0).unwrap_or(4.0)
}

/// Ilk acilista CONTEXT.md'deki gercek durumla tohumlar. Bir kez calisir.
pub fn ilk_kurulum(db: &Db) -> Result<bool> {
    let var = db.tek("SELECT 1 AS x FROM ayar WHERE anahtar='_kurulum'", &[])?;
    if var.is_some() {
        return Ok(false);
    }
    let simdi = simdi();
    let kaliplar = [
        ("Soru kökünü kaçırma", "x+1 = 4 bulup cevabı 4 sanmak", "Cevabı yazmadan önce \"ne soruluyordu\" diye kökü tekrar oku", "Matematik"),
        ("\"Sayısı\" ile \"toplamı\" karıştırma", "Asal bölen sayısı yerine toplamı", "Kökteki anahtar kelimenin altını çiz", "Matematik"),
        ("Son basamak dikkatsizliği", "Bölünebilmede son adım", "İşlemi bitirince ters kontrol", "Matematik"),
        ("Şartı kaçırma", "\"Rakamları farklı\" şartı", "Şartları soruya başlamadan listele", "Matematik"),
        ("Şık işaretleme kayması", "A-C-B'yi C-A-B yazmak", "Cevabı yazınca kökteki sırayla bir kez eşleştir", ""),
        ("Toplamada üsleri birleştirme", "2¹⁰ + 2¹⁰ = 2²⁰", "Toplamada ortak çarpan parantezine al", "Matematik"),
        ("Mutlak değerde ikinci kökü unutma", "Sadece x = 7 yazmak", "Her mutlak değer denkleminde iki durum", "Matematik"),
        ("Paragraf: iki şık arasında kalma", "A ile E", "Farkı bul, sadece farkı metinde ara, fazla iddia edeni ele, kökü tekrar oku", "Paragraf"),
        ("Paragraf: zor tipler", "İkiye ayrılırsa, akışı bozan cümle, değinilmemiştir, çıkarılabilir", "Cümleleri numaralandır, şüpheli cümleyi çıkarıp akışı oku", "Paragraf"),
        ("Gürültüde hata", "Sınıfta, laboratuvarda", "Gürültü engelleyen kulaklık ya da sessiz ortam", ""),
        ("Dikkat dağınıkken hata", "Dikkatliyken neredeyse sıfır hata", "Uyku + ortam + kontrol listesi", ""),
        ("Uzamsal / katlama", "Katlanan kâğıt alan soruları", "Şekli yeniden çiz, x yerine sayı koy", "Geometri"),
    ];
    for (ad, ornek, cozum, ders) in kaliplar {
        db.calis("INSERT OR IGNORE INTO kalip(ad, ornek, cozum, ders) VALUES(?,?,?,?)", &[t(ad), t(ornek), t(cozum), t(ders)])?;
    }

    // Kaynaklar (konumlari bilinmeyenler 0, uygulamadan duzeltilir)
    let kaynaklar = [
        ("Rehber Matematik Maarif 1. Aşama VDK", "Matematik", "VDK", "video", 0, 0, Some("2026-12-15"), 1, "konu", "#4f8cff"),
        ("Rehber Orijinal 1. Aşama Soru Bankası", "Matematik", "Soru bankası", "test", 0, 0, None, 1, "soru", "#8b5cf6"),
        ("Mikro Orijinal MÖF", "Matematik", "Soru bankası", "test", 0, 0, None, 1, "soru", "#a78bfa"),
        ("Apotemi Paragraf Fasikülleri", "Paragraf", "Fasikül", "fasikül", 18, 16, None, 1, "soru", "#22c55e"),
        ("Altuğ Güneş Maarif Fizik VDK", "Fizik", "VDK", "sayfa", 176, 0, None, 1, "konu", "#f59e0b"),
        ("Nurtaç Kozak 1. Aşama Geometri VDK", "Geometri", "VDK", "video", 20, 0, None, 0, "konu", "#ef4444"),
        ("Çap Maarif Paragraf Soru Bankası", "Paragraf", "Soru bankası", "sayfa", 288, 0, None, 0, "soru", "#14b8a6"),
        ("Rehber Matematik 11. Sınıf Matbook", "AYT Matematik", "VDK", "sayfa", 0, 0, None, 0, "konu", "#0ea5e9"),
    ];
    let mut ids = Vec::new();
    for (i, (ad, ders, tur, birim, toplam, konum, hedef, aktif, rol, renk)) in kaynaklar.iter().enumerate() {
        let id = db.kaydet(
            "kaynak",
            &json!({"ad": ad, "ders": ders, "tur": tur, "birim_turu": birim, "toplam": toplam, "konum": konum,
                    "hedef_tarih": hedef, "aktif": aktif, "rol": rol, "renk": renk, "sira": i, "olusturma": simdi}),
        )?;
        ids.push(id);
    }
    // Fonksiyonlar konusu (40 video) ayri izlenebilsin diye Rehber VDK'ya konu listesi
    let konular = [
        ("Tema 1", "Sayılar", 2), ("Tema 2", "Fonksiyonlar", 1), ("Tema 3", "Algoritma", 0),
        ("Tema 3", "İstatistik", 0), ("Tema 4", "Sayma", 0), ("Tema 4", "Olasılık", 0),
    ];
    for (i, (tema, ad, durum)) in konular.iter().enumerate() {
        db.kaydet("konu", &json!({"kaynak_id": ids[0], "ders": "Matematik", "tema": tema, "ad": ad, "sira": i,
            "vdk": (*durum >= 1) as i64, "soru": (*durum >= 2) as i64, "tekrar": (*durum >= 2) as i64}))?;
    }

    // Gunluk kontrol listesi sablonu
    let sablonlar = [
        ("VDK (Rehber Matematik)", Some(ids[0]), Some(3), "normal,tatil"),
        ("Soru bankası (Orijinal / Mikro)", Some(ids[1]), Some(1), "normal,tatil"),
        ("Paragraf (Apotemi)", Some(ids[3]), None, "normal,tatil,sinav"),
        ("Fizik (Altuğ Güneş)", Some(ids[4]), Some(5), "normal,tatil"),
    ];
    for (i, (baslik, kid, hedef, modlar)) in sablonlar.iter().enumerate() {
        db.kaydet("sablon", &json!({"baslik": baslik, "kaynak_id": kid, "hedef_miktar": hedef, "modlar": modlar, "sira": i}))?;
    }

    // Yol haritasi (Bolum 6)
    let rota = [
        ("Fonksiyonlar + Tema 3-4 + Orijinal/Mikro, fizik paralel", "2026-11-01", "2026-12-15"),
        ("Matematik tekrar, biyoloji kampı, geometri (netlere göre)", "2026-12-16", "2027-01-31"),
        ("2. dönem: kimya, biyoloji, geometri, sosyal kampları + 11 AYT mat. 11 bitmeden TYT biter", "2027-02-01", "2027-06-30"),
        ("11 yazı: AYT fen (~200 saat) + AYT mat (limit, türev) + haftalık TYT denemesi", "2027-07-01", "2027-09-15"),
        ("12. sınıf: soru ve deneme yılı", "2027-09-16", "2028-06-15"),
    ];
    for (baslik, bas, bit) in rota {
        db.kaydet("takvim", &json!({"baslik": baslik, "tur": "asama", "bas": bas, "bit": bit}))?;
    }
    db.kaydet("takvim", &json!({"baslik": "Hız ve Renk denemesi (fonksiyonlar bitince)", "tur": "deneme", "bas": "2026-11-25"}))?;
    db.kaydet("takvim", &json!({"baslik": "YKS 2028 (tarih tahmini, ÖSYM açıklayınca düzelt)", "tur": "sinav", "bas": "2028-06-17"}))?;

    // Gecmis deneme: Cap Turkiye geneli Maarif (29 Agustos 2026)
    let did = db.kaydet("deneme", &json!({"ad": "Çap Türkiye Geneli Maarif", "tarih": "2026-08-29", "yayin": "Çap", "tur": "TYT", "ceza_orani": 4,
        "notlar": "Matematikteki 17 yanlışın büyük kısmı dikkat ve soru kökünü kaçırma. Debug sonrası potansiyel ~22-23 net."}))?;
    let dt = [("Türkçe", 40, 0, 0, Some(26.5)), ("Sosyal", 20, 0, 0, Some(15.25)), ("Matematik", 40, 12, 17, None), ("Fen", 20, 0, 0, Some(2.75))];
    for (i, (ders, soru, d, y, elle)) in dt.iter().enumerate() {
        let bos = if elle.is_none() { soru - d - y } else { 0 };
        db.kaydet("deneme_test", &json!({"deneme_id": did, "ders": ders, "soru_sayisi": soru, "dogru": d, "yanlis": y, "bos": bos, "net_elle": elle, "sira": i}))?;
    }

    // Ornek kural kartlari (aktif hatirlama)
    let kartlar = [
        ("Matematik", "Üslü sayılar", "2ⁿ + 2ⁿ = ?", "2ⁿ⁺¹ (ortak çarpan: 2·2ⁿ)", "Toplamada üsler toplanmaz, ortak çarpan parantezine alınır.", "2²ⁿ yazmak"),
        ("Matematik", "Mutlak değer", "|x − 3| = 4 denkleminin çözümleri?", "x = 7 ve x = −1", "Mutlak değer iki durum verir: içi +4 ya da −4.", "Sadece x = 7 yazmak"),
        ("Paragraf", "Soru tipleri", "İki şık arasında kaldım. Protokol?", "1) İki şıkkın farkını bul 2) Sadece farkı metinde ara 3) Fazla iddia edeni ele (her zaman, tüm, sadece) 4) Kökü tekrar oku", "Doğru şık metinden zorunlu çıkar.", "Metinde olmayanı mantıklı diye seçmek"),
    ];
    let bugun = bugun_str(db);
    for (ders, konu, on, arka, neden, sik) in kartlar {
        db.kaydet("kart", &json!({"ders": ders, "konu": konu, "tema": konu, "on_yuz": on, "arka": arka, "neden": neden, "sik_hata": sik, "kutu": 1, "sonraki": bugun, "olusturma": simdi}))?;
    }

    db.calis("INSERT INTO ayar(anahtar, deger) VALUES('_kurulum', ?)", &[t(format!("\"{simdi}\""))])?;
    Ok(true)
}
