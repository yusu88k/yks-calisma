//! Kaynak takibi, tempo hesabi, konu listesi, rota (yol haritasi).
use crate::ayar::bugun_str;
use crate::db::{n, t, Db};
use crate::util::*;
use anyhow::Result;
use chrono::Duration;
use serde_json::{json, Value};

/// Son 7 (yoksa 14) gunun ortalamasiyla tempo, tahmini bitis, hedefe gereken gunluk miktar.
pub fn tempo(db: &Db, k: &Value) -> Result<Value> {
    let id = k["id"].as_i64().unwrap_or(0);
    let toplam = k["toplam"].as_i64().unwrap_or(0);
    let konum = k["konum"].as_i64().unwrap_or(0);
    let bugun = bugun_str(db);
    let g7 = gun_ekle(&bugun, -6)?;
    let g14 = gun_ekle(&bugun, -13)?;
    let son7 = db.sayi("SELECT SUM(miktar) FROM ilerleme WHERE kaynak_id=? AND tarih>=? AND tarih<=?", &[n(id), t(&g7), t(&bugun)])?;
    let son14 = db.sayi("SELECT SUM(miktar) FROM ilerleme WHERE kaynak_id=? AND tarih>=? AND tarih<=?", &[n(id), t(&g14), t(&bugun)])?;
    let hiz = if son7 > 0.0 { son7 / 7.0 } else { son14 / 14.0 };
    let kalan = (toplam - konum).max(0);
    let yuzde = if toplam > 0 { (konum as f64 / toplam as f64 * 100.0).min(100.0) } else { 0.0 };
    let tahmini = if kalan == 0 && toplam > 0 {
        Some(bugun.clone())
    } else if hiz > 0.0 && toplam > 0 {
        Some(gun_ekle(&bugun, (kalan as f64 / hiz).ceil() as i64)?)
    } else {
        None
    };
    // bir hafta onceki tahmin (haftalik rapordaki "tahmini bitis degisimi" icin)
    let onceki_hiz = db.sayi("SELECT SUM(miktar) FROM ilerleme WHERE kaynak_id=? AND tarih>=? AND tarih<?", &[n(id), t(&g14), t(&g7)])? / 7.0;
    let gecen_hafta_eklenen = son7 as i64;
    let onceki_kalan = kalan + gecen_hafta_eklenen;
    let gecen_hafta_basi = gun_ekle(&bugun, -7)?;
    let onceki_tahmin = if onceki_hiz > 0.0 && toplam > 0 {
        Some(gun_ekle(&gecen_hafta_basi, (onceki_kalan as f64 / onceki_hiz).ceil() as i64)?)
    } else {
        None
    };
    let mut gerekli = Value::Null;
    let mut durum = "belirsiz";
    if let Some(h) = k["hedef_tarih"].as_str() {
        let gun_kalan = gun_farki(&bugun, h).unwrap_or(0).max(1);
        if toplam > 0 {
            let g = kalan as f64 / gun_kalan as f64;
            gerekli = json!(yuvarla(g, 2));
            durum = if kalan == 0 { "bitti" } else if hiz >= g { "yetisir" } else { "geride" };
        }
    } else if kalan == 0 && toplam > 0 {
        durum = "bitti";
    }
    Ok(json!({
        "hiz": yuvarla(hiz, 2), "son7": son7, "kalan": kalan, "yuzde": yuvarla(yuzde, 1),
        "tahmini_bitis": tahmini, "onceki_tahmin": onceki_tahmin, "gerekli_gunluk": gerekli, "durum": durum
    }))
}

pub fn kaynaklar_tempolu(db: &Db, sadece_aktif: bool) -> Result<Vec<Value>> {
    let sql = if sadece_aktif {
        "SELECT * FROM kaynak WHERE aktif=1 ORDER BY sira, id"
    } else {
        "SELECT * FROM kaynak ORDER BY aktif DESC, sira, id"
    };
    let mut out = Vec::new();
    for mut k in db.sorgu(sql, &[])? {
        k["tempo"] = tempo(db, &k)?;
        out.push(k);
    }
    Ok(out)
}

