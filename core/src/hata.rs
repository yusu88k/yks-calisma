//! Hata defteri: kayit, B/D/S/Z etiketi, etikete gore aralikli tekrar, analiz, yanlislardan karma deneme.
use crate::ayar::{self, bugun_str};
use crate::db::{n, t, Db};
use crate::util::*;
use anyhow::{bail, Result};
use rusqlite::types::Value as SqlValue;
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const HATA_SELECT: &str = "SELECT h.*, k.pdf AS pdf, k.ad AS kitap_ad, s.x, s.y, s.w, s.h, s.ekler, s.sayfa AS soru_sayfa, s.tip AS soru_tip,
  t.ad AS test_ad, t.sik_sayisi,
  (SELECT COUNT(*) FROM hata_tekrar r WHERE r.hata_id=h.id) AS tekrar_sayisi,
  (SELECT COUNT(*) FROM hata_tekrar r WHERE r.hata_id=h.id AND r.sonuc=0) AS basarisiz
  FROM hata h LEFT JOIN kitap k ON k.id=h.kitap_id LEFT JOIN soru s ON s.id=h.soru_id LEFT JOIN test t ON t.id=h.test_id";

pub fn araliklar(db: &Db, etiket: Option<&str>) -> Vec<i64> {
    let a = ayar::ayar(db, "tekrar_araliklari").unwrap_or(Value::Null);
    let k = etiket.filter(|e| !e.is_empty()).unwrap_or("?");
    a.get(k)
        .or_else(|| a.get("?"))
        .and_then(|x| x.as_array())
        .map(|v| v.iter().filter_map(|x| x.as_i64()).collect::<Vec<_>>())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| vec![1, 7, 42])
}

fn etiket_normal(e: &str) -> String {
    match e.trim().to_uppercase().as_str() {
        "S" | "Ş" => "Ş".into(),
        x => x.to_string(),
    }
}

pub fn hata_ekle(db: &Db, v: &Value) -> Result<Value> {
    let mut g = v.clone();
    let tarih_s = s(v, "tarih").unwrap_or_else(|| bugun_str(db));
    let etiket = s(v, "etiket").map(|e| etiket_normal(&e));
    let ilk = araliklar(db, etiket.as_deref())[0];
    g["tarih"] = json!(tarih_s);
    g["etiket"] = json!(etiket);
    g["seviye"] = json!(0);
    g["durum"] = json!("aktif");
    g["sonraki_tekrar"] = json!(gun_ekle(&tarih_s, ilk)?);
    g["olusturma"] = json!(simdi());
    if g.get("kaliplar").map(|k| !k.is_array()).unwrap_or(true) {
        g["kaliplar"] = json!([]);
    }
    if let Some(o) = g.as_object_mut() {
        o.remove("id");
    }
    let id = db.kaydet("hata", &g)?;
    Ok(json!({"id": id, "sonraki_tekrar": g["sonraki_tekrar"]}))
}

/// Hata guncelle. Etiket degisir ve henuz tekrar yapilmadiysa ilk tekrar tarihi yeni etikete gore yeniden hesaplanir.
pub fn hata_guncelle(db: &Db, v: &Value) -> Result<Value> {
    let id = ri(v, "id")?;
    let eski = db.getir("hata", id)?;
    let mut g = v.clone();
    if let Some(e) = s(v, "etiket") {
        let e = etiket_normal(&e);
        g["etiket"] = json!(e);
        let tekrar = db.sayi("SELECT COUNT(*) FROM hata_tekrar WHERE hata_id=?", &[n(id)])?;
        if tekrar == 0.0 && eski["seviye"].as_i64().unwrap_or(0) == 0 {
            let tarih_s = eski["tarih"].as_str().unwrap_or("").to_string();
            g["sonraki_tekrar"] = json!(gun_ekle(&tarih_s, araliklar(db, Some(&e))[0])?);
        }
    }
    db.kaydet("hata", &g)?;
    Ok(db.getir("hata", id)?)
}

