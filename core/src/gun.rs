//! Bugun ekrani: gorevler, gun modu, zincir, gunluk oneriler.
use crate::ayar::{self, bugun_str};
use crate::db::{n, t, Db};
use crate::util::*;
use crate::{hata, kaynak};
use anyhow::{bail, Result};
use chrono::{Duration, Local, Timelike};
use serde_json::{json, Value};
use std::collections::HashSet;

pub const MODLAR: &[(&str, &str)] = &[
    ("normal", "Normal"),
    ("sinav", "Sınav haftası"),
    ("hasta", "Hasta"),
    ("tatil", "Tatil"),
];

/// Gunun modu: elle secildiyse o, yoksa takvimdeki modlu etkinlik, yoksa normal.
pub fn gun_modu(db: &Db, tarih: &str) -> Result<(String, bool)> {
    if let Some(g) = db.tek("SELECT mod FROM gun WHERE tarih=?", &[t(tarih)])? {
        if let Some(m) = g["mod"].as_str() {
            return Ok((m.to_string(), true));
        }
    }
    if let Some(e) = db.tek(
        "SELECT mod FROM takvim WHERE mod IS NOT NULL AND mod<>'' AND bas<=? AND COALESCE(bit,bas)>=? ORDER BY id DESC LIMIT 1",
        &[t(tarih), t(tarih)],
    )? {
        if let Some(m) = e["mod"].as_str() {
            return Ok((m.to_string(), false));
        }
    }
    Ok(("normal".into(), false))
}

/// Sablonlardan gunun gorevlerini (bir kez) uretir. Sadece bugun ve gelecek icin.
pub fn gorevleri_uret(db: &Db, tarih: &str) -> Result<()> {
    if tarih < bugun_str(db).as_str() {
        return Ok(());
    }
    let uretildi = db.tek("SELECT uretildi FROM gun WHERE tarih=?", &[t(tarih)])?
        .and_then(|g| g["uretildi"].as_i64())
        .unwrap_or(0);
    if uretildi == 1 {
        return Ok(());
    }
    let (mod_, _) = gun_modu(db, tarih)?;
    let gun_no = haftanin_gunu(crate::util::tarih(tarih)?).to_string();
    for s in db.sorgu("SELECT * FROM sablon WHERE aktif=1 ORDER BY sira, id", &[])? {
        let gunler = s["gunler"].as_str().unwrap_or("1234567");
        let modlar = s["modlar"].as_str().unwrap_or("normal");
        if !gunler.contains(&gun_no) || !modlar.split(',').any(|m| m.trim() == mod_) {
            continue;
        }
        // pasif kaynaga bagli sablonu atla
        if let Some(kid) = s["kaynak_id"].as_i64() {
            let aktif = db.sayi("SELECT aktif FROM kaynak WHERE id=?", &[n(kid)]).unwrap_or(1.0);
            if aktif < 1.0 {
                continue;
            }
        }
        db.kaydet("gorev", &json!({"tarih": tarih, "kaynak_id": s["kaynak_id"], "sablon_id": s["id"], "baslik": s["baslik"],
            "hedef_miktar": s["hedef_miktar"], "sira": s["sira"], "koken": "sablon"}))?;
    }
    db.tarihli_kaydet("gun", tarih, &json!({"uretildi": 1}))?;
    Ok(())
}

/// O gun "acik" mi? (zincir icin) Tik, minimum gun, odak oturumu, test cozumu, hata kaydi/tekrari, ilerleme.
pub fn dolu_gunler(db: &Db) -> Result<HashSet<String>> {
    let sql = "
      SELECT tarih AS d FROM gorev WHERE tamam=1
      UNION SELECT tarih FROM gun WHERE minimum=1
      UNION SELECT tarih FROM oturum WHERE sure_dk >= 5
      UNION SELECT substr(tarih,1,10) FROM cozum
      UNION SELECT substr(tarih,1,10) FROM hata_tekrar
      UNION SELECT substr(tarih,1,10) FROM hata
      UNION SELECT tarih FROM ilerleme
      UNION SELECT substr(tarih,1,10) FROM kart_tekrar
      UNION SELECT tarih FROM soru_kaydi";
    Ok(db.sorgu(sql, &[])?.into_iter().filter_map(|r| r["d"].as_str().map(String::from)).collect())
}

