//! Kitaplar (PDF + kitap paketi), testler, sorular, cevap anahtari, optik cozum ve otomatik puanlama.
use crate::ayar::{self, bugun_str};
use crate::db::{n, t, Db};
use crate::hata;
use crate::util::*;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

fn pdf_kopyala(db: &Db, kitap_id: i64, kaynak: &Path) -> Result<String> {
    if !kaynak.exists() {
        bail!("PDF bulunamadi: {}", kaynak.display());
    }
    // klasor adi kitabin uid'si: telefonda ve PC'de ayni yol (esitlemede cakisma olmaz)
    let klasor = kitap_klasoru(db, kitap_id)?;
    let hedef_dizin = db.dizin.join("kitaplar").join(&klasor);
    std::fs::create_dir_all(&hedef_dizin)?;
    let hedef = hedef_dizin.join("kitap.pdf");
    if kaynak.canonicalize().ok() != hedef.canonicalize().ok() {
        std::fs::copy(kaynak, &hedef)?;
    }
    Ok(format!("kitaplar/{klasor}/kitap.pdf"))
}

fn kitap_klasoru(db: &Db, kitap_id: i64) -> Result<String> {
    // mevcut PDF varsa ayni klasoru kullan
    if let Some(p) = db.tek("SELECT pdf, uid FROM kitap WHERE id=?", &[n(kitap_id)])? {
        if let Some(yol) = p["pdf"].as_str() {
            if let Some(k) = yol.strip_prefix("kitaplar/").and_then(|x| x.split('/').next()) { return Ok(k.to_string()); }
        }
        if let Some(u) = p["uid"].as_str() { return Ok(u.to_string()); }
    }
    Ok(kitap_id.to_string())
}

pub fn kitap_ekle(db: &Db, v: &Value) -> Result<Value> {
    let ad = rs(v, "ad")?;
    let id = db.kaydet("kitap", &json!({"ad": ad, "ders": v.get("ders"), "yayin": v.get("yayin"), "tur": s(v, "tur").unwrap_or_else(|| "soru bankası".into()),
        "sayfa_ofset": i(v, "sayfa_ofset").unwrap_or(0), "kaynak_id": v.get("kaynak_id"), "notlar": v.get("notlar"), "olusturma": simdi()}))?;
    if let Some(p) = s(v, "pdf_yolu") {
        let rel = pdf_kopyala(db, id, Path::new(&p))?;
        db.calis("UPDATE kitap SET pdf=? WHERE id=?", &[t(rel), n(id)])?;
    } else if let Some(b64) = s(v, "pdf_base64") {
        use base64::Engine;
        let veri = base64::engine::general_purpose::STANDARD.decode(b64.split(',').next_back().unwrap_or(""))?;
        let klasor = kitap_klasoru(db, id)?;
        let d = db.dizin.join("kitaplar").join(&klasor);
        std::fs::create_dir_all(&d)?;
        std::fs::write(d.join("kitap.pdf"), veri)?;
        db.calis("UPDATE kitap SET pdf=? WHERE id=?", &[t(format!("kitaplar/{klasor}/kitap.pdf")), n(id)])?;
    }
    Ok(json!({"id": id}))
}

