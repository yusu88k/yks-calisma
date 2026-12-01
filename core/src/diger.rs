//! Kural kartlari (Leitner), odak oturumlari, uyku, yedekleme, salt-okunur SQL.
use crate::ayar::{self, bugun_str};
use crate::db::{json_to_sql, n, t, Db};
use crate::util::*;
use anyhow::{bail, Result};
use chrono::{Duration, Local, NaiveDateTime};
use serde_json::{json, Value};

// ---------------- Kartlar ----------------

pub fn kartlar_bugun(db: &Db, v: &Value) -> Result<Value> {
    let bugun = bugun_str(db);
    let mut kos = vec!["1=1".to_string()];
    let mut p = vec![];
    if !b(v, "hepsi").unwrap_or(false) {
        kos.push("(sonraki IS NULL OR sonraki<=?)".into());
        p.push(t(&bugun));
    }
    for alan in ["ders", "konu", "tema"] {
        if let Some(x) = s(v, alan) {
            kos.push(format!("{alan}=?"));
            p.push(t(x));
        }
    }
    let mut kartlar = db.sorgu(&format!("SELECT * FROM kart WHERE {} ORDER BY kutu, sonraki", kos.join(" AND ")), &p)?;
    if b(v, "karisik").unwrap_or(false) {
        Zar::yeni().karistir(&mut kartlar);
    }
    Ok(Value::Array(kartlar))
}

/// puan: 0 bilemedim, 1 zor, 2 iyi, 3 kolay. 2+ kutu atlar, 0-1 kutu 1'e doner.
pub fn kart_puanla(db: &Db, v: &Value) -> Result<Value> {
    let id = ri(v, "id")?;
    let puan = ri(v, "puan")?.clamp(0, 3);
    let k = db.getir("kart", id)?;
    let ar: Vec<i64> = ayar::ayar(db, "kart_araliklari")?.as_array().map(|a| a.iter().filter_map(|x| x.as_i64()).collect()).unwrap_or_else(|| vec![1, 3, 7, 14, 30]);
    let maks = ar.len() as i64;
    let mut kutu = k["kutu"].as_i64().unwrap_or(1);
    kutu = match puan {
        0 => 1,
        1 => kutu.max(1),
        2 => (kutu + 1).min(maks),
        _ => (kutu + 2).min(maks),
    };
    let gun = if puan == 0 { 1 } else { ar[(kutu - 1).clamp(0, maks - 1) as usize] };
    let sonraki = gun_ekle(&bugun_str(db), gun)?;
    db.kaydet("kart", &json!({"id": id, "kutu": kutu, "sonraki": sonraki}))?;
    db.kaydet("kart_tekrar", &json!({"kart_id": id, "tarih": simdi(), "puan": puan, "yazilan": v.get("yazilan")}))?;
    Ok(json!({"id": id, "kutu": kutu, "sonraki": sonraki}))
}

pub fn kart_hatadan(db: &Db, v: &Value) -> Result<Value> {
    let hid = ri(v, "hata_id")?;
    let h = db.getir("hata", hid)?;
    let on = s(v, "on_yuz").unwrap_or_else(|| format!("{} / {}: bu hatanın kuralı ne?", h["ders"].as_str().unwrap_or(""), h["konu"].as_str().unwrap_or("")));
    let id = db.kaydet("kart", &json!({"ders": h["ders"], "konu": h["konu"], "tema": h["konu"], "on_yuz": on, "arka": v.get("arka"),
        "neden": v.get("neden").filter(|x| !x.is_null()).unwrap_or(&h["neden"]), "sik_hata": v.get("sik_hata"), "kutu": 1,
        "sonraki": bugun_str(db), "hata_id": hid, "olusturma": simdi()}))?;
    Ok(json!({"id": id}))
}

