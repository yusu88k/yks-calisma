//! Deneme takibi, net hesabi, sure hedefleri, puan ve siralama tahmini, senaryolar.
use crate::ayar::{self, bugun_str};
use crate::db::{n, t, Db};
use crate::kitap;
use crate::util::*;
use anyhow::Result;
use serde_json::{json, Value};

pub fn test_neti(dt: &Value, ceza: f64) -> (f64, f64) {
    let d = dt["dogru"].as_f64().unwrap_or(0.0);
    let y = dt["yanlis"].as_f64().unwrap_or(0.0);
    let net = dt["net_elle"].as_f64().unwrap_or(d - y / ceza);
    let id = dt["isl_dogru"].as_f64().unwrap_or(0.0);
    let iy = dt["isl_yanlis"].as_f64().unwrap_or(0.0);
    let temiz = if dt["net_elle"].is_null() { (d - id) - (y - iy) / ceza } else { net };
    (yuvarla(net, 2), yuvarla(temiz, 2))
}

fn sure_durumu(db: &Db, ders: &str, sure: Option<i64>) -> Value {
    let Some(sure) = sure else { return Value::Null };
    let h = ayar::ayar(db, "sure_hedefleri").unwrap_or(Value::Null);
    let Some(hd) = h.get(ders) else { return Value::Null };
    if let Some(tavan) = hd["tavan"].as_i64() {
        if sure > tavan {
            return json!({"durum": "asildi", "metin": format!("{ders}: {sure} dk, tavan {tavan} dk ({} dk fazla)", sure - tavan)});
        }
        return json!({"durum": "iyi", "metin": format!("{ders}: {sure}/{tavan} dk")});
    }
    if let Some(taban) = hd["taban"].as_i64() {
        if sure < taban {
            return json!({"durum": "az", "metin": format!("{ders}: {sure} dk, en az {taban} dk ayırmalıydın")});
        }
        return json!({"durum": "iyi", "metin": format!("{ders}: {sure} dk (en az {taban})")});
    }
    Value::Null
}

pub fn deneme_zengin(db: &Db, mut d: Value) -> Result<Value> {
    let id = d["id"].as_i64().unwrap_or(0);
    let ceza = d["ceza_orani"].as_f64().filter(|x| *x > 0.0).unwrap_or(4.0);
    let mut toplam = 0.0;
    let mut temiz_toplam = 0.0;
    let mut testler = Vec::new();
    for mut dt in db.sorgu("SELECT * FROM deneme_test WHERE deneme_id=? ORDER BY sira, id", &[n(id)])? {
        let (net, temiz) = test_neti(&dt, ceza);
        toplam += net;
        temiz_toplam += temiz;
        dt["net"] = json!(net);
        dt["temiz_net"] = json!(temiz);
        dt["sure"] = sure_durumu(db, dt["ders"].as_str().unwrap_or(""), dt["sure_dk"].as_i64());
        testler.push(dt);
    }
    d["testler"] = Value::Array(testler);
    d["toplam_net"] = json!(yuvarla(toplam, 2));
    d["temiz_net"] = json!(yuvarla(temiz_toplam, 2));
    d["hata_sayisi"] = json!(db.sayi("SELECT COUNT(*) FROM hata WHERE deneme_id=?", &[n(id)])?);
    Ok(d)
}

pub fn denemeler(db: &Db, v: &Value) -> Result<Value> {
    let rows = match s(v, "tur") {
        Some(tr) => db.sorgu("SELECT * FROM deneme WHERE tur=? ORDER BY tarih DESC, id DESC", &[t(tr)])?,
        None => db.sorgu("SELECT * FROM deneme ORDER BY tarih DESC, id DESC", &[])?,
    };
    let mut out = Vec::new();
    for d in rows {
        out.push(deneme_zengin(db, d)?);
    }
    Ok(Value::Array(out))
}

pub fn deneme_detay(db: &Db, id: i64) -> Result<Value> {
    let d = db.getir("deneme", id)?;
    let mut d = deneme_zengin(db, d)?;
    d["hatalar"] = crate::hata::hatalar(db, &json!({"deneme_id": id}))?;
    Ok(d)
}