/// Kitap paketi (bkz. docs/KITAP_PAKETI.md) ice alir. kitap_id verilirse o kitabi gunceller (testler ad ile eslesir).
pub fn paket_ice_al(db: &Db, v: &Value) -> Result<Value> {
    let (paket, taban): (Value, Option<PathBuf>) = if let Some(yol) = s(v, "yol") {
        let p = PathBuf::from(&yol);
        let metin = std::fs::read_to_string(&p).map_err(|e| anyhow!("paket okunamadi ({yol}): {e}"))?;
        (serde_json::from_str(&metin)?, p.parent().map(|x| x.to_path_buf()))
    } else {
        (v.get("paket").cloned().ok_or_else(|| anyhow!("yol ya da paket gerekli"))?, None)
    };
    let k = paket.get("kitap").cloned().unwrap_or(json!({}));
    let kitap_id = match i(v, "kitap_id") {
        Some(id) => {
            let mut g = k.clone();
            if let Some(o) = g.as_object_mut() {
                o.insert("id".into(), json!(id));
            }
            db.kaydet("kitap", &g)?;
            id
        }
        None => {
            let ad = s(&k, "ad").ok_or_else(|| anyhow!("paket.kitap.ad eksik"))?;
            if let Some(var) = db.tek("SELECT id FROM kitap WHERE ad=?", &[t(&ad)])? {
                let id = var["id"].as_i64().unwrap_or(0);
                let mut g = k.clone();
                g["id"] = json!(id);
                db.kaydet("kitap", &g)?;
                id
            } else {
                let mut g = k.clone();
                g["olusturma"] = json!(simdi());
                db.kaydet("kitap", &g)?
            }
        }
    };
    // PDF
    let pdf_kaynak = s(v, "pdf_yolu").or_else(|| s(&paket, "pdf"));
    if let Some(p) = pdf_kaynak {
        let mut yol = PathBuf::from(&p);
        if yol.is_relative() {
            if let Some(tb) = &taban {
                yol = tb.join(yol);
            }
        }
        if yol.exists() {
            let rel = pdf_kopyala(db, kitap_id, &yol)?;
            db.calis("UPDATE kitap SET pdf=? WHERE id=?", &[t(rel), n(kitap_id)])?;
        }
    }
    if let Some(ss) = i(&paket, "sayfa_sayisi").or_else(|| i(&k, "sayfa_sayisi")) {
        db.calis("UPDATE kitap SET sayfa_sayisi=? WHERE id=?", &[n(ss), n(kitap_id)])?;
    }
    let mut test_say = 0;
    let mut soru_say = 0;
    let bos = vec![];
    for (ti, tst) in paket.get("testler").and_then(|x| x.as_array()).unwrap_or(&bos).iter().enumerate() {
        let ad = s(tst, "ad").unwrap_or_else(|| format!("Test {}", ti + 1));
        let mevcut = db.tek("SELECT id FROM test WHERE kitap_id=? AND ad=?", &[n(kitap_id), t(&ad)])?;
        let mut tv = json!({"kitap_id": kitap_id, "ad": ad, "ders": tst.get("ders").or(k.get("ders")), "konu": tst.get("konu"),
            "sira": i(tst, "sira").unwrap_or(ti as i64), "sayfa_bas": tst.get("sayfa_bas"), "sayfa_bit": tst.get("sayfa_bit"),
            "sik_sayisi": i(tst, "sik_sayisi").unwrap_or(5), "sure_dk": tst.get("sure_dk")});
        if let Some(m) = &mevcut {
            tv["id"] = m["id"].clone();
        }
        let test_id = db.kaydet("test", &tv)?;
        test_say += 1;
        for sr in tst.get("sorular").and_then(|x| x.as_array()).unwrap_or(&bos) {
            soru_upsert(db, test_id, sr)?;
            soru_say += 1;
        }
        // cevap anahtari string olarak da gelebilir: "ABCDA..."
        if let Some(anahtar) = s(tst, "cevap_anahtari") {
            cevap_anahtari_uygula(db, test_id, &anahtar, i(tst, "ilk_no").unwrap_or(1))?;
        }
    }
    Ok(json!({"kitap_id": kitap_id, "test": test_say, "soru": soru_say}))
}

pub fn soru_upsert(db: &Db, test_id: i64, sr: &Value) -> Result<i64> {
    let no = ri(sr, "no")?;
    let mevcut = db.tek("SELECT id FROM soru WHERE test_id=? AND no=?", &[n(test_id), n(no)])?;
    let mut g = Map::new();
    g.insert("test_id".into(), json!(test_id));
    g.insert("no".into(), json!(no));
    for k in ["sayfa", "x", "y", "w", "h", "ekler", "cevap", "konu", "tip", "zorluk"] {
        if let Some(x) = sr.get(k) {
            let x = if k == "cevap" { json!(x.as_str().map(|c| c.trim().to_uppercase())) } else { x.clone() };
            g.insert(k.into(), x);
        }
    }
    if let Some(m) = mevcut {
        g.insert("id".into(), m["id"].clone());
    }
    db.kaydet("soru", &Value::Object(g))
}

pub fn cevap_anahtari_uygula(db: &Db, test_id: i64, anahtar: &str, ilk_no: i64) -> Result<usize> {
    // "1-A 2-B" ya da "ABCDE" ya da "A,B,C"
    let temiz: Vec<String> = if anahtar.contains('-') || anahtar.contains('.') && anahtar.chars().any(|c| c.is_ascii_digit()) {
        let mut v = Vec::new();
        for parca in anahtar.split(|c: char| c.is_whitespace() || c == ',' || c == ';') {
            if let Some(h) = parca.chars().rev().find(|c| c.is_ascii_alphabetic()) {
                v.push(h.to_ascii_uppercase().to_string());
            }
        }
        v
    } else {
        anahtar.chars().filter(|c| c.is_ascii_alphabetic() || *c == '_' || *c == '?').map(|c| c.to_ascii_uppercase().to_string()).collect()
    };
    for (k, c) in temiz.iter().enumerate() {
        let cevap = if c == "_" || c == "?" { Value::Null } else { json!(c) };
        soru_upsert(db, test_id, &json!({"no": ilk_no + k as i64, "cevap": cevap}))?;
    }
    Ok(temiz.len())
}