pub fn kart_istatistik(db: &Db) -> Result<Value> {
    Ok(json!({
        "kutular": db.sorgu("SELECT kutu, COUNT(*) AS sayi FROM kart GROUP BY kutu ORDER BY kutu", &[])?,
        "temalar": db.sorgu("SELECT COALESCE(tema, konu, '(temasız)') AS tema, ders, COUNT(*) AS sayi FROM kart GROUP BY 1,2 ORDER BY 2,1", &[])?,
        "bugun": db.sayi("SELECT COUNT(*) FROM kart WHERE sonraki IS NULL OR sonraki<=?", &[t(bugun_str(db))])?,
        "toplam": db.sayi("SELECT COUNT(*) FROM kart", &[])?
    }))
}

// ---------------- Odak oturumu ----------------

pub fn oturum_bas(db: &Db, v: &Value) -> Result<Value> {
    if let Some(a) = db.tek("SELECT id FROM oturum WHERE bit IS NULL", &[])? {
        oturum_bitir(db, &json!({"id": a["id"]}))?;
    }
    let id = db.kaydet("oturum", &json!({"bas": simdi(), "tarih": bugun_str(db), "kaynak_id": v.get("kaynak_id"), "ders": v.get("ders"),
        "is_adi": v.get("is_adi"), "telefon": b(v, "telefon").map(|x| x as i64), "plan_dk": v.get("plan_dk")}))?;
    Ok(db.getir("oturum", id)?)
}

pub fn oturum_bitir(db: &Db, v: &Value) -> Result<Value> {
    let id = match i(v, "id") {
        Some(x) => x,
        None => db.tek("SELECT id FROM oturum WHERE bit IS NULL ORDER BY id DESC LIMIT 1", &[])?.and_then(|x| x["id"].as_i64()).ok_or_else(|| anyhow::anyhow!("acik oturum yok"))?,
    };
    let o = db.getir("oturum", id)?;
    let bas = NaiveDateTime::parse_from_str(o["bas"].as_str().unwrap_or(""), "%Y-%m-%dT%H:%M:%S")?;
    let simdi_dt = Local::now().naive_local();
    // mola/duraklama varsa disaridan net dakika gelebilir
    let dk = f(v, "sure_dk").unwrap_or_else(|| (simdi_dt - bas).num_seconds() as f64 / 60.0).max(0.0);
    db.kaydet("oturum", &json!({"id": id, "bit": simdi(), "sure_dk": yuvarla(dk, 1), "notlar": v.get("notlar")}))?;
    if let (Some(kid), Some(m)) = (o["kaynak_id"].as_i64(), i(v, "miktar").filter(|m| *m > 0)) {
        crate::kaynak::ilerleme_ekle(db, &json!({"kaynak_id": kid, "miktar": m, "notlar": "odak oturumu"}))?;
    }
    Ok(db.getir("oturum", id)?)
}

/// Kronometreyi bitir ve her seyi tek seferde isle: sure, (varsa) dogru/yanlis -> soru takibi,
/// kaynak ilerlemesi ve Bugun tiki. {id?, miktar?, soru?, dogru?, yanlis?, ders?}
pub fn oturum_tamamla(db: &Db, v: &Value) -> Result<Value> {
    let mut istek = json!({});
    if let Some(id) = i(v, "id") { istek["id"] = json!(id); }
    if let Some(dk) = f(v, "sure_dk") { istek["sure_dk"] = json!(dk); }
    let o = oturum_bitir(db, &istek)?;
    let kid = o["kaynak_id"].as_i64();
    let sure = o["sure_dk"].as_f64().unwrap_or(0.0);
    let miktar = i(v, "miktar").unwrap_or(0).max(0);
    let mut sonuc = json!({"oturum": o});
    let dy = i(v, "dogru").is_some() || i(v, "yanlis").is_some();
    if dy {
        let ders = s(v, "ders").or_else(|| o["ders"].as_str().map(String::from))
            .or_else(|| kid.and_then(|k| db.getir("kaynak", k).ok()).and_then(|k| k["ders"].as_str().map(String::from)))
            .unwrap_or_else(|| "Genel".into());
        sonuc["soru_kaydi"] = crate::kaynak::soru_kaydi_ekle(db, &json!({"ders": ders, "kaynak_id": kid, "soru": v.get("soru"),
            "dogru": i(v, "dogru").unwrap_or(0), "yanlis": i(v, "yanlis").unwrap_or(0), "sure_dk": yuvarla(sure, 1),
            "ilerleme": kid.is_some() && miktar > 0, "ilerleme_miktar": miktar}))?;
    } else if let (Some(k), true) = (kid, miktar > 0) {
        sonuc["ilerleme"] = crate::kaynak::ilerleme_ekle(db, &json!({"kaynak_id": k, "miktar": miktar, "notlar": format!("{:.0} dk", sure)}))?;
    } else if let Some(k) = kid {
        // miktar yoksa da calisildi: Bugun maddesini tikle
        db.calis("UPDATE gorev SET tamam=1 WHERE id=(SELECT id FROM gorev WHERE tarih=? AND kaynak_id=? AND tamam=0 ORDER BY sira, id LIMIT 1)", &[t(bugun_str(db)), n(k)])?;
    }
    Ok(sonuc)
}