pub fn zincir(db: &Db) -> Result<Value> {
    let dolu = dolu_gunler(db)?;
    let hasta: HashSet<String> = db
        .sorgu("SELECT tarih FROM gun WHERE mod='hasta'", &[])?
        .into_iter()
        .filter_map(|r| r["tarih"].as_str().map(String::from))
        .collect();
    let ilk = dolu.iter().min().cloned();
    let bugun = bugun_str(db);
    let bugun_dolu = dolu.contains(&bugun);
    let mut sayac = 0;
    let mut bos_ard = 0;
    let mut en_uzun = 0;
    let mut d = tarih(&bugun)?;
    let bitis = ilk.as_deref().map(tarih).transpose()?.unwrap_or(d);
    let mut kirildi = false;
    while d >= bitis {
        let s = ts(d);
        if dolu.contains(&s) {
            if !kirildi {
                sayac += 1;
            }
            bos_ard = 0;
        } else if hasta.contains(&s) || s == bugun {
            // notr gun
        } else {
            bos_ard += 1;
            if bos_ard >= 2 {
                kirildi = true;
            }
        }
        d -= Duration::days(1);
    }
    // en uzun zincir: tum gecmisi ileri dogru tara
    if let Some(ilk) = ilk {
        let mut d = tarih(&ilk)?;
        let son = tarih(&bugun)?;
        let (mut cur, mut bos) = (0, 0);
        while d <= son {
            let s = ts(d);
            if dolu.contains(&s) {
                cur += 1;
                bos = 0;
            } else if !hasta.contains(&s) && s != bugun {
                bos += 1;
                if bos >= 2 {
                    cur = 0;
                }
            }
            en_uzun = en_uzun.max(cur);
            d += Duration::days(1);
        }
    }
    let dun = ts(tarih(&bugun)? - Duration::days(1));
    let dun_bos = !dolu.contains(&dun) && !hasta.contains(&dun);
    let hic_veri_yok = dolu.is_empty();
    let uyari = if hic_veri_yok {
        None
    } else if !bugun_dolu && dun_bos && sayac > 0 {
        Some("Dün boştu. Bugün de boş geçerse zincir kopar. En azından minimum gün yap (1 ders ya da 10 soru).")
    } else if !bugun_dolu && dun_bos && sayac == 0 {
        Some("Zincir kopuk. Bugün minimum gün bile olsa yeniden başlat.")
    } else {
        None
    };
    Ok(json!({"zincir": sayac, "en_uzun": en_uzun, "bugun_dolu": bugun_dolu, "dun_bos": dun_bos, "uyari": uyari}))
}

/// Son N gunun isi haritasi (her gun: dolu mu, mod, tamamlanan gorev, odak dk)
pub fn gun_gecmisi(db: &Db, gun: i64) -> Result<Value> {
    let dolu = dolu_gunler(db)?;
    let bugun = tarih(&bugun_str(db))?;
    let mut out = Vec::new();
    for k in (0..gun).rev() {
        let d = ts(bugun - Duration::days(k));
        let g = db.tek("SELECT mod, minimum FROM gun WHERE tarih=?", &[t(&d)])?;
        let tamam = db.sayi("SELECT COUNT(*) FROM gorev WHERE tarih=? AND tamam=1", &[t(&d)])?;
        let toplam = db.sayi("SELECT COUNT(*) FROM gorev WHERE tarih=?", &[t(&d)])?;
        let odak = db.sayi("SELECT SUM(sure_dk) FROM oturum WHERE tarih=?", &[t(&d)])?;
        out.push(json!({"tarih": d, "dolu": dolu.contains(&d), "mod": g.as_ref().and_then(|g| g["mod"].as_str().map(String::from)),
            "minimum": g.as_ref().and_then(|g| g["minimum"].as_i64()).unwrap_or(0), "tamam": tamam, "gorev": toplam, "odak_dk": yuvarla(odak, 0)}));
    }
    Ok(Value::Array(out))
}