pub fn tekrar_sonuc_yaz(db: &Db, hid: i64, ok: bool, secilen: Option<&str>, baglam: &str, sure: Option<i64>) -> Result<Value> {
    let h = db.getir("hata", hid)?;
    let bugun = bugun_str(db);
    db.kaydet("hata_tekrar", &json!({"hata_id": hid, "tarih": simdi(), "sonuc": ok as i64, "secilen": secilen, "baglam": baglam, "sure_sn": sure}))?;
    let ar = araliklar(db, h["etiket"].as_str());
    let (seviye, durum, sonraki) = if ok {
        let sv = h["seviye"].as_i64().unwrap_or(0) + 1;
        if sv as usize >= ar.len() {
            (sv, "kapandi", None)
        } else {
            (sv, "aktif", Some(gun_ekle(&bugun, ar[sv as usize])?))
        }
    } else {
        (0, "aktif", Some(gun_ekle(&bugun, 1)?))
    };
    db.kaydet("hata", &json!({"id": hid, "seviye": seviye, "durum": durum, "sonraki_tekrar": sonraki}))?;
    Ok(json!({"id": hid, "seviye": seviye, "durum": durum, "sonraki_tekrar": sonraki}))
}

pub fn tekrar_sonuc(db: &Db, v: &Value) -> Result<Value> {
    let id = ri(v, "id")?;
    let ok = b(v, "sonuc").ok_or_else(|| anyhow::anyhow!("eksik alan: sonuc (true/false)"))?;
    tekrar_sonuc_yaz(db, id, ok, s(v, "secilen").as_deref(), &s(v, "baglam").unwrap_or_else(|| "tekrar".into()), i(v, "sure_sn"))
}

pub fn hatalar(db: &Db, v: &Value) -> Result<Value> {
    let f = v.get("filtre").cloned().unwrap_or(v.clone());
    let mut kos = vec!["1=1".to_string()];
    let mut p: Vec<SqlValue> = vec![];
    for (alan, kol) in [("ders", "h.ders"), ("konu", "h.konu"), ("kaynak", "h.kaynak"), ("durum", "h.durum")] {
        if let Some(x) = s(&f, alan) {
            kos.push(format!("{kol}=?"));
            p.push(t(x));
        }
    }
    if let Some(e) = s(&f, "etiket") {
        if e == "yok" {
            kos.push("(h.etiket IS NULL OR h.etiket='')".into());
        } else {
            kos.push("h.etiket=?".into());
            p.push(t(etiket_normal(&e)));
        }
    }
    if let Some(x) = i(&f, "kitap_id") { kos.push("h.kitap_id=?".into()); p.push(n(x)); }
    if let Some(x) = i(&f, "deneme_id") { kos.push("h.deneme_id=?".into()); p.push(n(x)); }
    if let Some(x) = i(&f, "cozum_id") { kos.push("h.cozum_id=?".into()); p.push(n(x)); }
    if let Some(x) = s(&f, "bas") { kos.push("h.tarih>=?".into()); p.push(t(x)); }
    if let Some(x) = s(&f, "bit") { kos.push("h.tarih<=?".into()); p.push(t(x)); }
    if let Some(x) = s(&f, "kalip") { kos.push("h.kaliplar LIKE ?".into()); p.push(t(format!("%\"{x}\"%"))); }
    if b(&f, "gunu_gelen").unwrap_or(false) {
        kos.push("h.durum='aktif' AND h.sonraki_tekrar<=?".into());
        p.push(t(bugun_str(db)));
    }
    if b(&f, "yildizli").unwrap_or(false) { kos.push("h.yildiz=1".into()); }
    if let Some(m) = s(&f, "metin") {
        kos.push("(h.konu LIKE ? OR h.neden LIKE ? OR h.notlar LIKE ? OR h.kaynak LIKE ?)".into());
        for _ in 0..4 { p.push(t(format!("%{m}%"))); }
    }
    let sira = match s(&f, "sirala").as_deref() {
        Some("tekrar") => "h.sonraki_tekrar ASC, h.id",
        Some("eski") => "h.tarih ASC, h.id",
        _ => "h.tarih DESC, h.id DESC",
    };
    let limit = i(&f, "limit").unwrap_or(500);
    let sql = format!("{HATA_SELECT} WHERE {} ORDER BY {sira} LIMIT {limit}", kos.join(" AND "));
    Ok(Value::Array(db.sorgu(&sql, &p)?))
}