pub fn odak_ozet(db: &Db) -> Result<Value> {
    let bugun = tarih(&bugun_str(db))?;
    let hb = ts(hafta_basi(bugun));
    let mut gunluk = Vec::new();
    for k in (0..14).rev() {
        let d = ts(bugun - Duration::days(k));
        gunluk.push(json!({"tarih": d, "dk": yuvarla(db.sayi("SELECT SUM(sure_dk) FROM oturum WHERE tarih=?", &[t(&d)])?, 0)}));
    }
    Ok(json!({
        "bugun_dk": yuvarla(db.sayi("SELECT SUM(sure_dk) FROM oturum WHERE tarih=?", &[t(ts(bugun))])?, 0),
        "hafta_dk": yuvarla(db.sayi("SELECT SUM(sure_dk) FROM oturum WHERE tarih>=?", &[t(&hb)])?, 0),
        "gunluk": gunluk,
        "ders_dagilimi": db.sorgu("SELECT COALESCE(o.ders, k.ders, '?') AS ders, ROUND(SUM(o.sure_dk)) AS dk FROM oturum o LEFT JOIN kaynak k ON k.id=o.kaynak_id WHERE o.tarih>=? GROUP BY 1 ORDER BY dk DESC", &[t(&hb)])?,
        "telefon_cekmecede_orani": db.sayi("SELECT AVG(telefon) FROM oturum WHERE telefon IS NOT NULL AND tarih>=?", &[t(ts(bugun - Duration::days(30)))])?,
        "son": db.sorgu("SELECT o.*, k.ad AS kaynak_ad FROM oturum o LEFT JOIN kaynak k ON k.id=o.kaynak_id ORDER BY o.id DESC LIMIT 15", &[])?,
        "aktif": db.tek("SELECT * FROM oturum WHERE bit IS NULL ORDER BY id DESC LIMIT 1", &[])?
    }))
}

// ---------------- Uyku ----------------

pub fn uyku_kaydet(db: &Db, v: &Value) -> Result<Value> {
    let tarih_s = s(v, "tarih").unwrap_or_else(|| ts(Local::now().date_naive()));
    db.tarihli_kaydet("uyku", &tarih_s, v)?;
    uyku_ozet(db, &json!({}))
}