pub fn kaynak_detay(db: &Db, id: i64) -> Result<Value> {
    let mut k = db.getir("kaynak", id)?;
    k["tempo"] = tempo(db, &k)?;
    k["konular"] = Value::Array(db.sorgu("SELECT * FROM konu WHERE kaynak_id=? ORDER BY sira, id", &[n(id)])?);
    k["ilerlemeler"] = Value::Array(db.sorgu("SELECT * FROM ilerleme WHERE kaynak_id=? ORDER BY tarih DESC, id DESC LIMIT 60", &[n(id)])?);
    // son 30 gunun gunluk toplamlari (grafik icin)
    let bugun = tarih(&bugun_str(db))?;
    let mut seri = Vec::new();
    for g in (0..30).rev() {
        let d = ts(bugun - Duration::days(g));
        let m = db.sayi("SELECT SUM(miktar) FROM ilerleme WHERE kaynak_id=? AND tarih=?", &[n(id), t(&d)])?;
        seri.push(json!({"tarih": d, "miktar": m}));
    }
    k["seri"] = Value::Array(seri);
    k["hatalar"] = json!(db.sayi("SELECT COUNT(*) FROM hata WHERE kaynak=?", &[t(k["ad"].as_str().unwrap_or(""))])?);
    Ok(k)
}

/// miktar (eklenen birim) ya da konum (yeni mutlak konum) ile ilerleme kaydi.
pub fn ilerleme_ekle(db: &Db, v: &Value) -> Result<Value> {
    let kid = ri(v, "kaynak_id")?;
    let k = db.getir("kaynak", kid)?;
    let eski = k["konum"].as_i64().unwrap_or(0);
    let miktar = match (i(v, "miktar"), i(v, "konum")) {
        (Some(m), _) => m,
        (None, Some(kn)) => kn - eski,
        _ => anyhow::bail!("miktar ya da konum gerekli"),
    };
    let toplam = k["toplam"].as_i64().unwrap_or(0);
    let mut yeni = (eski + miktar).max(0);
    if toplam > 0 {
        yeni = yeni.min(toplam);
    }
    let tarih_s = s(v, "tarih").unwrap_or_else(|| bugun_str(db));
    db.calis("UPDATE kaynak SET konum=? WHERE id=?", &[n(yeni), n(kid)])?;
    if k["baslangic"].is_null() {
        db.calis("UPDATE kaynak SET baslangic=? WHERE id=?", &[t(&tarih_s), n(kid)])?;
    }
    let id = db.kaydet("ilerleme", &json!({"kaynak_id": kid, "tarih": tarih_s, "miktar": yeni - eski, "konum_sonra": yeni, "notlar": v.get("notlar")}))?;
    // Bugun listesinde bu kaynagin maddesi varsa otomatik tikle; ilerleme o maddeye baglanir (tik kaldirilinca geri alinir)
    let mut otomatik_tik = Value::Null;
    if yeni - eski > 0 {
        if let Some(g) = db.tek("SELECT id, tamam, miktar FROM gorev WHERE tarih=? AND kaynak_id=? ORDER BY tamam, sira, id LIMIT 1", &[t(&tarih_s), n(kid)])? {
            let gid = g["id"].as_i64().unwrap_or(0);
            let onceki = if g["tamam"].as_i64() == Some(1) { g["miktar"].as_i64().unwrap_or(0) } else { 0 };
            db.calis("UPDATE gorev SET tamam=1, miktar=? WHERE id=?", &[n(onceki + yeni - eski), n(gid)])?;
            db.calis("UPDATE ilerleme SET gorev_id=? WHERE id=?", &[n(gid), n(id)])?;
            otomatik_tik = json!(gid);
        }
    }
    let k2 = db.getir("kaynak", kid)?;
    Ok(json!({"id": id, "konum": yeni, "tempo": tempo(db, &k2)?, "otomatik_tik": otomatik_tik}))
}

pub fn konu_toplu_ekle(db: &Db, v: &Value) -> Result<Value> {
    let kid = ri(v, "kaynak_id")?;
    let k = db.getir("kaynak", kid)?;
    let metin = rs(v, "satirlar")?;
    let mut sira = db.sayi("SELECT MAX(sira) FROM konu WHERE kaynak_id=?", &[n(kid)])? as i64;
    let mut eklenen = 0;
    let mut tema = s(v, "tema");
    for satir in metin.lines() {
        let satir = satir.trim();
        if satir.is_empty() {
            continue;
        }
        // "# Tema 2" satiri temayi degistirir
        if let Some(t2) = satir.strip_prefix('#') {
            tema = Some(t2.trim().to_string());
            continue;
        }
        sira += 1;
        db.kaydet("konu", &json!({"kaynak_id": kid, "ders": k["ders"], "tema": tema, "ad": satir, "sira": sira}))?;
        eklenen += 1;
    }
    Ok(json!({"eklenen": eklenen}))
}