pub fn hata_detay(db: &Db, id: i64) -> Result<Value> {
    let mut h = db.tek(&format!("{HATA_SELECT} WHERE h.id=?"), &[n(id)])?.ok_or_else(|| anyhow::anyhow!("hata #{id} yok"))?;
    h["tekrarlar"] = Value::Array(db.sorgu("SELECT * FROM hata_tekrar WHERE hata_id=? ORDER BY id", &[n(id)])?);
    Ok(h)
}

pub fn uc_b_uyarilari(db: &Db) -> Result<Vec<Value>> {
    let esik = ayar::ayar(db, "uc_b_esigi")?.as_i64().unwrap_or(3);
    db.sorgu(
        "SELECT ders, konu, COUNT(*) AS sayi FROM hata WHERE etiket='B' AND durum='aktif' AND konu IS NOT NULL AND konu<>'' GROUP BY ders, konu HAVING COUNT(*)>=? ORDER BY sayi DESC",
        &[n(esik)],
    )
}

fn kalip_sayim(db: &Db, bas: Option<&str>) -> Result<Vec<(String, i64)>> {
    let rows = match bas {
        Some(b) => db.sorgu("SELECT kaliplar FROM hata WHERE tarih>=?", &[t(b)])?,
        None => db.sorgu("SELECT kaliplar FROM hata", &[])?,
    };
    let mut m: BTreeMap<String, i64> = BTreeMap::new();
    for r in rows {
        if let Some(a) = r["kaliplar"].as_array() {
            for k in a.iter().filter_map(|x| x.as_str()) {
                *m.entry(k.to_string()).or_default() += 1;
            }
        }
    }
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    Ok(v)
}

pub fn en_sik_kaliplar(db: &Db, bas: Option<&str>, adet: usize) -> Result<Vec<Value>> {
    Ok(kalip_sayim(db, bas)?.into_iter().take(adet).map(|(k, s)| json!({"kalip": k, "sayi": s})).collect())
}

/// Sik analizi: yanlista hangi harfe kaydigin, dogru cevabi hangi harfken kacirdigin, genel isaretleme dagilimi.
pub fn sik_analizi(db: &Db) -> Result<Value> {
    let mut secilen: BTreeMap<String, i64> = BTreeMap::new();
    let mut kacan: BTreeMap<String, i64> = BTreeMap::new();
    let mut ciftler: BTreeMap<String, i64> = BTreeMap::new();
    for r in db.sorgu("SELECT secilen, dogru_cevap FROM hata WHERE secilen IS NOT NULL AND secilen<>''", &[])? {
        let sc = r["secilen"].as_str().unwrap_or("").to_string();
        let dg = r["dogru_cevap"].as_str().unwrap_or("").to_string();
        *secilen.entry(sc.clone()).or_default() += 1;
        if !dg.is_empty() {
            *kacan.entry(dg.clone()).or_default() += 1;
            *ciftler.entry(format!("{dg}→{sc}")).or_default() += 1;
        }
    }
    // genel isaretleme dagilimi (optik cozumlerden)
    let mut isaret: BTreeMap<String, i64> = BTreeMap::new();
    let mut anahtar: BTreeMap<String, i64> = BTreeMap::new();
    for c in db.sorgu("SELECT c.cevaplar, c.test_id FROM cozum c", &[])? {
        if let Some(o) = c["cevaplar"].as_object() {
            for x in o.values().filter_map(|x| x.as_str()).filter(|x| !x.is_empty()) {
                *isaret.entry(x.to_uppercase()).or_default() += 1;
            }
        }
        for s in db.sorgu("SELECT cevap FROM soru WHERE test_id=? AND cevap IS NOT NULL", &[n(c["test_id"].as_i64().unwrap_or(0))])? {
            *anahtar.entry(s["cevap"].as_str().unwrap_or("").to_string()).or_default() += 1;
        }
    }
    let mut cift_v: Vec<_> = ciftler.into_iter().collect();
    cift_v.sort_by(|a, b| b.1.cmp(&a.1));
    let toplam_yanlis: i64 = secilen.values().sum();
    let mut yorum = Vec::new();
    if toplam_yanlis >= 10 {
        let ort = toplam_yanlis as f64 / secilen.len().max(1) as f64;
        for (h, s) in &secilen {
            if *s as f64 > ort * 1.6 {
                yorum.push(format!("Yanlışlarda {h} şıkkına belirgin kayış var ({s}/{toplam_yanlis})."));
            }
        }
        if let Some((c, s)) = cift_v.first() {
            if *s >= 3 {
                yorum.push(format!("En sık karışıklık {c} ({s} kez). Bu iki şık arasında kalınca protokolü uygula."));
            }
        }
    }
    Ok(json!({"secilen": secilen, "kacan_dogru": kacan, "ciftler": cift_v.into_iter().take(8).map(|(c, s)| json!({"cift": c, "sayi": s})).collect::<Vec<_>>(),
        "isaretleme": isaret, "anahtar": anahtar, "yorum": yorum}))
}