pub fn uyku_ozet(db: &Db, v: &Value) -> Result<Value> {
    let gun = i(v, "gun").unwrap_or(14);
    let u = ayar::ayar(db, "uyku")?;
    let bant_bas = yatis_dk(u["yatis_bas"].as_str().unwrap_or("23:00")).unwrap_or(23 * 60);
    let bant_bit = yatis_dk(u["yatis_bit"].as_str().unwrap_or("00:00")).unwrap_or(24 * 60);
    let hedef_kalkis = saat_dk(u["kalkis"].as_str().unwrap_or("07:00")).unwrap_or(7 * 60);
    let bas = ts(Local::now().date_naive() - Duration::days(gun - 1));
    let kayitlar = db.sorgu("SELECT * FROM uyku WHERE tarih>=? ORDER BY tarih", &[t(&bas)])?;
    let (mut ty, mut tk, mut ts_, mut sayi) = (0i64, 0i64, 0i64, 0i64);
    let mut disarida = Vec::new();
    let mut liste = Vec::new();
    for mut k in kayitlar {
        let y = k["yatis"].as_str().and_then(yatis_dk);
        let kk = k["kalkis"].as_str().and_then(saat_dk);
        if let (Some(y), Some(kk)) = (y, kk) {
            let sure = kk + 24 * 60 - y;
            ty += y;
            tk += kk;
            ts_ += sure;
            sayi += 1;
            k["sure_dk"] = json!(sure);
            let mut neden = vec![];
            if y > bant_bit { neden.push("geç yattı"); }
            if y < bant_bas - 60 { neden.push("çok erken"); }
            if kk > hedef_kalkis + 30 { neden.push("geç kalktı"); }
            if k["sekerleme_dk"].as_i64().unwrap_or(0) > u["sekerleme_max"].as_i64().unwrap_or(20) { neden.push("uzun şekerleme"); }
            if !neden.is_empty() {
                disarida.push(json!({"tarih": k["tarih"], "neden": neden.join(", ")}));
            }
            k["bant_disi"] = json!(!neden.is_empty());
        }
        liste.push(k);
    }
    let ort = |x: i64| if sayi > 0 { Some(dk_saat(x / sayi)) } else { None };
    Ok(json!({"kayitlar": liste, "ort_yatis": ort(ty), "ort_kalkis": ort(tk),
        "ort_sure_saat": if sayi > 0 { json!(yuvarla(ts_ as f64 / sayi as f64 / 60.0, 1)) } else { Value::Null },
        "bant_disi": disarida, "hedef": u}))
}

// ---------------- Yedek ----------------

pub fn yedek_json(db: &Db) -> Result<Value> {
    let mut m = serde_json::Map::new();
    for tbl in Db::tum_tablolar() {
        m.insert(tbl.into(), Value::Array(db.sorgu(&format!("SELECT * FROM {tbl}"), &[])?));
    }
    Ok(json!({"uygulama": "yks-app", "surum": 1, "tarih": simdi(), "tablolar": m}))
}

pub fn yedek_al(db: &Db, v: &Value) -> Result<Value> {
    let ad = format!("yedek_{}", Local::now().format("%Y%m%d_%H%M%S_%3f"));
    let dizin = s(v, "hedef_dizin").map(std::path::PathBuf::from).unwrap_or_else(|| db.dizin.join("yedekler"));
    std::fs::create_dir_all(&dizin)?;
    let json_yol = dizin.join(format!("{ad}.json"));
    std::fs::write(&json_yol, serde_json::to_string_pretty(&yedek_json(db)?)?)?;
    let db_yol = dizin.join(format!("{ad}.db"));
    db.conn.execute("VACUUM INTO ?", [db_yol.to_string_lossy().to_string()])?;
    Ok(json!({"json": json_yol.to_string_lossy(), "db": db_yol.to_string_lossy(), "not": "PDF ve fotoğraflar veri dizininde: kitaplar/ ve fotolar/. Tam yedek için tüm klasörü kopyala."}))
}