pub fn bugun_ekrani(db: &Db, v: &Value) -> Result<Value> {
    let tarih_s = s(v, "tarih").unwrap_or_else(|| bugun_str(db));
    gorevleri_uret(db, &tarih_s)?;
    let (mod_, elle) = gun_modu(db, &tarih_s)?;
    let gun = db.tek("SELECT * FROM gun WHERE tarih=?", &[t(&tarih_s)])?.unwrap_or(json!({}));
    let gorevler = db.sorgu(
        "SELECT g.*, k.ad AS kaynak_ad, k.birim_turu, k.renk, k.konum, k.toplam, k.rol AS kaynak_rol, k.ders AS kaynak_ders FROM gorev g LEFT JOIN kaynak k ON k.id=g.kaynak_id WHERE g.tarih=? ORDER BY g.sira, g.id",
        &[t(&tarih_s)],
    )?;
    let hata_bugun = db.sayi("SELECT COUNT(*) FROM hata WHERE durum='aktif' AND sonraki_tekrar<=?", &[t(&tarih_s)])?;
    let etiketsiz = db.sayi("SELECT COUNT(*) FROM hata WHERE (etiket IS NULL OR etiket='') AND durum='aktif'", &[])?;
    let kart_bugun = db.sayi("SELECT COUNT(*) FROM kart WHERE sonraki IS NULL OR sonraki<=?", &[t(&tarih_s)])?;
    let odak_dk = db.sayi("SELECT SUM(sure_dk) FROM oturum WHERE tarih=?", &[t(&tarih_s)])?;
    let aktif_oturum = db.tek("SELECT o.*, k.ad AS kaynak_ad FROM oturum o LEFT JOIN kaynak k ON k.id=o.kaynak_id WHERE o.bit IS NULL ORDER BY o.id DESC LIMIT 1", &[])?;
    let yedi = gun_ekle(&tarih_s, 7)?;
    let yaklasan = db.sorgu(
        "SELECT * FROM takvim WHERE tur<>'asama' AND COALESCE(bit,bas)>=? AND bas<=? ORDER BY bas",
        &[t(&tarih_s), t(&yedi)],
    )?;
    let asama = db.tek("SELECT * FROM takvim WHERE tur='asama' AND bas<=? AND COALESCE(bit,bas)>=? ORDER BY bas LIMIT 1", &[t(&tarih_s), t(&tarih_s)])?;
    Ok(json!({
        "tarih": tarih_s, "tarih_yazi": guzel_tarih(&tarih_s), "mod": mod_, "mod_elle": elle,
        "modlar": MODLAR.iter().map(|(k, a)| json!({"kod": k, "ad": a})).collect::<Vec<_>>(),
        "minimum": gun["minimum"].as_i64().unwrap_or(0), "ozet": gun["ozet"],
        "gorevler": gorevler, "zincir": zincir(db)?,
        "hata_tekrar": hata_bugun, "etiketsiz_hata": etiketsiz, "kart_tekrar": kart_bugun,
        "odak_dk": yuvarla(odak_dk, 0), "aktif_oturum": aktif_oturum,
        "yaklasan": yaklasan, "asama": asama,
        "oneriler": oneriler(db, &tarih_s)?, "gece_uyarisi": gece_uyarisi(db),
    }))
}

pub fn gece_uyarisi(db: &Db) -> Option<String> {
    let saat = Local::now().hour();
    if saat < ayar::gun_bas(db) {
        Some("Saat 00:00'ı geçti. Yeni iş açma, yarın yap. Uyku da sistemin parçası.".into())
    } else {
        None
    }
}

/// Kurala dayali gunluk oneriler.
pub fn oneriler(db: &Db, tarih_s: &str) -> Result<Vec<Value>> {
    let mut out = Vec::new();
    for k in kaynak::kaynaklar_tempolu(db, true)? {
        if let (Some(gerekli), Some(hedef)) = (k["tempo"]["gerekli_gunluk"].as_f64(), k["hedef_tarih"].as_str()) {
            let birim = k["birim_turu"].as_str().unwrap_or("birim");
            let ad = k["ad"].as_str().unwrap_or("");
            if k["tempo"]["durum"] == "geride" {
                out.push(json!({"tur": "uyari", "metin": format!("{ad}: {} hedefine yetişmek için günde {:.1} {birim} gerekiyor, şu anki tempo {:.1}.", guzel_tarih(hedef), gerekli, k["tempo"]["hiz"].as_f64().unwrap_or(0.0))}));
            } else if gerekli > 0.0 {
                out.push(json!({"tur": "bilgi", "metin": format!("{ad}: hedef için günde {:.1} {birim} yeterli.", gerekli)}));
            }
        }
    }
    for u in hata::uc_b_uyarilari(db)? {
        out.push(json!({"tur": "uyari", "metin": format!("{} / {}: {} bilgi hatası birikti. Bu konu tekrar listesine girmeli.", u["ders"].as_str().unwrap_or("?"), u["konu"].as_str().unwrap_or("?"), u["sayi"])}));
    }
    if let Some(son) = db.tek("SELECT tarih FROM deneme ORDER BY tarih DESC LIMIT 1", &[])? {
        if let Some(st) = son["tarih"].as_str() {
            let fark = gun_farki(st, tarih_s).unwrap_or(0);
            if fark > 21 {
                out.push(json!({"tur": "bilgi", "metin": format!("Son denemenin üstünden {fark} gün geçti. Ölçüm zamanı yaklaşıyor olabilir.")}));
            }
        }
    }
    let kapanan = db.sayi("SELECT COUNT(*) FROM hata WHERE durum='kapandi'", &[])?;
    let aktif = db.sayi("SELECT COUNT(*) FROM hata WHERE durum='aktif'", &[])?;
    if aktif >= 15.0 {
        out.push(json!({"tur": "bilgi", "metin": format!("Hata defterinde {} aktif hata var ({} kapandı). Haftada bir yanlışlardan karma deneme iyi gider.", aktif, kapanan)}));
    }
    Ok(out)
}