/// {deneme..., testler:[{ders, soru_sayisi, dogru, yanlis, bos, isl_*, net_elle, sure_dk}]}
pub fn deneme_kaydet(db: &Db, v: &Value) -> Result<Value> {
    let mut d = v.clone();
    if d.get("ceza_orani").map(|x| x.is_null()).unwrap_or(true) {
        d["ceza_orani"] = json!(ayar::ceza(db));
    }
    if d.get("tarih").map(|x| x.is_null()).unwrap_or(true) {
        d["tarih"] = json!(bugun_str(db));
    }
    let tx = db.conn.unchecked_transaction()?;
    let id = db.kaydet("deneme", &d)?;
    if let Some(ts_) = v.get("testler").and_then(|x| x.as_array()) {
        db.calis("DELETE FROM deneme_test WHERE deneme_id=?", &[n(id)])?;
        for (k, dt) in ts_.iter().enumerate() {
            let mut g = dt.clone();
            g["deneme_id"] = json!(id);
            g["sira"] = json!(k);
            if let Some(o) = g.as_object_mut() {
                o.remove("id");
                // bos verilmediyse soru sayisindan hesapla
                if o.get("bos").map(|x| x.is_null()).unwrap_or(true) {
                    let ss = o.get("soru_sayisi").and_then(|x| x.as_i64()).unwrap_or(0);
                    let dd = o.get("dogru").and_then(|x| x.as_i64()).unwrap_or(0);
                    let yy = o.get("yanlis").and_then(|x| x.as_i64()).unwrap_or(0);
                    o.insert("bos".into(), json!((ss - dd - yy).max(0)));
                }
            }
            db.kaydet("deneme_test", &g)?;
        }
    }
    tx.commit()?;
    deneme_detay(db, id)
}

/// Deneme kitabindan (PDF + cevap anahtari) optik ile deneme: her test puanlanir, yanlislar hata defterine gider.
/// {kitap_id, ad, tarih, yayin, tur, testler:[{test_id, cevaplar, sure_dk, islenmemis:[no]}]}
pub fn deneme_optik_kaydet(db: &Db, v: &Value) -> Result<Value> {
    let kitap_id = ri(v, "kitap_id")?;
    let kitap = db.getir("kitap", kitap_id)?;
    let ceza = f(v, "ceza_orani").unwrap_or_else(|| ayar::ceza(db));
    let tarih_s = s(v, "tarih").unwrap_or_else(|| bugun_str(db));
    let did = db.kaydet("deneme", &json!({"ad": s(v, "ad").or_else(|| kitap["ad"].as_str().map(String::from)), "tarih": tarih_s,
        "yayin": v.get("yayin").filter(|x| !x.is_null()).unwrap_or(&kitap["yayin"]), "tur": s(v, "tur").unwrap_or_else(|| "TYT".into()),
        "ceza_orani": ceza, "kitap_id": kitap_id, "toplam_sure_dk": v.get("toplam_sure_dk"), "notlar": v.get("notlar")}))?;
    let mut sonuclar = Vec::new();
    for (k, tv) in v.get("testler").and_then(|x| x.as_array()).cloned().unwrap_or_default().iter().enumerate() {
        let test_id = ri(tv, "test_id")?;
        let tst = db.getir("test", test_id)?;
        let mut istek = tv.clone();
        istek["deneme_id"] = json!(did);
        istek["tarih"] = json!(tarih_s);
        istek["ceza_orani"] = json!(ceza);
        if let Some(sd) = i(tv, "sure_dk") {
            istek["sure_sn"] = json!(sd * 60);
        }
        let r = kitap::cozum_kaydet(db, &istek)?;
        let soru_sayisi = db.sayi("SELECT COUNT(*) FROM soru WHERE test_id=?", &[n(test_id)])?;
        db.kaydet("deneme_test", &json!({"deneme_id": did, "ders": tst["ders"].as_str().or(tst["ad"].as_str()).unwrap_or("?"),
            "soru_sayisi": soru_sayisi, "dogru": r["dogru"], "yanlis": r["yanlis"], "bos": r["bos"],
            "isl_dogru": r["islenmemis"]["dogru"], "isl_yanlis": r["islenmemis"]["yanlis"], "isl_bos": r["islenmemis"]["bos"],
            "sure_dk": tv.get("sure_dk"), "test_id": test_id, "sira": k}))?;
        sonuclar.push(r);
    }
    let mut d = deneme_detay(db, did)?;
    d["test_sonuclari"] = Value::Array(sonuclar);
    Ok(d)
}