/// Konu kutusu: vdk / soru / tekrar
pub fn konu_durum(db: &Db, v: &Value) -> Result<Value> {
    let id = ri(v, "id")?;
    let alan = rs(v, "alan")?;
    if !["vdk", "soru", "tekrar"].contains(&alan.as_str()) {
        anyhow::bail!("alan vdk, soru ya da tekrar olmali");
    }
    let k = db.getir("konu", id)?;
    let deger = b(v, "deger").unwrap_or(k[&alan].as_i64().unwrap_or(0) == 0);
    db.calis(&format!("UPDATE konu SET {alan}=?, son_tarih=? WHERE id=?"), &[n(deger as i64), t(bugun_str(db)), n(id)])?;
    Ok(json!({"id": id, alan: deger}))
}

/// Rota: asamalar + kaynak cubuklari (baslangic -> tahmini/hedef bitis) + ana takvim olaylari
pub fn rota(db: &Db) -> Result<Value> {
    let asamalar = db.sorgu("SELECT * FROM takvim WHERE tur='asama' ORDER BY bas", &[])?;
    let olaylar = db.sorgu("SELECT * FROM takvim WHERE tur IN ('sinav','deneme','sinav_haftasi','tatil') ORDER BY bas", &[])?;
    let bugun = bugun_str(db);
    let mut cubuklar = Vec::new();
    for k in kaynaklar_tempolu(db, false)? {
        let bas = k["baslangic"].as_str().map(String::from).unwrap_or_else(|| bugun.clone());
        cubuklar.push(json!({
            "id": k["id"], "ad": k["ad"], "ders": k["ders"], "renk": k["renk"], "aktif": k["aktif"],
            "bas": bas, "hedef": k["hedef_tarih"], "tahmini": k["tempo"]["tahmini_bitis"], "yuzde": k["tempo"]["yuzde"], "durum": k["tempo"]["durum"]
        }));
    }
    Ok(json!({"bugun": bugun, "asamalar": asamalar, "olaylar": olaylar, "kaynaklar": cubuklar}))
}

pub fn takvim_aralik(db: &Db, v: &Value) -> Result<Value> {
    let bas = rs(v, "bas")?;
    let bit = rs(v, "bit")?;
    let olaylar = db.sorgu("SELECT * FROM takvim WHERE bas<=? AND COALESCE(bit,bas)>=? ORDER BY bas", &[t(&bit), t(&bas)])?;
    let gunler = db.sorgu("SELECT * FROM gun WHERE tarih>=? AND tarih<=?", &[t(&bas), t(&bit)])?;
    let gorev = db.sorgu("SELECT tarih, COUNT(*) AS toplam, SUM(tamam) AS tamam FROM gorev WHERE tarih>=? AND tarih<=? GROUP BY tarih", &[t(&bas), t(&bit)])?;
    let denemeler = db.sorgu("SELECT id, ad, tarih, tur FROM deneme WHERE tarih>=? AND tarih<=?", &[t(&bas), t(&bit)])?;
    let hedefler = db.sorgu("SELECT id, ad, hedef_tarih, renk FROM kaynak WHERE hedef_tarih>=? AND hedef_tarih<=?", &[t(&bas), t(&bit)])?;
    Ok(json!({"olaylar": olaylar, "gunler": gunler, "gorevler": gorev, "denemeler": denemeler, "kaynak_hedefleri": hedefler}))
}

// ---------------- Soru takibi (paragraf vb. hizli dogru/yanlis girisi) ----------------