pub fn analiz(db: &Db, v: &Value) -> Result<Value> {
    let bas = s(v, "bas");
    let (kos, p): (&str, Vec<SqlValue>) = match &bas {
        Some(b) => ("WHERE tarih>=?", vec![t(b)]),
        None => ("", vec![]),
    };
    let etiket_ders = db.sorgu(&format!("SELECT COALESCE(ders,'?') AS ders, COALESCE(NULLIF(etiket,''),'?') AS etiket, COUNT(*) AS sayi FROM hata {kos} GROUP BY 1,2 ORDER BY 1"), &p)?;
    let konu = db.sorgu(&format!("SELECT COALESCE(ders,'?') AS ders, COALESCE(NULLIF(konu,''),'(konusuz)') AS konu, COUNT(*) AS sayi,
        SUM(etiket='B') AS b, SUM(etiket='D') AS d, SUM(etiket='Ş') AS s, SUM(etiket='Z') AS z, SUM(durum='kapandi') AS kapanan
        FROM hata {kos} GROUP BY 1,2 ORDER BY sayi DESC LIMIT 40"), &p)?;
    let kaynak = db.sorgu(&format!("SELECT COALESCE(kaynak,'?') AS kaynak, COUNT(*) AS sayi FROM hata {kos} GROUP BY 1 ORDER BY sayi DESC LIMIT 15"), &p)?;
    let toplam = db.sayi(&format!("SELECT COUNT(*) FROM hata {kos}"), &p)?;
    let kapanan = db.sayi(&format!("SELECT COUNT(*) FROM hata {} durum='kapandi'", if bas.is_some() { "WHERE tarih>=? AND" } else { "WHERE" }), &p)?;
    let tekrar = db.tek("SELECT COUNT(*) AS toplam, SUM(sonuc) AS basarili FROM hata_tekrar", &[])?.unwrap_or(json!({}));
    let inatci = db.sorgu(&format!("{HATA_SELECT} WHERE (SELECT COUNT(*) FROM hata_tekrar r WHERE r.hata_id=h.id AND r.sonuc=0) >= 2 ORDER BY basarisiz DESC LIMIT 10"), &[])?;
    // son 8 haftanin haftalik etiket dagilimi
    let bugun = tarih(&bugun_str(db))?;
    let hb = hafta_basi(bugun);
    let mut haftalar = Vec::new();
    for k in (0..8).rev() {
        let b0 = ts(hb - chrono::Duration::days(7 * k));
        let b1 = ts(hb - chrono::Duration::days(7 * k - 6));
        let r = db.tek("SELECT COUNT(*) AS toplam, SUM(etiket='B') AS b, SUM(etiket='D') AS d, SUM(etiket='Ş') AS s, SUM(etiket='Z') AS z FROM hata WHERE tarih>=? AND tarih<=?", &[t(&b0), t(&b1)])?;
        let mut r = r.unwrap_or(json!({}));
        r["hafta"] = json!(b0);
        haftalar.push(r);
    }
    Ok(json!({
        "toplam": toplam, "kapanan": kapanan, "tekrar": tekrar,
        "etiket_ders": etiket_ders, "konu": konu, "kaynak": kaynak,
        "kaliplar": en_sik_kaliplar(db, bas.as_deref(), 10)?, "uc_b": uc_b_uyarilari(db)?,
        "sik": sik_analizi(db)?, "haftalar": haftalar, "inatci": inatci
    }))
}

pub fn foto_kaydet(db: &Db, v: &Value) -> Result<Value> {
    use base64::Engine;
    let veri = rs(v, "base64")?;
    let ham = veri.split(',').next_back().unwrap_or("");
    let bayt = base64::engine::general_purpose::STANDARD.decode(ham)?;
    let uz = s(v, "uzanti").unwrap_or_else(|| "jpg".into()).trim_start_matches('.').to_lowercase();
    if !["jpg", "jpeg", "png", "webp"].contains(&uz.as_str()) {
        bail!("desteklenmeyen uzanti: {uz}");
    }
    let ad = format!("{}_{}.{uz}", chrono::Local::now().format("%Y%m%d_%H%M%S"), Zar::yeni().sonraki() % 100000);
    std::fs::write(db.dizin.join("fotolar").join(&ad), bayt)?;
    Ok(json!({"yol": format!("fotolar/{ad}")}))
}

// ---------------- Yanlislardan karma deneme ----------------

pub fn karma_olustur(db: &Db, v: &Value) -> Result<Value> {
    let f = v.get("filtre").cloned().unwrap_or(json!({}));
    let adet = i(v, "adet").unwrap_or(20).clamp(1, 200) as usize;
    let mut kos = vec!["1=1".to_string()];
    let mut p: Vec<SqlValue> = vec![];
    if b(&f, "sadece_aktif").unwrap_or(true) { kos.push("h.durum='aktif'".into()); }
    if b(&f, "sadece_gorselli").unwrap_or(true) { kos.push("((h.soru_id IS NOT NULL AND s.w IS NOT NULL) OR h.foto IS NOT NULL)".into()); }
    if b(&f, "sadece_cevapli").unwrap_or(false) { kos.push("h.dogru_cevap IS NOT NULL AND h.dogru_cevap<>''".into()); }
    for (alan, kol) in [("ders", "h.ders"), ("konu", "h.konu"), ("kaynak", "h.kaynak")] {
        if let Some(x) = s(&f, alan) { kos.push(format!("{kol}=?")); p.push(t(x)); }
    }
    if let Some(e) = s(&f, "etiket") { kos.push("h.etiket=?".into()); p.push(t(etiket_normal(&e))); }
    if let Some(x) = s(&f, "kalip") { kos.push("h.kaliplar LIKE ?".into()); p.push(t(format!("%\"{x}\"%"))); }
    let mut aday = db.sorgu(&format!("{HATA_SELECT} WHERE {}", kos.join(" AND ")), &p)?;
    if aday.is_empty() {
        bail!("Bu filtreye uyan hata yok. Filtreyi gevşet ya da önce hata kaydet.");
    }
    let mut zar = Zar::yeni();
    zar.karistir(&mut aday);
    match s(v, "oncelik").as_deref().unwrap_or("zayif") {
        "rastgele" => {}
        "gunu_gelen" => {
            let b0 = bugun_str(db);
            aday.sort_by_key(|h| if h["sonraki_tekrar"].as_str().map(|x| x <= b0.as_str()).unwrap_or(false) { 0 } else { 1 });
        }
        _ => aday.sort_by_key(|h| -(h["basarisiz"].as_i64().unwrap_or(0) * 3 + (4 - h["seviye"].as_i64().unwrap_or(0)).max(0))),
    }
    aday.truncate(adet);
    // derslere gore grupla (deneme hissi icin)
    aday.sort_by(|a, b| a["ders"].as_str().unwrap_or("").cmp(b["ders"].as_str().unwrap_or("")));
    let ids: Vec<i64> = aday.iter().filter_map(|h| h["id"].as_i64()).collect();
    let sure = i(v, "sure_dk").unwrap_or(((ids.len() as f64) * 1.5).ceil() as i64);
    let ad = s(v, "ad").unwrap_or_else(|| format!("Karma deneme {}", guzel_tarih(&bugun_str(db))));
    let id = db.kaydet("karma", &json!({"ad": ad, "tarih": simdi(), "filtre": f, "hata_ids": ids, "sure_dk": sure}))?;
    Ok(json!({"id": id, "adet": ids.len(), "sure_dk": sure}))
}

pub fn karma_detay(db: &Db, id: i64) -> Result<Value> {
    let mut k = db.getir("karma", id)?;
    let ids: Vec<i64> = k["hata_ids"].as_array().map(|a| a.iter().filter_map(|x| x.as_i64()).collect()).unwrap_or_default();
    let mut hs = Vec::new();
    for hid in ids {
        if let Some(h) = db.tek(&format!("{HATA_SELECT} WHERE h.id=?"), &[n(hid)])? {
            hs.push(h);
        }
    }
    k["hatalar"] = Value::Array(hs);
    Ok(k)
}

/// cevaplar: {hata_id: "A"}; cevapsiz hatalar icin kendi: {hata_id: true/false}
pub fn karma_bitir(db: &Db, v: &Value) -> Result<Value> {
    let id = ri(v, "id")?;
    let k = karma_detay(db, id)?;
    if k["bitti"].as_i64() == Some(1) {
        bail!("Bu karma deneme zaten bitirilmiş.");
    }
    let cevaplar = v.get("cevaplar").cloned().unwrap_or(json!({}));
    let kendi = v.get("kendi").cloned().unwrap_or(json!({}));
    let sureler = v.get("sureler").cloned().unwrap_or(json!({}));
    let ceza = ayar::ceza(db);
    let (mut d, mut y, mut bs) = (0, 0, 0);
    let mut ders_ozet: BTreeMap<String, (i64, i64, i64)> = BTreeMap::new();
    let mut liste = Vec::new();
    for h in k["hatalar"].as_array().cloned().unwrap_or_default() {
        let hid = h["id"].as_i64().unwrap_or(0);
        let key = hid.to_string();
        let sc = cevaplar.get(&key).and_then(|x| x.as_str()).map(|x| x.to_uppercase()).filter(|x| !x.is_empty());
        let dogru = h["dogru_cevap"].as_str().filter(|x| !x.is_empty()).map(String::from);
        let sonuc: Option<bool> = match (&sc, &dogru) {
            (Some(a), Some(b)) => Some(a == b),
            (None, Some(_)) => None,
            (_, None) => kendi.get(&key).and_then(|x| x.as_bool()),
        };
        let e = ders_ozet.entry(h["ders"].as_str().unwrap_or("?").to_string()).or_default();
        match sonuc {
            Some(true) => { d += 1; e.0 += 1; }
            Some(false) => { y += 1; e.1 += 1; }
            None => { bs += 1; e.2 += 1; }
        }
        // bos birakilan da tekrar acisindan basarisiz sayilir
        let ok = sonuc == Some(true);
        tekrar_sonuc_yaz(db, hid, ok, sc.as_deref(), "karma", sureler.get(&key).and_then(|x| x.as_i64()))?;
        liste.push(json!({"hata_id": hid, "secilen": sc, "dogru": dogru, "sonuc": sonuc}));
    }
    let net = d as f64 - y as f64 / ceza;
    let sonuc = json!({"dogru": d, "yanlis": y, "bos": bs, "net": yuvarla(net, 2), "sure_sn": v.get("sure_sn"),
        "dersler": ders_ozet.into_iter().map(|(k, (a, b, c))| json!({"ders": k, "dogru": a, "yanlis": b, "bos": c})).collect::<Vec<_>>(),
        "liste": liste});
    db.kaydet("karma", &json!({"id": id, "cevaplar": cevaplar, "sonuc": sonuc, "bitti": 1}))?;
    Ok(sonuc)
}