pub fn gorev_tik(db: &Db, v: &Value) -> Result<Value> {
    let id = ri(v, "id")?;
    let g = db.getir("gorev", id)?;
    let simdiki = g["tamam"].as_i64().unwrap_or(0) == 1;
    let tamam = b(v, "tamam").unwrap_or(!simdiki);
    let miktar = i(v, "miktar").or_else(|| g["miktar"].as_i64()).or_else(|| if tamam { g["hedef_miktar"].as_i64() } else { None });
    // once eski ilerlemeyi geri al
    if let Some(kid) = g["kaynak_id"].as_i64() {
        let eski = db.sayi("SELECT SUM(miktar) FROM ilerleme WHERE gorev_id=?", &[n(id)])? as i64;
        if eski != 0 {
            db.calis("UPDATE kaynak SET konum=MAX(0, konum-?) WHERE id=?", &[n(eski), n(kid)])?;
            db.calis("DELETE FROM ilerleme WHERE gorev_id=?", &[n(id)])?;
        }
        if tamam {
            if let Some(m) = miktar.filter(|m| *m > 0) {
                db.calis("UPDATE kaynak SET konum=MIN(CASE WHEN toplam>0 THEN toplam ELSE konum+? END, konum+?) WHERE id=?", &[n(m), n(m), n(kid)])?;
                let konum = db.sayi("SELECT konum FROM kaynak WHERE id=?", &[n(kid)])? as i64;
                db.kaydet("ilerleme", &json!({"kaynak_id": kid, "tarih": g["tarih"], "miktar": m, "konum_sonra": konum, "gorev_id": id}))?;
            }
        }
    }
    db.kaydet("gorev", &json!({"id": id, "tamam": tamam as i64, "miktar": if tamam { miktar.map(Value::from).unwrap_or(Value::Null) } else { Value::Null }}))?;
    Ok(json!({"id": id, "tamam": tamam, "zincir": zincir(db)?}))
}

pub fn gorev_ekle(db: &Db, v: &Value) -> Result<Value> {
    let baslik = rs(v, "baslik")?;
    let tarih_s = s(v, "tarih").unwrap_or_else(|| bugun_str(db));
    let sira = db.sayi("SELECT MAX(sira) FROM gorev WHERE tarih=?", &[t(&tarih_s)])? as i64 + 1;
    let id = db.kaydet("gorev", &json!({"tarih": tarih_s, "baslik": baslik, "kaynak_id": v.get("kaynak_id"), "hedef_miktar": v.get("hedef_miktar"),
        "sira": sira, "koken": s(v, "koken").unwrap_or_else(|| "elle".into())}))?;
    Ok(json!({"id": id}))
}

pub fn gun_mod(db: &Db, v: &Value) -> Result<Value> {
    let tarih_s = s(v, "tarih").unwrap_or_else(|| bugun_str(db));
    let m = s(v, "mod");
    if let Some(m) = &m {
        if !MODLAR.iter().any(|(k, _)| k == m) {
            bail!("gecersiz mod: {m}");
        }
    }
    db.tarihli_kaydet("gun", &tarih_s, &json!({"mod": m}))?;
    Ok(json!({"tarih": tarih_s, "mod": gun_modu(db, &tarih_s)?.0}))
}

pub fn minimum_gun(db: &Db, v: &Value) -> Result<Value> {
    let tarih_s = s(v, "tarih").unwrap_or_else(|| bugun_str(db));
    let simdi = db.tek("SELECT minimum FROM gun WHERE tarih=?", &[t(&tarih_s)])?.and_then(|g| g["minimum"].as_i64()).unwrap_or(0);
    let yeni = b(v, "deger").unwrap_or(simdi == 0);
    db.tarihli_kaydet("gun", &tarih_s, &json!({"minimum": yeni as i64}))?;
    Ok(json!({"minimum": yeni, "zincir": zincir(db)?}))
}

pub fn gun_ozet(db: &Db, v: &Value) -> Result<Value> {
    let tarih_s = s(v, "tarih").unwrap_or_else(|| bugun_str(db));
    db.tarihli_kaydet("gun", &tarih_s, &json!({"ozet": v.get("ozet").cloned().unwrap_or(Value::Null)}))?;
    Ok(json!({"ok": true}))
}
