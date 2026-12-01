//! Markdown raporlar (kopyala, Claude'a yapistir) ve Claude'dan gelen plan JSON'unun ice alinmasi.
//! API anahtari gerekmez: kopyala-yapistir koprusu.
use crate::ayar::{self, bugun_str};
use crate::db::{n, t, Db};
use crate::util::*;
use crate::{deneme, diger, gun, hata, kaynak};
use anyhow::{anyhow, Result};
use serde_json::{json, Value};
use std::fmt::Write;

fn ust(db: &Db) -> String {
    ayar::ayar(db, "rapor_ust_metin").ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default()
}

fn x(v: &Value) -> String {
    match v {
        Value::Null => "-".into(),
        Value::String(s) if s.is_empty() => "-".into(),
        Value::String(s) => s.replace('|', "/").replace('\n', " "),
        Value::Number(n) => {
            let f = n.as_f64().unwrap_or(0.0);
            if f.fract() == 0.0 { format!("{}", f as i64) } else { format!("{:.2}", f) }
        }
        o => o.to_string(),
    }
}

pub fn plan_sema() -> &'static str {
    r#"Cevabının sonuna, uygulamaya içe aktarabileceğim TEK bir JSON bloğu koy (```json ... ```). Sadece gerekli alanları doldur, gerisini sil:
```json
{
  "yks_plan": 1,
  "notlar": [{"baslik": "Kısa başlık", "metin": "Analizin özeti, 2-5 cümle"}],
  "gorevler": [{"tarih": "YYYY-AA-GG", "baslik": "Yapılacak iş", "kaynak": "kaynak adı (opsiyonel)", "hedef_miktar": 3}],
  "takvim": [{"baslik": "...", "tur": "deneme|sinav_haftasi|tatil|etkinlik|asama", "bas": "YYYY-AA-GG", "bit": "YYYY-AA-GG", "mod": "sinav|hasta|tatil (opsiyonel)"}],
  "kartlar": [{"ders": "...", "konu": "...", "on_yuz": "soru ya da kural adı", "arka": "kural", "neden": "neden böyle", "sik_hata": "sık hata"}],
  "hata_guncelle": [{"id": 12, "etiket": "B|D|Ş|Z", "kaliplar": ["kalıp adı"], "neden": "tek cümle"}],
  "benzer_sorular": [{"hata_id": 12, "soru": "aynı kalıp, farklı sayılar", "cevap": "C", "cozum": "adım adım"}],
  "kaynak_hedefleri": [{"kaynak": "kaynak adı", "hedef_tarih": "YYYY-AA-GG"}]
}
```"#
}