pub fn cevap_anahtari_gir(db: &Db, v: &Value) -> Result<Value> {
    let test_id = ri(v, "test_id")?;
    let n_ = cevap_anahtari_uygula(db, test_id, &rs(v, "anahtar")?, i(v, "ilk_no").unwrap_or(1))?;
    Ok(json!({"guncellenen": n_}))
}

pub fn test_olustur(db: &Db, v: &Value) -> Result<Value> {
    let kitap_id = ri(v, "kitap_id")?;
    let k = db.getir("kitap", kitap_id)?;
    let sira = db.sayi("SELECT MAX(sira) FROM test WHERE kitap_id=?", &[n(kitap_id)])? as i64 + 1;
    let id = db.kaydet("test", &json!({"kitap_id": kitap_id, "ad": rs(v, "ad")?, "ders": v.get("ders").filter(|x| !x.is_null()).unwrap_or(&k["ders"]),
        "konu": v.get("konu"), "sira": sira, "sayfa_bas": v.get("sayfa_bas"), "sayfa_bit": v.get("sayfa_bit"),
        "sik_sayisi": i(v, "sik_sayisi").unwrap_or(5), "sure_dk": v.get("sure_dk")}))?;
    let adet = i(v, "soru_sayisi").unwrap_or(0);
    for no in 1..=adet {
        soru_upsert(db, id, &json!({"no": no}))?;
    }
    if let Some(a) = s(v, "anahtar") {
        cevap_anahtari_uygula(db, id, &a, 1)?;
    }
    Ok(json!({"id": id}))
}

pub fn kitaplar(db: &Db) -> Result<Value> {
    let mut out = Vec::new();
    for mut k in db.sorgu("SELECT * FROM kitap ORDER BY id DESC", &[])? {
        let id = k["id"].as_i64().unwrap_or(0);
        k["test_sayisi"] = json!(db.sayi("SELECT COUNT(*) FROM test WHERE kitap_id=?", &[n(id)])?);
        k["soru_sayisi"] = json!(db.sayi("SELECT COUNT(*) FROM soru s JOIN test t ON t.id=s.test_id WHERE t.kitap_id=?", &[n(id)])?);
        k["anahtarli"] = json!(db.sayi("SELECT COUNT(*) FROM soru s JOIN test t ON t.id=s.test_id WHERE t.kitap_id=? AND s.cevap IS NOT NULL", &[n(id)])?);
        k["kutulu"] = json!(db.sayi("SELECT COUNT(*) FROM soru s JOIN test t ON t.id=s.test_id WHERE t.kitap_id=? AND s.w IS NOT NULL", &[n(id)])?);
        k["cozulen_test"] = json!(db.sayi("SELECT COUNT(DISTINCT c.test_id) FROM cozum c JOIN test t ON t.id=c.test_id WHERE t.kitap_id=?", &[n(id)])?);
        k["hata_sayisi"] = json!(db.sayi("SELECT COUNT(*) FROM hata WHERE kitap_id=?", &[n(id)])?);
        out.push(k);
    }
    Ok(Value::Array(out))
}

pub fn kitap_detay(db: &Db, id: i64) -> Result<Value> {
    let mut k = db.getir("kitap", id)?;
    let mut testler = Vec::new();
    for mut tst in db.sorgu("SELECT * FROM test WHERE kitap_id=? ORDER BY sira, id", &[n(id)])? {
        let tid = tst["id"].as_i64().unwrap_or(0);
        tst["soru_sayisi"] = json!(db.sayi("SELECT COUNT(*) FROM soru WHERE test_id=?", &[n(tid)])?);
        tst["anahtarli"] = json!(db.sayi("SELECT COUNT(*) FROM soru WHERE test_id=? AND cevap IS NOT NULL", &[n(tid)])?);
        tst["kutulu"] = json!(db.sayi("SELECT COUNT(*) FROM soru WHERE test_id=? AND w IS NOT NULL", &[n(tid)])?);
        tst["son_cozum"] = db.tek("SELECT id, tarih, dogru, yanlis, bos, net, sure_sn FROM cozum WHERE test_id=? ORDER BY id DESC LIMIT 1", &[n(tid)])?.unwrap_or(Value::Null);
        tst["cozum_sayisi"] = json!(db.sayi("SELECT COUNT(*) FROM cozum WHERE test_id=?", &[n(tid)])?);
        testler.push(tst);
    }
    k["testler"] = Value::Array(testler);
    Ok(k)
}