/// Deneme grafigi: her ders icin tarih sirali net ve yanlis serileri.
pub fn deneme_grafik(db: &Db, v: &Value) -> Result<Value> {
    let tur = s(v, "tur").unwrap_or_else(|| "TYT".into());
    let mut seriler: std::collections::BTreeMap<String, Vec<Value>> = Default::default();
    let mut toplam = Vec::new();
    for d in db.sorgu("SELECT * FROM deneme WHERE tur=? ORDER BY tarih, id", &[t(&tur)])? {
        let d = deneme_zengin(db, d)?;
        toplam.push(json!({"tarih": d["tarih"], "ad": d["ad"], "net": d["toplam_net"]}));
        for dt in d["testler"].as_array().cloned().unwrap_or_default() {
            seriler.entry(dt["ders"].as_str().unwrap_or("?").to_string()).or_default().push(json!({
                "tarih": d["tarih"], "ad": d["ad"], "net": dt["net"], "temiz_net": dt["temiz_net"], "yanlis": dt["yanlis"], "sure_dk": dt["sure_dk"]}));
        }
    }
    Ok(json!({"tur": tur, "toplam": toplam, "dersler": seriler}))
}

// ---------------- Puan ----------------

pub fn ders_anahtari(tur: &str, ders: &str) -> Option<&'static str> {
    let d = ders.to_lowercase();
    let tyt = tur.to_uppercase() != "AYT";
    if tyt {
        if d.contains("türk") || d.contains("turk") || d.contains("paragraf") { return Some("tyt_turkce"); }
        if d.contains("sosyal") || d.contains("tarih") || d.contains("coğ") || d.contains("felsefe") || d.contains("din") { return Some("tyt_sosyal"); }
        if d.contains("mat") || d.contains("geometri") { return Some("tyt_mat"); }
        if d.contains("fen") || d.contains("fizik") || d.contains("kimya") || d.contains("biyo") { return Some("tyt_fen"); }
    } else {
        if d.contains("mat") || d.contains("geometri") { return Some("ayt_mat"); }
        if d.contains("fizik") { return Some("ayt_fizik"); }
        if d.contains("kimya") { return Some("ayt_kimya"); }
        if d.contains("biyo") { return Some("ayt_biyoloji"); }
    }
    None
}

const ALANLAR: [&str; 8] = ["tyt_turkce", "tyt_sosyal", "tyt_mat", "tyt_fen", "ayt_mat", "ayt_fizik", "ayt_kimya", "ayt_biyoloji"];

fn sira_tahmini(tablo: &Value, puan: f64) -> Option<f64> {
    let mut pts: Vec<(f64, f64)> = tablo.as_array()?.iter().filter_map(|x| Some((x["puan"].as_f64()?, x["sira"].as_f64()?))).collect();
    if pts.len() < 2 {
        return None;
    }
    pts.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let (mut a, mut b) = (pts[0], pts[1]);
    for w in pts.windows(2) {
        a = w[0];
        b = w[1];
        if puan <= w[1].0 {
            break;
        }
    }
    let r = a.1 + (puan - a.0) * (b.1 - a.1) / (b.0 - a.0);
    Some(r.max(1.0).round())
}