/// JSON yedekten geri yukler. Tum tablolari silip yeniden doldurur.
pub fn yedek_yukle(db: &Db, v: &Value) -> Result<Value> {
    let veri: Value = if let Some(y) = s(v, "yol") {
        serde_json::from_str(&std::fs::read_to_string(y)?)?
    } else {
        v.get("veri").cloned().ok_or_else(|| anyhow::anyhow!("yol ya da veri gerekli"))?
    };
    if veri["uygulama"] != "yks-app" {
        bail!("Bu bir yks-app yedeği değil");
    }
    // once guvenlik yedegi
    yedek_al(db, &json!({}))?;
    db.conn.execute_batch("PRAGMA foreign_keys=OFF;")?;
    // geri yuklemede silme/ekleme tetikleyicileri calismasin (binlerce silinen izi olusmasin)
    db.esitleme_modu(true);
    let tx = db.conn.unchecked_transaction()?;
    let mut sayim = serde_json::Map::new();
    for tbl in Db::tum_tablolar() {
        db.calis(&format!("DELETE FROM {tbl}"), &[])?;
        let mut k = 0;
        for satir in veri["tablolar"][tbl].as_array().cloned().unwrap_or_default() {
            if let Some(o) = satir.as_object() {
                let adlar: Vec<&String> = o.keys().collect();
                let soru: Vec<&str> = adlar.iter().map(|_| "?").collect();
                let deg: Vec<_> = o.values().map(|x| if x.is_array() || x.is_object() { t(x.to_string()) } else { json_to_sql(x) }).collect();
                let kolon: Vec<String> = adlar.iter().map(|a| a.to_string()).collect();
                db.calis(&format!("INSERT INTO {tbl}({}) VALUES({})", kolon.join(","), soru.join(",")), &deg)?;
                k += 1;
            }
        }
        sayim.insert(tbl.into(), json!(k));
    }
    // eski (v1) yedeklerde uid yok: yeni kimlik ver
    for tb in crate::db::ESITLENEN {
        db.calis(&format!("UPDATE {tb} SET uid=lower(hex(randomblob(16))), degisti={} WHERE uid IS NULL", crate::db::ZAMAN_SQL), &[])?;
    }
    tx.commit()?;
    db.esitleme_modu(false);
    db.conn.execute_batch("PRAGMA foreign_keys=ON;")?;
    Ok(json!({"yuklenen": sayim}))
}

pub fn hatalar_csv(db: &Db) -> Result<Value> {
    let rows = db.sorgu("SELECT id, tarih, ders, konu, kaynak, sayfa, soru_no, secilen, dogru_cevap, etiket, neden, kaliplar, durum, seviye, sonraki_tekrar FROM hata ORDER BY tarih", &[])?;
    let bas = ["id", "tarih", "ders", "konu", "kaynak", "sayfa", "soru_no", "secilen", "dogru_cevap", "etiket", "neden", "kaliplar", "durum", "seviye", "sonraki_tekrar"];
    let mut csv = bas.join(";") + "\n";
    for r in rows {
        let satir: Vec<String> = bas.iter().map(|k| {
            let x = &r[*k];
            let s = match x { Value::Null => String::new(), Value::String(s) => s.clone(), o => o.to_string() };
            format!("\"{}\"", s.replace('"', "\"\""))
        }).collect();
        csv += &(satir.join(";") + "\n");
    }
    let yol = db.dizin.join("yedekler").join(format!("hatalar_{}.csv", Local::now().format("%Y%m%d_%H%M%S")));
    std::fs::write(&yol, format!("\u{feff}{csv}"))?;
    Ok(json!({"yol": yol.to_string_lossy(), "csv": csv}))
}

/// Yapay zeka ajanlari icin salt-okunur SQL (sadece SELECT / WITH / PRAGMA table_info).
pub fn sql_oku(db: &Db, v: &Value) -> Result<Value> {
    let sql = rs(v, "sql")?;
    let k = sql.trim_start().to_lowercase();
    if !(k.starts_with("select") || k.starts_with("with") || k.starts_with("pragma table_info")) {
        bail!("sql_oku sadece SELECT/WITH sorgularina izin verir. Yazmak icin ilgili komutu kullan.");
    }
    if sql.contains(';') && sql.trim_end().trim_end_matches(';').contains(';') {
        bail!("tek sorgu gonder");
    }
    db.conn.execute_batch("PRAGMA query_only=ON;")?;
    let r = db.sorgu(sql.trim_end().trim_end_matches(';'), &[]);
    db.conn.execute_batch("PRAGMA query_only=OFF;")?;
    Ok(Value::Array(r?))
}

pub fn sema(db: &Db) -> Result<Value> {
    let mut m = serde_json::Map::new();
    for tbl in Db::tum_tablolar() {
        let kolon: Vec<Value> = db.sorgu(&format!("PRAGMA table_info({tbl})"), &[])?.into_iter().map(|c| json!(format!("{} {}", c["name"].as_str().unwrap_or(""), c["type"].as_str().unwrap_or("")))).collect();
        m.insert(tbl.into(), Value::Array(kolon));
    }
    let _ = n(0);
    Ok(Value::Object(m))
}