pub fn test_detay(db: &Db, id: i64) -> Result<Value> {
    let mut tst = db.getir("test", id)?;
    let kitap = db.getir("kitap", tst["kitap_id"].as_i64().unwrap_or(0))?;
    tst["kitap"] = kitap;
    tst["sorular"] = Value::Array(db.sorgu(
        "SELECT s.*, (SELECT COUNT(*) FROM hata h WHERE h.soru_id=s.id) AS hata_sayisi FROM soru s WHERE s.test_id=? ORDER BY s.no",
        &[n(id)],
    )?);
    tst["cozumler"] = Value::Array(db.sorgu("SELECT * FROM cozum WHERE test_id=? ORDER BY id DESC", &[n(id)])?);
    Ok(tst)
}

/// Kitabi paket formatinda disa aktarir (duzenleyip tekrar ice almak icin).
pub fn kitap_disa_aktar(db: &Db, id: i64) -> Result<Value> {
    let k = db.getir("kitap", id)?;
    let mut testler = Vec::new();
    for tst in db.sorgu("SELECT * FROM test WHERE kitap_id=? ORDER BY sira, id", &[n(id)])? {
        let sorular = db.sorgu("SELECT no, sayfa, x, y, w, h, ekler, cevap, konu, tip, zorluk FROM soru WHERE test_id=? ORDER BY no", &[n(tst["id"].as_i64().unwrap_or(0))])?;
        let sorular: Vec<Value> = sorular.into_iter().map(|mut s| {
            if let Some(o) = s.as_object_mut() { o.retain(|_, v| !v.is_null()); }
            s
        }).collect();
        testler.push(json!({"ad": tst["ad"], "ders": tst["ders"], "konu": tst["konu"], "sira": tst["sira"], "sayfa_bas": tst["sayfa_bas"],
            "sayfa_bit": tst["sayfa_bit"], "sik_sayisi": tst["sik_sayisi"], "sure_dk": tst["sure_dk"], "sorular": sorular}));
    }
    Ok(json!({"surum": 1, "kitap": {"ad": k["ad"], "ders": k["ders"], "yayin": k["yayin"], "tur": k["tur"], "sayfa_ofset": k["sayfa_ofset"], "sayfa_sayisi": k["sayfa_sayisi"]},
        "pdf": k["pdf"].as_str().map(|p| db.dizin.join(p).to_string_lossy().to_string()), "testler": testler}))
}