/// netler: {tyt_turkce, ..., ayt_biyoloji}, obp opsiyonel
pub fn puan_hesapla(db: &Db, v: &Value) -> Result<Value> {
    let ay = ayar::ayarlar(db)?;
    let k = &ay["katsayilar"];
    let netler = v.get("netler").cloned().unwrap_or(v.clone());
    let mut ham = k["sabit"].as_f64().unwrap_or(0.0);
    let mut katki = serde_json::Map::new();
    for a in ALANLAR {
        let net = f(&netler, a).unwrap_or(0.0);
        let c = k[a].as_f64().unwrap_or(0.0);
        ham += net * c;
        katki.insert(a.into(), json!(yuvarla(net * c, 2)));
    }
    let obp = f(v, "obp").or_else(|| ay["obp"].as_f64()).unwrap_or(0.0);
    let obp_k = obp * k["obp_katsayi"].as_f64().unwrap_or(0.12);
    let yer = ham + obp_k;
    let hedef = ay["hedef_puan"].as_f64().unwrap_or(0.0);
    let fark = hedef - yer;
    let tyt_net: f64 = ALANLAR[..4].iter().map(|a| f(&netler, a).unwrap_or(0.0)).sum();
    let ayt_net: f64 = ALANLAR[4..].iter().map(|a| f(&netler, a).unwrap_or(0.0)).sum();
    let gereken = if fark > 0.0 {
        json!({
            "ayt_mat_net": yuvarla(fark / k["ayt_mat"].as_f64().unwrap_or(3.0), 1),
            "tyt_net": yuvarla(fark / k["tyt_mat"].as_f64().unwrap_or(1.32), 1),
            "ayt_fen_net": yuvarla(fark / k["ayt_kimya"].as_f64().unwrap_or(3.07), 1)
        })
    } else { Value::Null };
    Ok(json!({
        "ham_say": yuvarla(ham, 2), "obp_katki": yuvarla(obp_k, 2), "yerlestirme": yuvarla(yer, 2),
        "tyt_net": yuvarla(tyt_net, 2), "ayt_net": yuvarla(ayt_net, 2), "katkilar": katki,
        "hedef_puan": hedef, "hedefe_fark": yuvarla(fark, 2), "gereken": gereken,
        "sira_tahmini": sira_tahmini(&ay["puan_sira_tablosu"], yer),
        "hedef_bolumler": ay["hedef_bolumler"],
        "uyari": "Bu bir tahmindir. ÖSYM net-sıralama tablosu yayımlamaz, katsayılar her yıl değişir."
    }))
}

pub fn puan_senaryolar(db: &Db, v: &Value) -> Result<Value> {
    let mut out = Vec::new();
    for sc in v.get("senaryolar").and_then(|x| x.as_array()).cloned().unwrap_or_default() {
        let mut r = puan_hesapla(db, &sc)?;
        r["ad"] = sc.get("ad").cloned().unwrap_or(Value::Null);
        r["netler"] = sc.get("netler").cloned().unwrap_or(Value::Null);
        out.push(r);
    }
    Ok(Value::Array(out))
}

/// Son TYT ve son AYT denemesinden netleri ceker, hedef netlerle karsilastirir.
pub fn guncel_netler(db: &Db) -> Result<Value> {
    let mut netler = serde_json::Map::new();
    let mut kaynaklar = Vec::new();
    for tur in ["TYT", "AYT"] {
        if let Some(d) = db.tek("SELECT * FROM deneme WHERE tur=? ORDER BY tarih DESC, id DESC LIMIT 1", &[t(tur)])? {
            let d = deneme_zengin(db, d)?;
            kaynaklar.push(json!({"tur": tur, "ad": d["ad"], "tarih": d["tarih"]}));
            for dt in d["testler"].as_array().cloned().unwrap_or_default() {
                if let Some(a) = ders_anahtari(tur, dt["ders"].as_str().unwrap_or("")) {
                    let onceki = netler.get(a).and_then(|x| x.as_f64()).unwrap_or(0.0);
                    netler.insert(a.into(), json!(yuvarla(onceki + dt["net"].as_f64().unwrap_or(0.0), 2)));
                }
            }
        }
    }
    let hedef = ayar::ayar(db, "hedef_netler")?;
    let mut fark = serde_json::Map::new();
    for a in ALANLAR {
        let h = hedef[a].as_f64().unwrap_or(0.0);
        let m = netler.get(a).and_then(|x| x.as_f64()).unwrap_or(0.0);
        fark.insert(a.into(), json!({"mevcut": m, "hedef": h, "fark": yuvarla(h - m, 2)}));
    }
    Ok(json!({"netler": netler, "kaynak": kaynaklar, "karsilastirma": fark}))
}