pub fn rapor_haftalik(db: &Db, v: &Value) -> Result<Value> {
    let bugun = tarih(&bugun_str(db))?;
    let bas_d = match s(v, "bas") { Some(b) => tarih(&b)?, None => bugun - chrono::Duration::days(6) };
    let bas = ts(bas_d);
    let bit = ts(bas_d + chrono::Duration::days(6));
    let mut m = String::new();
    writeln!(m, "# Haftalık rapor: {} - {}\n", guzel_tarih(&bas), guzel_tarih(&bit))?;
    let u = ust(db);
    if !u.is_empty() { writeln!(m, "> {u}\n")?; }

    let z = gun::zincir(db)?;
    let gecmis = gun::gun_gecmisi(db, 7)?;
    let dolu = gecmis.as_array().map(|a| a.iter().filter(|g| g["dolu"] == true).count()).unwrap_or(0);
    writeln!(m, "## Zincir\n- Zincir: **{} gün** (en uzun {})\n- Bu hafta açık gün: {}/7", z["zincir"], z["en_uzun"], dolu)?;
    for g in gecmis.as_array().cloned().unwrap_or_default() {
        let md = g["mod"].as_str().unwrap_or("normal");
        writeln!(m, "  - {}: {}{}{}", guzel_tarih(g["tarih"].as_str().unwrap_or("")), if g["dolu"] == true { "✓" } else { "boş" },
            if md != "normal" { format!(" ({md})") } else { String::new() },
            if g["minimum"].as_i64() == Some(1) { " [minimum gün]" } else { "" })?;
    }

    let odak = db.sayi("SELECT SUM(sure_dk) FROM oturum WHERE tarih>=? AND tarih<=?", &[t(&bas), t(&bit)])?;
    let tamam = db.sayi("SELECT COUNT(*) FROM gorev WHERE tarih>=? AND tarih<=? AND tamam=1", &[t(&bas), t(&bit)])?;
    let toplam = db.sayi("SELECT COUNT(*) FROM gorev WHERE tarih>=? AND tarih<=?", &[t(&bas), t(&bit)])?;
    writeln!(m, "\n## Çalışma\n- Odak süresi (oturumlarda): **{:.1} saat**\n- Görev: {}/{} tamamlandı", odak / 60.0, tamam, toplam)?;
    for r in db.sorgu("SELECT COALESCE(o.ders,k.ders,'?') AS ders, ROUND(SUM(o.sure_dk)) AS dk FROM oturum o LEFT JOIN kaynak k ON k.id=o.kaynak_id WHERE o.tarih>=? AND o.tarih<=? GROUP BY 1 ORDER BY dk DESC", &[t(&bas), t(&bit)])? {
        writeln!(m, "  - {}: {} dk", x(&r["ders"]), x(&r["dk"]))?;
    }

    writeln!(m, "\n## Kaynaklar (tempo, tahmini bitiş)\n| Kaynak | Bu hafta | Konum | Tempo/gün | Tahmini bitiş | Geçen hafta tahmini | Hedef | Durum |\n|---|---|---|---|---|---|---|---|")?;
    for k in kaynak::kaynaklar_tempolu(db, true)? {
        let hafta = db.sayi("SELECT SUM(miktar) FROM ilerleme WHERE kaynak_id=? AND tarih>=? AND tarih<=?", &[n(k["id"].as_i64().unwrap_or(0)), t(&bas), t(&bit)])?;
        writeln!(m, "| {} | {} {} | {}/{} | {} | {} | {} | {} | {} |", x(&k["ad"]), hafta, x(&k["birim_turu"]), x(&k["konum"]), x(&k["toplam"]),
            x(&k["tempo"]["hiz"]), x(&k["tempo"]["tahmini_bitis"]), x(&k["tempo"]["onceki_tahmin"]), x(&k["hedef_tarih"]), x(&k["tempo"]["durum"]))?;
    }

    let yeni = db.sayi("SELECT COUNT(*) FROM hata WHERE tarih>=? AND tarih<=?", &[t(&bas), t(&bit)])?;
    let tk = db.tek("SELECT COUNT(*) AS toplam, SUM(sonuc) AS basarili FROM hata_tekrar WHERE substr(tarih,1,10)>=? AND substr(tarih,1,10)<=?", &[t(&bas), t(&bit)])?.unwrap_or(json!({}));
    writeln!(m, "\n## Hata defteri\n- Yeni hata: **{}**\n- Tekrar: {} denemede {} başarılı", yeni, x(&tk["toplam"]), x(&tk["basarili"]))?;
    for r in db.sorgu("SELECT COALESCE(ders,'?') AS ders, SUM(etiket='B') AS b, SUM(etiket='D') AS d, SUM(etiket='Ş') AS s, SUM(etiket='Z') AS z, SUM(etiket IS NULL OR etiket='') AS e, COUNT(*) AS t FROM hata WHERE tarih>=? AND tarih<=? GROUP BY 1", &[t(&bas), t(&bit)])? {
        writeln!(m, "  - {}: {} hata (B {}, D {}, Ş {}, Z {}, etiketsiz {})", x(&r["ders"]), x(&r["t"]), x(&r["b"]), x(&r["d"]), x(&r["s"]), x(&r["z"]), x(&r["e"]))?;
    }
    let kal = hata::en_sik_kaliplar(db, Some(&bas), 3)?;
    if !kal.is_empty() {
        writeln!(m, "- En sık 3 kalıp: {}", kal.iter().map(|k| format!("{} ({})", x(&k["kalip"]), x(&k["sayi"]))).collect::<Vec<_>>().join(", "))?;
    }
    for u in hata::uc_b_uyarilari(db)? {
        writeln!(m, "- ⚠ {} / {}: {} bilgi hatası (tekrar listesine)", x(&u["ders"]), x(&u["konu"]), x(&u["sayi"]))?;
    }

    let sk = db.sorgu("SELECT ders, COUNT(*) AS oturum, SUM(soru) AS soru, SUM(dogru) AS dogru, SUM(yanlis) AS yanlis, SUM(sure_dk) AS sure FROM soru_kaydi WHERE tarih>=? AND tarih<=? GROUP BY ders ORDER BY soru DESC", &[t(&bas), t(&bit)])?;
    if !sk.is_empty() {
        writeln!(m, "
## Soru takibi (bu hafta)
| Ders | Oturum | Soru | Doğru | Yanlış | Başarı | Süre |
|---|---|---|---|---|---|---|")?;
        for r in sk {
            let (so, d) = (r["soru"].as_f64().unwrap_or(0.0), r["dogru"].as_f64().unwrap_or(0.0));
            writeln!(m, "| {} | {} | {} | {} | {} | %{:.0} | {} dk |", x(&r["ders"]), x(&r["oturum"]), x(&r["soru"]), x(&r["dogru"]), x(&r["yanlis"]),
                if so > 0.0 { d / so * 100.0 } else { 0.0 }, x(&r["sure"]))?;
        }
    }
    let den = db.sorgu("SELECT * FROM deneme WHERE tarih>=? AND tarih<=? ORDER BY tarih", &[t(&bas), t(&bit)])?;
    if !den.is_empty() {
        writeln!(m, "\n## Denemeler")?;
        for d in den {
            let d = deneme::deneme_zengin(db, d)?;
            writeln!(m, "- **{}** ({}, {}): toplam {} net", x(&d["ad"]), x(&d["tur"]), x(&d["tarih"]), x(&d["toplam_net"]))?;
            for dt in d["testler"].as_array().cloned().unwrap_or_default() {
                writeln!(m, "  - {}: {}D {}Y {}B = {} net{}", x(&dt["ders"]), x(&dt["dogru"]), x(&dt["yanlis"]), x(&dt["bos"]), x(&dt["net"]),
                    dt["sure"]["metin"].as_str().map(|s| format!(" | {s}")).unwrap_or_default())?;
            }
        }
    }

    let uy = diger::uyku_ozet(db, &json!({"gun": 7}))?;
    if uy["ort_yatis"].is_string() {
        writeln!(m, "\n## Uyku\n- Ortalama yatış {}, kalkış {}, süre {} saat\n- Bant dışı gün: {}", x(&uy["ort_yatis"]), x(&uy["ort_kalkis"]), x(&uy["ort_sure_saat"]),
            uy["bant_disi"].as_array().map(|a| a.len()).unwrap_or(0))?;
    }

    let ozetler = db.sorgu("SELECT tarih, ozet FROM gun WHERE tarih>=? AND tarih<=? AND ozet IS NOT NULL AND ozet<>'' ORDER BY tarih", &[t(&bas), t(&bit)])?;
    if !ozetler.is_empty() {
        writeln!(m, "\n## Günlük özetlerim")?;
        for o in ozetler {
            writeln!(m, "- **{}**: {}", guzel_tarih(o["tarih"].as_str().unwrap_or("")), o["ozet"].as_str().unwrap_or("").replace('\n', " "))?;
        }
    }

    let oneri = haftalik_oneri(db, &bas, &bit)?;
    writeln!(m, "\n## Gelecek hafta için öneri (kurala dayalı)\n{oneri}")?;
    if b(v, "claude_icin").unwrap_or(true) {
        writeln!(m, "\n---\n**Claude'dan isteğim:** Bu haftayı değerlendir. Neyi iyi yaptım, nerede kaydım, gelecek hafta için somut 3 öneri ver. Planımı gerekirse düzelt.\n\n{}", plan_sema())?;
    }
    Ok(json!({"markdown": m, "oneri": oneri}))
}

pub fn haftalik_oneri(db: &Db, bas: &str, bit: &str) -> Result<String> {
    // kural sirasi: 3B uyarisi > geride kalan kaynak > paragraf bakim > D hatalari baskin > zincir > genel
    if let Some(u) = hata::uc_b_uyarilari(db)?.first() {
        return Ok(format!("{} / {} konusunda bilgi hataları birikti. Haftaya bu konunun kısa tekrarıyla başla (önce boş kâğıda kuralları yaz).", x(&u["ders"]), x(&u["konu"])));
    }
    for k in kaynak::kaynaklar_tempolu(db, true)? {
        if k["tempo"]["durum"] == "geride" {
            return Ok(format!("{} hedefin gerisinde: günde {} {} gerekiyor. Ya tempoyu artır ya hedef tarihi gerçekçi hale getir.", x(&k["ad"]), x(&k["tempo"]["gerekli_gunluk"]), x(&k["birim_turu"])));
        }
    }
    let par = db.tek("SELECT SUM(dogru) AS d, SUM(dogru+yanlis+bos) AS t FROM cozum c JOIN test s ON s.id=c.test_id WHERE s.ders='Paragraf' AND substr(c.tarih,1,10)>=?", &[t(gun_ekle(bit, -27)?)])?;
    if let Some(p) = par {
        let (d, tt) = (p["d"].as_f64().unwrap_or(0.0), p["t"].as_f64().unwrap_or(0.0));
        if tt >= 60.0 && d / tt >= 0.93 {
            return Ok(format!("Paragraf %{:.0}. Bakım moduna al (haftada 2-3 fasikül), kazanılan zamanı matematiğe ver.", d / tt * 100.0));
        }
    }
    let r = db.tek("SELECT SUM(etiket='D') AS d, SUM(etiket='B') AS b, COUNT(*) AS t FROM hata WHERE tarih>=? AND tarih<=?", &[t(bas), t(bit)])?.unwrap_or(json!({}));
    let (d, b_, tt) = (r["d"].as_f64().unwrap_or(0.0), r["b"].as_f64().unwrap_or(0.0), r["t"].as_f64().unwrap_or(0.0));
    if tt >= 8.0 && d > b_ * 1.5 {
        return Ok("Hataların çoğu dikkat (D). Yeni konu değil kontrol alışkanlığı lazım: her soruda cevabı yazmadan önce kökü tekrar oku, haftada 1 süreli karma deneme yap.".into());
    }
    let z = gun::zincir(db)?;
    if z["zincir"].as_i64().unwrap_or(0) < 3 {
        return Ok("Zincir kısa. Bu hafta hedef büyük değil, her gün en az minimum gün. Süreklilik önce gelir.".into());
    }
    Ok("Ritim iyi. Aynı tempoda devam, hafta sonu yanlışlardan 20 soruluk karma deneme çöz.".into())
}

pub fn rapor_hatalar(db: &Db, v: &Value) -> Result<Value> {
    let liste = hata::hatalar(db, v)?;
    let arr = liste.as_array().cloned().unwrap_or_default();
    let mut m = String::new();
    writeln!(m, "# Hata raporu ({} hata)\n", arr.len())?;
    let u = ust(db);
    if !u.is_empty() { writeln!(m, "> {u}\n")?; }
    writeln!(m, "Etiketler: B = bilgi (kuralı bilmiyordum), D = dikkat (biliyordum, kaydım), Ş = şık (doğru buldum yanlış işaretledim), Z = zaman / boş.\n")?;
    // ozet
    let mut ders: std::collections::BTreeMap<String, [i64; 5]> = Default::default();
    for h in &arr {
        let e = ders.entry(h["ders"].as_str().unwrap_or("?").to_string()).or_default();
        match h["etiket"].as_str().unwrap_or("") { "B" => e[0] += 1, "D" => e[1] += 1, "Ş" => e[2] += 1, "Z" => e[3] += 1, _ => e[4] += 1 }
    }
    writeln!(m, "## Özet\n| Ders | B | D | Ş | Z | Etiketsiz |\n|---|---|---|---|---|---|")?;
    for (d, c) in &ders {
        writeln!(m, "| {d} | {} | {} | {} | {} | {} |", c[0], c[1], c[2], c[3], c[4])?;
    }
    let kal = hata::en_sik_kaliplar(db, s(v, "bas").as_deref(), 5)?;
    if !kal.is_empty() {
        writeln!(m, "\nEn sık kalıplar: {}", kal.iter().map(|k| format!("{} ({})", x(&k["kalip"]), x(&k["sayi"]))).collect::<Vec<_>>().join(", "))?;
    }
    let sik = hata::sik_analizi(db)?;
    for y in sik["yorum"].as_array().cloned().unwrap_or_default() {
        writeln!(m, "- {}", y.as_str().unwrap_or(""))?;
    }
    writeln!(m, "\n## Hatalar\n| id | Tarih | Ders | Konu | Kaynak | Sayfa/Soru | Benim → Doğru | Etiket | Neden çekici geldi | Kalıplar | Tekrar (başarısız) | Durum |\n|---|---|---|---|---|---|---|---|---|---|---|---|")?;
    for h in &arr {
        let kal = h["kaliplar"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_default();
        writeln!(m, "| {} | {} | {} | {} | {} | s.{} / {} | {} → {} | {} | {} | {} | {} ({}) | {} |", x(&h["id"]), x(&h["tarih"]), x(&h["ders"]), x(&h["konu"]),
            x(&h["kaynak"]), x(&h["sayfa"]), x(&h["soru_no"]), x(&h["secilen"]), x(&h["dogru_cevap"]), x(&h["etiket"]), x(&h["neden"]),
            if kal.is_empty() { "-".into() } else { kal }, x(&h["tekrar_sayisi"]), x(&h["basarisiz"]), x(&h["durum"]))?;
    }
    if b(v, "claude_icin").unwrap_or(true) {
        writeln!(m, "\n---\n**Claude'dan isteğim:**\n1. Bu hatalardan kalıp çıkar: hangi tip hatayı tekrar tekrar yapıyorum?\n2. Etiketsiz olanlara B/D/Ş/Z öner (son karar benim).\n3. En kritik 3 hata için aynı kalıpta, farklı sayılarla benzer soru üret (cevap + adım adım çözüm).\n4. Kural kartı olması gereken kuralları kart olarak yaz.\n(Soruların görselleri bende; gerekirse fotoğrafını ayrıca atarım.)\n\n{}", plan_sema())?;
    }
    Ok(json!({"markdown": m, "adet": arr.len()}))
}

pub fn rapor_deneme(db: &Db, v: &Value) -> Result<Value> {
    let id = ri(v, "id")?;
    let d = deneme::deneme_detay(db, id)?;
    let mut m = String::new();
    writeln!(m, "# Deneme: {} ({}, {})\n", x(&d["ad"]), x(&d["tur"]), x(&d["tarih"]))?;
    writeln!(m, "| Test | D | Y | B | Net | Temiz net (işlenmemiş hariç) | Süre |\n|---|---|---|---|---|---|---|")?;
    for dt in d["testler"].as_array().cloned().unwrap_or_default() {
        writeln!(m, "| {} | {} | {} | {} | {} | {} | {} |", x(&dt["ders"]), x(&dt["dogru"]), x(&dt["yanlis"]), x(&dt["bos"]), x(&dt["net"]), x(&dt["temiz_net"]),
            dt["sure"]["metin"].as_str().unwrap_or("-"))?;
    }
    writeln!(m, "\n**Toplam: {} net** (temiz {})", x(&d["toplam_net"]), x(&d["temiz_net"]))?;
    if let Some(nt) = d["notlar"].as_str() { writeln!(m, "\nNot: {nt}")?; }
    let onceki = db.sorgu("SELECT * FROM deneme WHERE tur=? AND (tarih<? OR (tarih=? AND id<?)) ORDER BY tarih DESC, id DESC LIMIT 3", &[t(d["tur"].as_str().unwrap_or("TYT")), t(d["tarih"].as_str().unwrap_or("")), t(d["tarih"].as_str().unwrap_or("")), n(id)])?;
    if !onceki.is_empty() {
        writeln!(m, "\n## Önceki denemeler")?;
        for o in onceki {
            let o = deneme::deneme_zengin(db, o)?;
            writeln!(m, "- {} ({}): {} net | {}", x(&o["ad"]), x(&o["tarih"]), x(&o["toplam_net"]),
                o["testler"].as_array().map(|a| a.iter().map(|t| format!("{} {}", x(&t["ders"]), x(&t["net"]))).collect::<Vec<_>>().join(", ")).unwrap_or_default())?;
        }
    }
    let hs = d["hatalar"].as_array().cloned().unwrap_or_default();
    if !hs.is_empty() {
        writeln!(m, "\n## Bu denemenin hataları ({})", hs.len())?;
        for h in hs {
            writeln!(m, "- #{} {} / {} soru {}: {} → {}, etiket {}{}", x(&h["id"]), x(&h["ders"]), x(&h["konu"]), x(&h["soru_no"]), x(&h["secilen"]), x(&h["dogru_cevap"]), x(&h["etiket"]),
                h["neden"].as_str().map(|n| format!(", neden: {n}")).unwrap_or_default())?;
        }
    }
    if b(v, "claude_icin").unwrap_or(true) {
        writeln!(m, "\n---\n**Claude'dan isteğim:** Denemeyi önceki denemelerle karşılaştır, net kaybının nereden geldiğini (bilgi mi dikkat mi süre mi) söyle, bir sonraki denemeye kadar ne yapmam gerektiğini yaz.\n\n{}", plan_sema())?;
    }
    Ok(json!({"markdown": m}))
}

/// Yeni bir sohbete "beni tani" diye yapistirilacak tam durum ozeti.
pub fn rapor_genel(db: &Db, _v: &Value) -> Result<Value> {
    let mut m = String::new();
    let bugun = bugun_str(db);
    writeln!(m, "# Genel durum ({})\n", guzel_tarih(&bugun))?;
    let u = ust(db);
    if !u.is_empty() { writeln!(m, "> {u}\n")?; }
    let z = gun::zincir(db)?;
    writeln!(m, "- Zincir: {} gün (en uzun {})", z["zincir"], z["en_uzun"])?;
    let od = diger::odak_ozet(db)?;
    writeln!(m, "- Bu hafta odak: {:.1} saat", od["hafta_dk"].as_f64().unwrap_or(0.0) / 60.0)?;
    if let Some(a) = db.tek("SELECT * FROM takvim WHERE tur='asama' AND bas<=? AND COALESCE(bit,bas)>=? LIMIT 1", &[t(&bugun), t(&bugun)])? {
        writeln!(m, "- Şu anki aşama: {} ({} → {})", x(&a["baslik"]), x(&a["bas"]), x(&a["bit"]))?;
    }
    writeln!(m, "\n## Aktif kaynaklar")?;
    for k in kaynak::kaynaklar_tempolu(db, true)? {
        writeln!(m, "- {} ({}): {}/{} {} (%{}), tempo {}/gün, tahmini bitiş {}, hedef {}", x(&k["ad"]), x(&k["ders"]), x(&k["konum"]), x(&k["toplam"]), x(&k["birim_turu"]),
            x(&k["tempo"]["yuzde"]), x(&k["tempo"]["hiz"]), x(&k["tempo"]["tahmini_bitis"]), x(&k["hedef_tarih"]))?;
    }
    writeln!(m, "\n## Son denemeler")?;
    for d in db.sorgu("SELECT * FROM deneme ORDER BY tarih DESC, id DESC LIMIT 5", &[])? {
        let d = deneme::deneme_zengin(db, d)?;
        writeln!(m, "- {} ({}, {}): {} net | {}", x(&d["ad"]), x(&d["tur"]), x(&d["tarih"]), x(&d["toplam_net"]),
            d["testler"].as_array().map(|a| a.iter().map(|t| format!("{} {}", x(&t["ders"]), x(&t["net"]))).collect::<Vec<_>>().join(", ")).unwrap_or_default())?;
    }
    let gn = deneme::guncel_netler(db)?;
    writeln!(m, "\n## Hedef netlere uzaklık")?;
    if let Some(o) = gn["karsilastirma"].as_object() {
        for (k, v) in o {
            writeln!(m, "- {k}: {} / hedef {}", x(&v["mevcut"]), x(&v["hedef"]))?;
        }
    }
    let ana = hata::analiz(db, &json!({}))?;
    writeln!(m, "\n## Hata defteri\n- Toplam {} hata, {} kapandı", x(&ana["toplam"]), x(&ana["kapanan"]))?;
    for k in ana["kaliplar"].as_array().cloned().unwrap_or_default().iter().take(5) {
        writeln!(m, "- Kalıp: {} ({})", x(&k["kalip"]), x(&k["sayi"]))?;
    }
    for k in ana["konu"].as_array().cloned().unwrap_or_default().iter().take(8) {
        writeln!(m, "- Konu: {} / {}: {} hata (B {}, D {})", x(&k["ders"]), x(&k["konu"]), x(&k["sayi"]), x(&k["b"]), x(&k["d"]))?;
    }
    writeln!(m, "\n## Yaklaşan takvim")?;
    for e in db.sorgu("SELECT * FROM takvim WHERE tur<>'asama' AND COALESCE(bit,bas)>=? ORDER BY bas LIMIT 8", &[t(&bugun)])? {
        writeln!(m, "- {}: {} ({})", x(&e["bas"]), x(&e["baslik"]), x(&e["tur"]))?;
    }
    for n_ in db.sorgu("SELECT * FROM ai_not ORDER BY id DESC LIMIT 3", &[])? {
        writeln!(m, "\n> Önceki Claude notu ({}): **{}** {}", x(&n_["tarih"]), x(&n_["baslik"]), n_["metin"].as_str().unwrap_or(""))?;
    }
    writeln!(m, "\n---\n{}", plan_sema())?;
    Ok(json!({"markdown": m}))
}

/// Metnin icinden ilk JSON nesnesini cikarir (```json bloklari dahil).
fn json_cikar(metin: &str) -> Result<Value> {
    if let Ok(v) = serde_json::from_str::<Value>(metin.trim()) {
        return Ok(v);
    }
    let bas = metin.find('{').ok_or_else(|| anyhow!("metinde JSON bulunamadi"))?;
    let mut derinlik = 0i32;
    let mut tirnak = false;
    let mut kacis = false;
    for (k, c) in metin[bas..].char_indices() {
        if tirnak {
            if kacis { kacis = false; } else if c == '\\' { kacis = true; } else if c == '"' { tirnak = false; }
            continue;
        }
        match c {
            '"' => tirnak = true,
            '{' => derinlik += 1,
            '}' => {
                derinlik -= 1;
                if derinlik == 0 {
                    return Ok(serde_json::from_str(&metin[bas..bas + k + 1])?);
                }
            }
            _ => {}
        }
    }
    Err(anyhow!("JSON kapanmamis"))
}

fn kaynak_bul(db: &Db, ad: &str) -> Result<Option<i64>> {
    Ok(db.tek("SELECT id FROM kaynak WHERE ad=? OR ad LIKE ? ORDER BY (ad=?) DESC LIMIT 1", &[t(ad), t(format!("%{ad}%")), t(ad)])?.and_then(|r| r["id"].as_i64()))
}

/// Claude'un cevabindaki plan JSON'unu uygular. metin (yapistirilan cevap) ya da plan (nesne).
pub fn plan_ice_al(db: &Db, v: &Value) -> Result<Value> {
    let plan = match v.get("plan") {
        Some(p) if p.is_object() => p.clone(),
        _ => json_cikar(&rs(v, "metin")?)?,
    };
    let onizleme = b(v, "onizleme").unwrap_or(false);
    let bos = vec![];
    let mut ozet = serde_json::Map::new();
    let mut hatalar_ = Vec::new();
    let tx = db.conn.unchecked_transaction()?;
    let simdi_ = simdi();
    let bugun = bugun_str(db);
    let mut say = |k: &str| { let e = ozet.entry(k.to_string()).or_insert(json!(0)); *e = json!(e.as_i64().unwrap_or(0) + 1); };

    for nt in plan["notlar"].as_array().unwrap_or(&bos) {
        if let Some(metin) = s(nt, "metin") {
            db.kaydet("ai_not", &json!({"tarih": bugun, "baslik": nt.get("baslik"), "metin": metin, "kaynak": "claude"}))?;
            say("notlar");
        }
    }
    for g in plan["gorevler"].as_array().unwrap_or(&bos) {
        let Some(baslik) = s(g, "baslik") else { continue };
        let tarih_s = s(g, "tarih").unwrap_or_else(|| bugun.clone());
        if tarih(&tarih_s).is_err() { hatalar_.push(format!("görev tarihi geçersiz: {tarih_s}")); continue; }
        let kid = match s(g, "kaynak") { Some(k) => kaynak_bul(db, &k)?, None => None };
        gun::gorev_ekle(db, &json!({"tarih": tarih_s, "baslik": baslik, "kaynak_id": kid, "hedef_miktar": g.get("hedef_miktar"), "koken": "plan"}))?;
        say("gorevler");
    }
    for e in plan["takvim"].as_array().unwrap_or(&bos) {
        let (Some(baslik), Some(bas)) = (s(e, "baslik"), s(e, "bas")) else { continue };
        if tarih(&bas).is_err() { hatalar_.push(format!("takvim tarihi geçersiz: {bas}")); continue; }
        db.kaydet("takvim", &json!({"baslik": baslik, "tur": s(e, "tur").unwrap_or_else(|| "etkinlik".into()), "bas": bas, "bit": e.get("bit"), "mod": e.get("mod"), "notlar": e.get("notlar")}))?;
        say("takvim");
    }
    for k in plan["kartlar"].as_array().unwrap_or(&bos) {
        let Some(on) = s(k, "on_yuz") else { continue };
        db.kaydet("kart", &json!({"ders": k.get("ders"), "konu": k.get("konu"), "tema": k.get("tema").or(k.get("konu")), "on_yuz": on, "arka": k.get("arka"),
            "neden": k.get("neden"), "sik_hata": k.get("sik_hata"), "kutu": 1, "sonraki": bugun, "olusturma": simdi_}))?;
        say("kartlar");
    }
    for h in plan["hata_guncelle"].as_array().unwrap_or(&bos) {
        let Some(id) = i(h, "id") else { continue };
        if db.getir("hata", id).is_err() { hatalar_.push(format!("hata #{id} yok")); continue; }
        let mut g = json!({"id": id});
        for k in ["etiket", "kaliplar", "neden", "konu"] {
            if let Some(x) = h.get(k) { g[k] = x.clone(); }
        }
        hata::hata_guncelle(db, &g)?;
        if let Some(a) = h["kaliplar"].as_array() {
            for kp in a.iter().filter_map(|x| x.as_str()) {
                db.calis("INSERT OR IGNORE INTO kalip(ad) VALUES(?)", &[t(kp)])?;
            }
        }
        say("hata_guncelle");
    }
    for bs in plan["benzer_sorular"].as_array().unwrap_or(&bos) {
        let Some(soru) = s(bs, "soru") else { continue };
        let h = i(bs, "hata_id").and_then(|id| db.getir("hata", id).ok());
        let arka = format!("Cevap: {}\n\n{}", s(bs, "cevap").unwrap_or_default(), s(bs, "cozum").unwrap_or_default());
        db.kaydet("kart", &json!({"ders": h.as_ref().map(|h| h["ders"].clone()), "konu": h.as_ref().map(|h| h["konu"].clone()), "tema": "Benzer sorular",
            "on_yuz": soru, "arka": arka, "kutu": 1, "sonraki": bugun, "hata_id": bs.get("hata_id"), "olusturma": simdi_}))?;
        say("benzer_sorular");
    }
    for kh in plan["kaynak_hedefleri"].as_array().unwrap_or(&bos) {
        let (Some(ad), Some(ht)) = (s(kh, "kaynak"), s(kh, "hedef_tarih")) else { continue };
        match kaynak_bul(db, &ad)? {
            Some(kid) => { db.calis("UPDATE kaynak SET hedef_tarih=? WHERE id=?", &[t(ht), n(kid)])?; say("kaynak_hedefleri"); }
            None => hatalar_.push(format!("kaynak bulunamadı: {ad}")),
        }
    }
    if onizleme {
        tx.rollback()?;
    } else {
        tx.commit()?;
    }
    Ok(json!({"uygulandi": !onizleme, "ozet": ozet, "uyarilar": hatalar_}))
}