/// Optik cozumu puanlar. Yanlislari (ve istenirse boslari) hata defterine atar.
/// Ayni soru icin aktif hata varsa yenisini acmaz, tekrar kaydi dusup seviyesini sifirlar.
pub fn cozum_kaydet(db: &Db, v: &Value) -> Result<Value> {
    let test_id = ri(v, "test_id")?;
    let tst = db.getir("test", test_id)?;
    let kitap = db.getir("kitap", tst["kitap_id"].as_i64().unwrap_or(0))?;
    let cevaplar = v.get("cevaplar").cloned().unwrap_or(json!({}));
    let sureler = v.get("sureler").cloned().unwrap_or(Value::Null);
    let hatalari_ekle = b(v, "hatalari_ekle").unwrap_or(true);
    let bos_hata = b(v, "bos_hata").unwrap_or(false);
    let islenmemis: Vec<i64> = v.get("islenmemis").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_i64()).collect()).unwrap_or_default();
    let ceza = f(v, "ceza_orani").unwrap_or_else(|| ayar::ceza(db));
    let tarih_s = s(v, "tarih").unwrap_or_else(|| bugun_str(db));
    let sorular = db.sorgu("SELECT * FROM soru WHERE test_id=? ORDER BY no", &[n(test_id)])?;
    let (mut d, mut y, mut bs, mut anahtarsiz) = (0i64, 0i64, 0i64, 0i64);
    let (mut idog, mut iyan, mut ibos) = (0i64, 0i64, 0i64);
    let mut yanlislar = Vec::new();
    let mut tekrar_dogru = Vec::new();
    let ilk_cozum = db.sayi("SELECT COUNT(*) FROM cozum WHERE test_id=?", &[n(test_id)])? == 0.0;
    let cozum_id = db.kaydet("cozum", &json!({"test_id": test_id, "tarih": tarih_s, "bas": v.get("bas"), "sure_sn": v.get("sure_sn"),
        "cevaplar": cevaplar, "sureler": sureler, "deneme_id": v.get("deneme_id"), "notlar": v.get("notlar")}))?;
    for sr in &sorular {
        let no = sr["no"].as_i64().unwrap_or(0);
        let key = no.to_string();
        let secilen = cevaplar.get(&key).and_then(|x| x.as_str()).map(|x| x.trim().to_uppercase()).filter(|x| !x.is_empty());
        let dogru = sr["cevap"].as_str().map(String::from);
        let isl = islenmemis.contains(&no);
        let Some(dogru) = dogru else {
            anahtarsiz += 1;
            continue;
        };
        let sure = sureler.get(&key).and_then(|x| x.as_i64());
        match &secilen {
            None => {
                bs += 1;
                if isl { ibos += 1; }
            }
            Some(sc) if *sc == dogru => {
                d += 1;
                if isl { idog += 1; }
                if let Some(h) = db.tek("SELECT id FROM hata WHERE soru_id=? AND durum='aktif'", &[n(sr["id"].as_i64().unwrap_or(0))])? {
                    let hid = h["id"].as_i64().unwrap_or(0);
                    hata::tekrar_sonuc_yaz(db, hid, true, Some(sc), "test", sure)?;
                    tekrar_dogru.push(hid);
                }
                continue;
            }
            Some(_) => {
                y += 1;
                if isl { iyan += 1; }
            }
        }
        if secilen.is_none() && !bos_hata {
            continue;
        }
        if !hatalari_ekle || isl {
            yanlislar.push(json!({"no": no, "secilen": secilen, "dogru": dogru, "hata_id": null, "islenmemis": isl}));
            continue;
        }
        let soru_id = sr["id"].as_i64().unwrap_or(0);
        let hata_id = if let Some(h) = db.tek("SELECT id FROM hata WHERE soru_id=? AND durum='aktif'", &[n(soru_id)])? {
            let hid = h["id"].as_i64().unwrap_or(0);
            hata::tekrar_sonuc_yaz(db, hid, false, secilen.as_deref(), "test", sure)?;
            hid
        } else {
            hata::hata_ekle(db, &json!({
                "tarih": tarih_s, "ders": tst["ders"].as_str().or(kitap["ders"].as_str()),
                "konu": sr["konu"].as_str().or(tst["konu"].as_str()),
                "kaynak": kitap["ad"], "kitap_id": kitap["id"], "test_id": test_id, "soru_id": soru_id,
                "sayfa": sr["sayfa"], "soru_no": no, "secilen": secilen.clone().unwrap_or_default(), "dogru_cevap": dogru,
                "etiket": if secilen.is_none() { json!("Z") } else { Value::Null },
                "cozum_id": cozum_id, "deneme_id": v.get("deneme_id"), "sure_sn": sure
            }))?["id"].as_i64().unwrap_or(0)
        };
        yanlislar.push(json!({"no": no, "secilen": secilen, "dogru": dogru, "hata_id": hata_id}));
    }
    let net = d as f64 - y as f64 / ceza;
    db.kaydet("cozum", &json!({"id": cozum_id, "dogru": d, "yanlis": y, "bos": bs, "net": yuvarla(net, 2)}))?;
    // kitap bir "test" birimli kaynaga bagliysa ilk cozumde ilerleme +1
    if ilk_cozum {
        if let Some(kid) = kitap["kaynak_id"].as_i64() {
            if let Ok(kay) = db.getir("kaynak", kid) {
                if kay["birim_turu"].as_str() == Some("test") {
                    crate::kaynak::ilerleme_ekle(db, &json!({"kaynak_id": kid, "miktar": 1, "tarih": tarih_s, "notlar": format!("{} çözüldü", tst["ad"].as_str().unwrap_or(""))}))?;
                }
            }
        }
    }
    Ok(json!({"cozum_id": cozum_id, "dogru": d, "yanlis": y, "bos": bs, "net": yuvarla(net, 2), "anahtarsiz": anahtarsiz,
        "islenmemis": {"dogru": idog, "yanlis": iyan, "bos": ibos}, "yanlislar": yanlislar, "kapanan_tekrar": tekrar_dogru}))
}