/// {ders, soru, dogru, yanlis, bos?, sure_dk?, konu?, kaynak_id?, tarih?, ilerleme?: true (kaynaga +1)}
pub fn soru_kaydi_ekle(db: &Db, v: &Value) -> Result<Value> {
    let ders = rs(v, "ders")?;
    let dogru = i(v, "dogru").unwrap_or(0).max(0);
    let yanlis = i(v, "yanlis").unwrap_or(0).max(0);
    let soru = i(v, "soru").unwrap_or(dogru + yanlis).max(dogru + yanlis);
    let bos = i(v, "bos").unwrap_or(soru - dogru - yanlis).max(0);
    let tarih_s = s(v, "tarih").unwrap_or_else(|| bugun_str(db));
    let kaynak_id = i(v, "kaynak_id");
    let kaynak_ad = match kaynak_id { Some(k) => db.getir("kaynak", k).ok().and_then(|x| x["ad"].as_str().map(String::from)), None => s(v, "kaynak") };
    let id = db.kaydet("soru_kaydi", &json!({"tarih": tarih_s, "ders": ders, "konu": v.get("konu"), "kaynak_id": kaynak_id, "kaynak": kaynak_ad,
        "soru": soru, "dogru": dogru, "yanlis": yanlis, "bos": bos, "sure_dk": f(v, "sure_dk"), "notlar": v.get("notlar"), "olusturma": simdi()}))?;
    let mut ilerleme = Value::Null;
    if let (Some(k), true) = (kaynak_id, b(v, "ilerleme").unwrap_or(false)) {
        ilerleme = ilerleme_ekle(db, &json!({"kaynak_id": k, "miktar": i(v, "ilerleme_miktar").unwrap_or(1), "tarih": tarih_s, "notlar": format!("{dogru}D {yanlis}Y")}))?;
    }
    Ok(json!({"id": id, "ilerleme": ilerleme}))
}

/// Ders bazinda son kayitlar, gunluk basari yuzdesi ve net serisi, 7/30 gunluk ozet.
pub fn soru_kaydi_ozet(db: &Db, v: &Value) -> Result<Value> {
    let ceza = crate::ayar::ceza(db);
    let gun = i(v, "gun").unwrap_or(90);
    let bas = gun_ekle(&bugun_str(db), -(gun - 1))?;
    let (kos, mut p) = match s(v, "ders") { Some(d) => (" AND ders=?", vec![t(d)]), None => ("", vec![]) };
    p.insert(0, t(&bas));
    let kayitlar = db.sorgu(&format!("SELECT * FROM soru_kaydi WHERE tarih>=?{kos} ORDER BY tarih DESC, id DESC LIMIT 300"), &p)?;
    let seri = db.sorgu(&format!("SELECT ders, tarih, SUM(soru) AS soru, SUM(dogru) AS dogru, SUM(yanlis) AS yanlis, SUM(sure_dk) AS sure_dk
        FROM soru_kaydi WHERE tarih>=?{kos} GROUP BY ders, tarih ORDER BY tarih"), &p)?;
    let seri: Vec<Value> = seri.into_iter().map(|mut r| {
        let (so, d, y) = (r["soru"].as_f64().unwrap_or(0.0), r["dogru"].as_f64().unwrap_or(0.0), r["yanlis"].as_f64().unwrap_or(0.0));
        r["yuzde"] = json!(if so > 0.0 { yuvarla(d / so * 100.0, 1) } else { 0.0 });
        r["net"] = json!(yuvarla(d - y / ceza, 2));
        r
    }).collect();
    let ozet = |gunler: i64| -> Result<Vec<Value>> {
        let b0 = gun_ekle(&bugun_str(db), -(gunler - 1))?;
        Ok(db.sorgu("SELECT ders, COUNT(*) AS oturum, SUM(soru) AS soru, SUM(dogru) AS dogru, SUM(yanlis) AS yanlis, SUM(sure_dk) AS sure_dk FROM soru_kaydi WHERE tarih>=? GROUP BY ders ORDER BY soru DESC", &[t(b0)])?
            .into_iter().map(|mut r| {
                let (so, d, y) = (r["soru"].as_f64().unwrap_or(0.0), r["dogru"].as_f64().unwrap_or(0.0), r["yanlis"].as_f64().unwrap_or(0.0));
                r["yuzde"] = json!(if so > 0.0 { yuvarla(d / so * 100.0, 1) } else { 0.0 });
                r["net"] = json!(yuvarla(d - y / ceza, 2));
                let sure = r["sure_dk"].as_f64().unwrap_or(0.0);
                r["soru_basi_sn"] = if sure > 0.0 && so > 0.0 { json!(yuvarla(sure * 60.0 / so, 0)) } else { Value::Null };
                r
            }).collect())
    };
    Ok(json!({"kayitlar": kayitlar, "seri": seri, "hafta": ozet(7)?, "ay": ozet(30)?, "ceza": ceza}))
}
