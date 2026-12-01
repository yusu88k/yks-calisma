//! Telefon <-> PC esitleme (ayni Wi-Fi). Internet ve hesap yok.
//!
//! Model: her esitlenen satirda `uid` (kalici kimlik) ve `degisti` (UTC zaman) var; tetikleyiciler yazar.
//! Esitlemede "son yazan kazanir". Satirlar arasi baglar (kitap_id, hata_id...) karsi tarafa uid olarak gider,
//! orada yerel id'ye cevrilir. Silmeler `silinen` tablosundan gider. Ayni seyi iki tarafta da olusturmus
//! olabilecegin kayitlar (ayni gunun sablon gorevi, ayni adli kalip...) dogal anahtarla birlestirilir.
//! Dosyalar (kitap PDF'leri, hata fotograflari) goreli yoluyla tasinir.
//!
//! Tasima: PC'de kucuk bir HTTP sunucusu (`sunucu_baslat`), telefon `esitle(adres, kod)` ile baglanir.
use crate::ayar;
use crate::db::{json_to_sql, n, t, Db, ESITLENEN, ZAMAN_SQL};
use anyhow::{anyhow, bail, Result};
use rusqlite::types::Value as SqlValue;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const VARSAYILAN_PORT: u16 = 47800;

/// (tablo, kolon, hedef tablo): uid'ye cevrilecek baglar
const BAGLAR: &[(&str, &str, &str)] = &[
    ("kaynak", "kitap_id", "kitap"),
    ("kitap", "kaynak_id", "kaynak"),
    ("test", "kitap_id", "kitap"),
    ("soru", "test_id", "test"),
    ("konu", "kaynak_id", "kaynak"),
    ("sablon", "kaynak_id", "kaynak"),
    ("gorev", "kaynak_id", "kaynak"),
    ("gorev", "sablon_id", "sablon"),
    ("ilerleme", "kaynak_id", "kaynak"),
    ("ilerleme", "gorev_id", "gorev"),
    ("deneme", "kitap_id", "kitap"),
    ("deneme_test", "deneme_id", "deneme"),
    ("deneme_test", "test_id", "test"),
    ("cozum", "test_id", "test"),
    ("cozum", "deneme_id", "deneme"),
    ("hata", "kitap_id", "kitap"),
    ("hata", "test_id", "test"),
    ("hata", "soru_id", "soru"),
    ("hata", "cozum_id", "cozum"),
    ("hata", "deneme_id", "deneme"),
    ("hata_tekrar", "hata_id", "hata"),
    ("kart", "hata_id", "hata"),
    ("kart_tekrar", "kart_id", "kart"),
    ("oturum", "kaynak_id", "kaynak"),
    ("soru_kaydi", "kaynak_id", "kaynak"),
];

/// Iki tarafta ayri ayri olusmus "ayni" kayitlari bulmak icin dogal anahtarlar (uid'li kolonlar dahil).
const DOGAL: &[(&str, &[&str])] = &[
    ("kaynak", &["ad"]),
    ("kitap", &["ad"]),
    ("test", &["kitap_id", "ad"]),
    ("soru", &["test_id", "no"]),
    ("konu", &["kaynak_id", "ad"]),
    ("sablon", &["baslik"]),
    ("gorev", &["tarih", "sablon_id"]),
    ("kalip", &["ad"]),
    ("takvim", &["baslik", "bas"]),
    ("deneme", &["ad", "tarih"]),
];

pub fn simdi_utc(db: &Db) -> Result<String> {
    Ok(db.conn.query_row(&format!("SELECT {ZAMAN_SQL}"), [], |r| r.get(0))?)
}

fn id_den_uid(db: &Db, tablo: &str, id: i64) -> Result<Option<String>> {
    Ok(db.tek(&format!("SELECT uid FROM {tablo} WHERE id=?"), &[n(id)])?.and_then(|r| r["uid"].as_str().map(String::from)))
}

fn uid_den_id(db: &Db, tablo: &str, uid: &str, takma: &HashMap<String, i64>) -> Result<Option<i64>> {
    if let Some(i) = takma.get(uid) {
        return Ok(Some(*i));
    }
    Ok(db.tek(&format!("SELECT id FROM {tablo} WHERE uid=?"), &[t(uid)])?.and_then(|r| r["id"].as_i64()))
}

/// `son` zamanindan (UTC) sonra degisen her sey.
pub fn degisenler(db: &Db, son: &str) -> Result<Value> {
    let zaman = simdi_utc(db)?;
    let mut tablolar = Map::new();
    for tb in ESITLENEN {
        let mut satirlar = Vec::new();
        for mut r in db.sorgu(&format!("SELECT * FROM {tb} WHERE degisti > ?"), &[t(son)])? {
            let o = r.as_object_mut().ok_or_else(|| anyhow!("satir"))?;
            o.remove("id");
            for (bt, kol, hedef) in BAGLAR {
                if bt == tb {
                    let u = match o.get(*kol).and_then(|x| x.as_i64()) { Some(i) => id_den_uid(db, hedef, i)?, None => None };
                    o.remove(*kol);
                    o.insert(format!("{kol}__uid"), json!(u));
                }
            }
            if *tb == "karma" {
                let ids: Vec<i64> = o.get("hata_ids").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_i64()).collect()).unwrap_or_default();
                let mut uidler = Vec::new();
                for i in ids {
                    if let Some(u) = id_den_uid(db, "hata", i)? { uidler.push(u); }
                }
                o.remove("hata_ids");
                o.insert("hata_ids__uid".into(), json!(uidler));
            }
            satirlar.push(r);
        }
        if !satirlar.is_empty() {
            tablolar.insert(tb.to_string(), Value::Array(satirlar));
        }
    }
    let gun = db.sorgu("SELECT * FROM gun WHERE degisti > ?", &[t(son)])?;
    let uyku = db.sorgu("SELECT * FROM uyku WHERE degisti > ?", &[t(son)])?;
    let ayar_ = db.sorgu("SELECT anahtar, deger, degisti FROM ayar WHERE degisti > ? AND substr(anahtar,1,1) <> '_'", &[t(son)])?;
    let silinen = db.sorgu("SELECT tablo, anahtar, zaman FROM silinen WHERE zaman > ?", &[t(son)])?;
    Ok(json!({"surum": 1, "zaman": zaman, "tablolar": tablolar, "gun": gun, "uyku": uyku, "ayar": ayar_, "silinen": silinen}))
}

/// Zaman damgasini ms kaydirir (iki cihazin saat farkini duzeltmek icin). Bicim: YYYY-MM-DDTHH:MM:SS.fff
pub fn kaydir(z: &str, ms: i64) -> String {
    if ms == 0 || z.is_empty() { return z.to_string(); }
    match chrono::NaiveDateTime::parse_from_str(z, "%Y-%m-%dT%H:%M:%S%.f") {
        Ok(t) => (t + chrono::Duration::milliseconds(ms)).format("%Y-%m-%dT%H:%M:%S%.3f").to_string(),
        Err(_) => z.to_string(),
    }
}

fn ms_farki(a: &str, b: &str) -> i64 {
    let c = |z: &str| chrono::NaiveDateTime::parse_from_str(z, "%Y-%m-%dT%H:%M:%S%.f").ok();
    match (c(a), c(b)) { (Some(x), Some(y)) => (x - y).num_milliseconds(), _ => 0 }
}

/// Karsi taraftan gelen degisiklikleri uygular. Son yazan kazanir.
/// `kaydirma_ms`: karsi tarafin saatini bizim saatimize ceviren fark (bizim_saat - onun_saati).
pub fn uygula(db: &Db, paket: &Value, kaydirma_ms: i64) -> Result<Value> {
    db.esitleme_modu(true);
    let r = (|| -> Result<Value> {
        let tx = db.conn.unchecked_transaction()?;
        let mut sayim: Map<String, Value> = Map::new();
        let mut takma: HashMap<String, i64> = HashMap::new(); // karsi uid -> yerel id (dogal eslesmede)
        let mut ertelenen: Vec<(String, i64, String, String)> = Vec::new();
        let bos = vec![];
        for tb in ESITLENEN {
            let mut eklenen = 0;
            let mut guncellenen = 0;
            for satir in paket["tablolar"][*tb].as_array().unwrap_or(&bos) {
                let Some(o) = satir.as_object() else { continue };
                let uid = o.get("uid").and_then(|x| x.as_str()).ok_or_else(|| anyhow!("{tb}: uid yok"))?.to_string();
                let degisti = kaydir(o.get("degisti").and_then(|x| x.as_str()).unwrap_or(""), kaydirma_ms);
                // baglari yerel id'ye cevir
                let mut kolonlar: Vec<(String, SqlValue)> = Vec::new();
                let mut bekleyen: Vec<(String, String)> = Vec::new();
                for (k, v) in o {
                    if k == "uid" || k == "degisti" { continue; }
                    if let Some(kol) = k.strip_suffix("__uid") {
                        if kol == "hata_ids" {
                            let mut ids = Vec::new();
                            for u in v.as_array().unwrap_or(&bos) {
                                if let Some(i) = u.as_str().map(|u| uid_den_id(db, "hata", u, &takma)).transpose()?.flatten() { ids.push(i); }
                            }
                            kolonlar.push(("hata_ids".into(), t(Value::from(ids).to_string())));
                            continue;
                        }
                        let hedef = BAGLAR.iter().find(|(bt, bk, _)| bt == tb && *bk == kol).map(|x| x.2).unwrap_or("");
                        let yerel = match v.as_str() { Some(u) => uid_den_id(db, hedef, u, &takma)?, None => None };
                        if yerel.is_none() {
                            if let Some(u) = v.as_str() { bekleyen.push((kol.to_string(), u.to_string())); }
                        }
                        kolonlar.push((kol.to_string(), yerel.map(n).unwrap_or(SqlValue::Null)));
                        continue;
                    }
                    if !k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { continue; }
                    let deger = if v.is_array() || v.is_object() { t(v.to_string()) } else { json_to_sql(v) };
                    kolonlar.push((k.clone(), deger));
                }
                // yerel karsilik: once uid, sonra dogal anahtar
                let mut yerel = db.tek(&format!("SELECT id, uid, degisti FROM {tb} WHERE uid=?"), &[t(&uid)])?;
                if yerel.is_none() {
                    if let Some((_, alanlar)) = DOGAL.iter().find(|(d, _)| d == tb) {
                        let mut kos = Vec::new();
                        let mut p = Vec::new();
                        let mut tam = true;
                        for a in alanlar.iter() {
                            match kolonlar.iter().find(|(k, _)| k == a) {
                                Some((_, SqlValue::Null)) | None => { tam = false; break; }
                                Some((_, v)) => { kos.push(format!("{a}=?")); p.push(v.clone()); }
                            }
                        }
                        if tam {
                            if let Some(es) = db.tek(&format!("SELECT id, uid, degisti FROM {tb} WHERE {} LIMIT 1", kos.join(" AND ")), &p)? {
                                let yerel_uid = es["uid"].as_str().unwrap_or("").to_string();
                                let yid = es["id"].as_i64().unwrap_or(0);
                                // iki taraf da kucuk uid'de bulusur
                                if uid < yerel_uid {
                                    db.calis(&format!("UPDATE {tb} SET uid=? WHERE id=?"), &[t(&uid), n(yid)])?;
                                } else {
                                    takma.insert(uid.clone(), yid);
                                }
                                yerel = Some(es);
                            }
                        }
                    }
                }
                let yerel_id = match yerel {
                    None => {
                        let mut adlar: Vec<String> = kolonlar.iter().map(|(k, _)| k.clone()).collect();
                        let mut degerler: Vec<SqlValue> = kolonlar.into_iter().map(|(_, v)| v).collect();
                        adlar.push("uid".into());
                        degerler.push(t(&uid));
                        adlar.push("degisti".into());
                        degerler.push(t(&degisti));
                        let soru: Vec<&str> = adlar.iter().map(|_| "?").collect();
                        db.calis(&format!("INSERT INTO {tb}({}) VALUES({})", adlar.join(","), soru.join(",")), &degerler)?;
                        eklenen += 1;
                        db.conn.last_insert_rowid()
                    }
                    Some(y) => {
                        let yid = y["id"].as_i64().unwrap_or(0);
                        if degisti.as_str() > y["degisti"].as_str().unwrap_or("") {
                            let set: Vec<String> = kolonlar.iter().map(|(k, _)| format!("{k}=?")).chain(std::iter::once("degisti=?".to_string())).collect();
                            let mut degerler: Vec<SqlValue> = kolonlar.into_iter().map(|(_, v)| v).collect();
                            degerler.push(t(&degisti));
                            degerler.push(n(yid));
                            db.calis(&format!("UPDATE {tb} SET {} WHERE id=?", set.join(",")), &degerler)?;
                            guncellenen += 1;
                        }
                        yid
                    }
                };
                for (kol, u) in bekleyen {
                    ertelenen.push((tb.to_string(), yerel_id, kol, u));
                }
            }
            if eklenen + guncellenen > 0 {
                sayim.insert(tb.to_string(), json!({"eklenen": eklenen, "guncellenen": guncellenen}));
            }
        }
        // ileri baglar (or. kaynak.kitap_id, kitap sonra geldiyse)
        for (tb, id, kol, u) in ertelenen {
            let hedef = BAGLAR.iter().find(|(bt, bk, _)| *bt == tb && *bk == kol).map(|x| x.2).unwrap_or("");
            if let Some(yid) = uid_den_id(db, hedef, &u, &takma)? {
                db.calis(&format!("UPDATE {tb} SET {kol}=? WHERE id=?"), &[n(yid), n(id)])?;
            }
        }
        // tarih anahtarli tablolar
        for (tb, kolonlar) in [("gun", &["mod", "minimum", "ozet", "notlar", "uretildi"][..]), ("uyku", &["yatis", "kalkis", "sekerleme_dk", "notlar"][..])] {
            for r in paket[tb].as_array().unwrap_or(&bos) {
                let Some(tarih) = r["tarih"].as_str() else { continue };
                let gelen_s = kaydir(r["degisti"].as_str().unwrap_or(""), kaydirma_ms);
                let gelen = gelen_s.as_str();
                let yerel = db.tek(&format!("SELECT degisti FROM {tb} WHERE tarih=?"), &[t(tarih)])?;
                if yerel.as_ref().map(|y| gelen > y["degisti"].as_str().unwrap_or("")).unwrap_or(true) {
                    db.calis(&format!("INSERT OR IGNORE INTO {tb}(tarih) VALUES(?)"), &[t(tarih)])?;
                    let set: Vec<String> = kolonlar.iter().map(|k| format!("{k}=?")).collect();
                    let mut p: Vec<SqlValue> = kolonlar.iter().map(|k| json_to_sql(&r[*k])).collect();
                    // gun.uretildi: karsi taraf uretmis olsa bile burada da uretilmis say (cift gorev olmasin)
                    p.push(t(gelen));
                    p.push(t(tarih));
                    db.calis(&format!("UPDATE {tb} SET {}, degisti=? WHERE tarih=?", set.join(",")), &p)?;
                }
            }
        }
        for r in paket["ayar"].as_array().unwrap_or(&bos) {
            let Some(k) = r["anahtar"].as_str() else { continue };
            if k.starts_with('_') { continue; }
            let gelen_s = kaydir(r["degisti"].as_str().unwrap_or(""), kaydirma_ms);
            let gelen = gelen_s.as_str();
            let yerel = db.tek("SELECT degisti FROM ayar WHERE anahtar=?", &[t(k)])?;
            if yerel.as_ref().map(|y| gelen > y["degisti"].as_str().unwrap_or("")).unwrap_or(true) {
                db.calis("INSERT INTO ayar(anahtar, deger, degisti) VALUES(?,?,?) ON CONFLICT(anahtar) DO UPDATE SET deger=excluded.deger, degisti=excluded.degisti",
                    &[t(k), t(r["deger"].to_string()), t(gelen)])?;
            }
        }
        let mut silinen_say = 0;
        for s in paket["silinen"].as_array().unwrap_or(&bos) {
            let (Some(tb), Some(u), Some(z0)) = (s["tablo"].as_str(), s["anahtar"].as_str(), s["zaman"].as_str()) else { continue };
            let z = kaydir(z0, kaydirma_ms);
            let z = z.as_str();
            if !ESITLENEN.contains(&tb) { continue; }
            // silmeden sonra yerelde degistiyse yerel kazanir
            silinen_say += db.calis(&format!("DELETE FROM {tb} WHERE uid=? AND (degisti IS NULL OR degisti <= ?)"), &[t(u), t(z)])?;
        }
        tx.commit()?;
        Ok(json!({"tablolar": sayim, "silinen": silinen_say}))
    })();
    db.esitleme_modu(false);
    r
}

// ---------------- dosyalar ----------------

fn gecerli_yol(yol: &str) -> bool {
    !yol.contains("..") && !yol.contains(':') && (yol.starts_with("kitaplar/") || yol.starts_with("fotolar/"))
}

/// Veritabaninin bahsettigi dosyalar (var olsun olmasin).
pub fn bahsedilen_dosyalar(db: &Db) -> Result<Vec<String>> {
    let mut v: Vec<String> = db.sorgu("SELECT pdf AS y FROM kitap WHERE pdf IS NOT NULL UNION SELECT foto FROM hata WHERE foto IS NOT NULL", &[])?
        .into_iter().filter_map(|r| r["y"].as_str().map(|s| s.replace('\\', "/"))).filter(|y| gecerli_yol(y)).collect();
    v.sort();
    v.dedup();
    Ok(v)
}

pub fn eksik_dosyalar(db: &Db) -> Result<Vec<String>> {
    Ok(bahsedilen_dosyalar(db)?.into_iter().filter(|y| !db.dizin.join(y).exists()).collect())
}

pub fn eldeki_dosyalar(db: &Db) -> Result<Vec<String>> {
    Ok(bahsedilen_dosyalar(db)?.into_iter().filter(|y| db.dizin.join(y).exists()).collect())
}

// ---------------- kucuk HTTP ----------------

struct Istek {
    yontem: String,
    yol: String,
    sorgu: HashMap<String, String>,
    basliklar: HashMap<String, String>,
    govde: Vec<u8>,
}

fn url_coz(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(x) = u8::from_str_radix(&s[i + 1..i + 3], 16) { out.push(x); i += 3; continue; }
        }
        out.push(if b[i] == b'+' { b' ' } else { b[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn url_kodla(s: &str) -> String {
    s.bytes().map(|c| if c.is_ascii_alphanumeric() || b"-_./".contains(&c) { (c as char).to_string() } else { format!("%{c:02X}") }).collect()
}

fn mesaj_oku(akis: &mut TcpStream) -> Result<(String, HashMap<String, String>, Vec<u8>)> {
    let mut tampon = Vec::new();
    let mut parca = [0u8; 8192];
    let baslik_son;
    loop {
        let k = akis.read(&mut parca)?;
        if k == 0 { bail!("baglanti erken kapandi"); }
        tampon.extend_from_slice(&parca[..k]);
        if let Some(p) = tampon.windows(4).position(|w| w == b"\r\n\r\n") { baslik_son = p; break; }
        if tampon.len() > 64 * 1024 { bail!("baslik cok uzun"); }
    }
    let baslik = String::from_utf8_lossy(&tampon[..baslik_son]).to_string();
    let mut satirlar = baslik.split("\r\n");
    let ilk = satirlar.next().unwrap_or("").to_string();
    let mut b = HashMap::new();
    for s in satirlar {
        if let Some((k, v)) = s.split_once(':') { b.insert(k.trim().to_lowercase(), v.trim().to_string()); }
    }
    let uzunluk: usize = b.get("content-length").and_then(|x| x.parse().ok()).unwrap_or(0);
    let mut govde = tampon[baslik_son + 4..].to_vec();
    while govde.len() < uzunluk {
        let k = akis.read(&mut parca)?;
        if k == 0 { break; }
        govde.extend_from_slice(&parca[..k]);
    }
    govde.truncate(uzunluk);
    Ok((ilk, b, govde))
}

fn istek_oku(akis: &mut TcpStream) -> Result<Istek> {
    let (ilk, basliklar, govde) = mesaj_oku(akis)?;
    let mut p = ilk.split_whitespace();
    let yontem = p.next().unwrap_or("").to_string();
    let hedef = p.next().unwrap_or("/").to_string();
    let (yol, q) = hedef.split_once('?').unwrap_or((&hedef, ""));
    let sorgu = q.split('&').filter_map(|kv| kv.split_once('=')).map(|(k, v)| (url_coz(k), url_coz(v))).collect();
    Ok(Istek { yontem, yol: yol.to_string(), sorgu, basliklar, govde })
}

fn yanit_yaz(akis: &mut TcpStream, kod: u16, tip: &str, govde: &[u8]) -> Result<()> {
    let durum = match kod { 200 => "OK", 401 => "Unauthorized", 404 => "Not Found", _ => "Error" };
    akis.write_all(format!("HTTP/1.1 {kod} {durum}\r\nContent-Type: {tip}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", govde.len()).as_bytes())?;
    akis.write_all(govde)?;
    Ok(())
}

// ---------------- PC tarafi: sunucu ----------------

struct Sunucu {
    adres: String,
    kod: String,
    dur: Arc<AtomicBool>,
}
static SUNUCU: Mutex<Option<Sunucu>> = Mutex::new(None);

pub fn yerel_ip() -> String {
    UdpSocket::bind("0.0.0.0:0")
        .and_then(|s| { s.connect("8.8.8.8:80")?; s.local_addr() })
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|_| "127.0.0.1".into())
}

fn sunucu_istek(db: &Db, kod: &str, ist: Istek) -> Result<(u16, &'static str, Vec<u8>)> {
    if ist.yol == "/ping" {
        return Ok((200, "application/json", json!({"ok": true, "uygulama": "yks-app"}).to_string().into_bytes()));
    }
    let gelen = ist.basliklar.get("x-kod").cloned().or_else(|| ist.sorgu.get("kod").cloned()).unwrap_or_default();
    if gelen != kod {
        return Ok((401, "application/json", br#"{"hata":"kod yanlis"}"#.to_vec()));
    }
    match (ist.yontem.as_str(), ist.yol.as_str()) {
        ("POST", "/esitle") => {
            let v: Value = serde_json::from_slice(&ist.govde)?;
            // saat farki: telefonun zaman damgalari PC saatine cevrilir
            let kaydirma = v["istemci_zaman"].as_str().map(|z| ms_farki(&simdi_utc(db).unwrap_or_default(), z)).unwrap_or(0);
            let uygulanan = uygula(db, &v["paket"], kaydirma)?;
            ayar::ayar_kaydet(db, "_esitleme_son_telefon", &json!(crate::util::simdi()))?;
            let son = v["son_sunucu"].as_str().unwrap_or("0").to_string();
            let paket = degisenler(db, &son)?;
            let istemcide: Vec<String> = v["dosyalar"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            let eksik_burada: Vec<String> = eksik_dosyalar(db)?.into_iter().filter(|y| istemcide.contains(y)).collect();
            let mut boyut = Map::new();
            for y in eldeki_dosyalar(db)? {
                if let Ok(m) = std::fs::metadata(db.dizin.join(&y)) { boyut.insert(y, json!(m.len())); }
            }
            Ok((200, "application/json", json!({"paket": paket, "uygulanan": uygulanan, "eksik_sunucuda": eksik_burada, "dosya_boyutlari": boyut, "kaydirma_ms": kaydirma}).to_string().into_bytes()))
        }
        ("GET", "/dosya") => {
            let yol = ist.sorgu.get("yol").cloned().unwrap_or_default();
            if !gecerli_yol(&yol) { return Ok((404, "text/plain", b"yol".to_vec())); }
            match std::fs::read(db.dizin.join(&yol)) {
                Ok(b) => Ok((200, "application/octet-stream", b)),
                Err(_) => Ok((404, "text/plain", b"yok".to_vec())),
            }
        }
        ("POST", "/dosya") => {
            let yol = ist.sorgu.get("yol").cloned().unwrap_or_default();
            if !gecerli_yol(&yol) { return Ok((404, "text/plain", b"yol".to_vec())); }
            let tam = db.dizin.join(&yol);
            if let Some(d) = tam.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(tam, &ist.govde)?;
            Ok((200, "application/json", br#"{"ok":true}"#.to_vec()))
        }
        _ => Ok((404, "text/plain", b"yok".to_vec())),
    }
}

/// PC'de esitleme sunucusunu arka planda baslatir. Telefon ayni Wi-Fi'de adres + kod ile baglanir.
pub fn sunucu_baslat(dizin: PathBuf, port: u16, kod: String) -> Result<Value> {
    let mut s = SUNUCU.lock().map_err(|e| anyhow!("{e}"))?;
    if let Some(v) = s.as_ref() {
        return Ok(json!({"adres": v.adres, "kod": v.kod, "zaten_acik": true}));
    }
    let dinleyici = TcpListener::bind(("0.0.0.0", port)).map_err(|e| anyhow!("{port} portu açılamadı: {e}"))?;
    dinleyici.set_nonblocking(true)?;
    let adres = format!("{}:{port}", yerel_ip());
    let dur = Arc::new(AtomicBool::new(false));
    let (dur2, kod2) = (dur.clone(), kod.clone());
    std::thread::spawn(move || {
        let Ok(db) = Db::ac(Some(dizin)) else { return };
        while !dur2.load(Ordering::SeqCst) {
            match dinleyici.accept() {
                Ok((mut akis, _)) => {
                    let _ = akis.set_nonblocking(false);
                    let _ = akis.set_read_timeout(Some(Duration::from_secs(60)));
                    let sonuc = istek_oku(&mut akis).and_then(|ist| sunucu_istek(&db, &kod2, ist));
                    let _ = match sonuc {
                        Ok((k, tip, govde)) => yanit_yaz(&mut akis, k, tip, &govde),
                        Err(e) => yanit_yaz(&mut akis, 500, "application/json", json!({"hata": e.to_string()}).to_string().as_bytes()),
                    };
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(80)),
                Err(_) => std::thread::sleep(Duration::from_millis(200)),
            }
        }
    });
    // kesif: telefon ag yayinina "YKS_BUL" gonderir, PC "YKS_PC <port>" diye cevaplar
    let dur3 = s_dur_kopya(&dur);
    std::thread::spawn(move || {
        let Ok(udp) = UdpSocket::bind(("0.0.0.0", port + 1)) else { return };
        let _ = udp.set_read_timeout(Some(Duration::from_millis(500)));
        let mut tampon = [0u8; 64];
        while !dur3.load(Ordering::SeqCst) {
            if let Ok((k, kim)) = udp.recv_from(&mut tampon) {
                if &tampon[..k] == b"YKS_BUL" {
                    let _ = udp.send_to(format!("YKS_PC {port}").as_bytes(), kim);
                }
            }
        }
    });
    *s = Some(Sunucu { adres: adres.clone(), kod: kod.clone(), dur });
    Ok(json!({"adres": adres, "kod": kod}))
}

fn s_dur_kopya(d: &Arc<AtomicBool>) -> Arc<AtomicBool> {
    d.clone()
}

/// PC'nin kalici eslestirme kodu (bir kez uretilir, degismez).
pub fn sunucu_kodu(db: &Db) -> Result<String> {
    if let Some(r) = db.tek("SELECT deger FROM ayar WHERE anahtar='_esitleme_sunucu_kod'", &[])? {
        if let Some(k) = r["deger"].as_str() { return Ok(k.to_string()); }
    }
    let kod = format!("{:06}", crate::util::Zar::yeni().sonraki() % 1_000_000);
    ayar::ayar_kaydet(db, "_esitleme_sunucu_kod", &json!(kod))?;
    Ok(kod)
}

/// Ayni agdaki PC'yi bulur: once bilinen son adres, sonra ag yayini.
pub fn pc_bul(son_adres: Option<&str>) -> Option<String> {
    if let Some(a) = son_adres {
        if let Ok(h) = a.to_socket_addrs().map(|mut x| x.next()) {
            if let Some(h) = h {
                if TcpStream::connect_timeout(&h, Duration::from_millis(700)).is_ok() { return Some(a.to_string()); }
            }
        }
    }
    let udp = UdpSocket::bind("0.0.0.0:0").ok()?;
    udp.set_broadcast(true).ok()?;
    udp.set_read_timeout(Some(Duration::from_millis(400))).ok()?;
    let ip = yerel_ip();
    let mut hedefler = vec!["255.255.255.255".to_string()];
    if let Some((bas, _)) = ip.rsplit_once('.') { hedefler.push(format!("{bas}.255")); }
    let kesif_port = VARSAYILAN_PORT + 1;
    for _ in 0..4 {
        for h in &hedefler {
            let _ = udp.send_to(b"YKS_BUL", (h.as_str(), kesif_port));
        }
        let mut tampon = [0u8; 64];
        if let Ok((k, kim)) = udp.recv_from(&mut tampon) {
            let m = String::from_utf8_lossy(&tampon[..k]).to_string();
            if let Some(port) = m.strip_prefix("YKS_PC ") {
                return Some(format!("{}:{}", kim.ip(), port.trim()));
            }
        }
    }
    None
}

/// Telefon: eslestirildiyse PC'yi bul ve sessizce esitle. Eslestirilmemisse ya da PC yoksa hata vermez.
pub fn otomatik_esitle(db: &Db) -> Result<Value> {
    let kod = db.tek("SELECT deger FROM ayar WHERE anahtar='_esitleme_kod'", &[])?.and_then(|r| r["deger"].as_str().map(String::from));
    let Some(kod) = kod else { return Ok(json!({"durum": "eslesmedi"})) };
    let son = db.tek("SELECT deger FROM ayar WHERE anahtar='_esitleme'", &[])?.and_then(|r| r["deger"]["adres"].as_str().map(String::from));
    match pc_bul(son.as_deref()) {
        None => Ok(json!({"durum": "pc_yok"})),
        Some(adres) => {
            let mut r = esitle(db, &adres, &kod)?;
            r["durum"] = json!("tamam");
            Ok(r)
        }
    }
}

/// Telefon: ilk eslestirme. Sadece kod girilir, PC agda bulunur.
pub fn eslestir(db: &Db, kod: &str, adres: Option<&str>) -> Result<Value> {
    let adres = match adres.filter(|a| !a.trim().is_empty()) {
        Some(a) => a.to_string(),
        None => pc_bul(None).ok_or_else(|| anyhow!("PC bulunamadı. PC'de uygulama açık mı, ikisi aynı Wi-Fi'de mi? Olmazsa adresi elle gir."))?,
    };
    let mut r = esitle(db, &adres, kod)?;
    r["adres"] = json!(adres);
    Ok(r)
}

pub fn sunucu_durdur() -> Result<Value> {
    let mut s = SUNUCU.lock().map_err(|e| anyhow!("{e}"))?;
    if let Some(v) = s.take() { v.dur.store(true, Ordering::SeqCst); }
    Ok(json!({"kapali": true}))
}

pub fn durum(db: &Db) -> Result<Value> {
    let s = SUNUCU.lock().map_err(|e| anyhow!("{e}"))?;
    let isaret = db.tek("SELECT deger FROM ayar WHERE anahtar='_esitleme'", &[])?.map(|r| r["deger"].clone()).unwrap_or(Value::Null);
    let son_tel = db.tek("SELECT deger FROM ayar WHERE anahtar='_esitleme_son_telefon'", &[])?.map(|r| r["deger"].clone()).unwrap_or(Value::Null);
    let eslesti = db.tek("SELECT 1 AS x FROM ayar WHERE anahtar='_esitleme_kod'", &[])?.is_some();
    Ok(json!({"sunucu": s.as_ref().map(|v| json!({"adres": v.adres, "kod": v.kod})), "son": isaret, "son_telefon": son_tel, "eslesti": eslesti, "yerel_ip": yerel_ip()}))
}

// ---------------- telefon tarafi: istemci ----------------

fn istek_gonder(adres: &str, yontem: &str, yol: &str, kod: &str, govde: &[u8], zaman_asimi: u64) -> Result<Vec<u8>> {
    let hedef = adres.to_socket_addrs()?.next().ok_or_else(|| anyhow!("adres çözülemedi: {adres}"))?;
    let mut akis = TcpStream::connect_timeout(&hedef, Duration::from_secs(5))
        .map_err(|e| anyhow!("PC'ye bağlanılamadı ({adres}): {e}. Aynı Wi-Fi'de misin, PC'de eşitleme açık mı?"))?;
    akis.set_read_timeout(Some(Duration::from_secs(zaman_asimi)))?;
    akis.write_all(format!("{yontem} {yol} HTTP/1.1\r\nHost: {adres}\r\nX-Kod: {kod}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", govde.len()).as_bytes())?;
    akis.write_all(govde)?;
    let (ilk, _, cevap) = mesaj_oku(&mut akis)?;
    let kodu: u16 = ilk.split_whitespace().nth(1).and_then(|x| x.parse().ok()).unwrap_or(0);
    match kodu {
        200 => Ok(cevap),
        401 => bail!("Eşleştirme kodu yanlış. PC'deki Eşitleme ekranındaki 6 haneli kodu gir."),
        _ => bail!("PC hata döndü ({kodu}): {}", String::from_utf8_lossy(&cevap)),
    }
}

/// Telefondan cagrilir: degisiklikleri PC'ye gonderir, PC'dekileri alir, eksik dosyalari tasir.
pub fn esitle(db: &Db, adres: &str, kod: &str) -> Result<Value> {
    let adres = if adres.contains(':') { adres.trim().to_string() } else { format!("{}:{VARSAYILAN_PORT}", adres.trim()) };
    let isaret = db.tek("SELECT deger FROM ayar WHERE anahtar='_esitleme'", &[])?.map(|r| r["deger"].clone()).unwrap_or(json!({}));
    let son_istemci = isaret["son_istemci"].as_str().unwrap_or("0").to_string();
    let son_sunucu = isaret["son_sunucu"].as_str().unwrap_or("0").to_string();
    let bas = simdi_utc(db)?;
    let paket = degisenler(db, &son_istemci)?;
    let giden: usize = paket["tablolar"].as_object().map(|o| o.values().map(|v| v.as_array().map(|a| a.len()).unwrap_or(0)).sum()).unwrap_or(0);
    let govde = json!({"paket": paket, "son_sunucu": son_sunucu, "dosyalar": eldeki_dosyalar(db)?, "istemci_zaman": simdi_utc(db)?}).to_string();
    let cevap: Value = serde_json::from_slice(&istek_gonder(&adres, "POST", "/esitle", kod, govde.as_bytes(), 120)?)?;
    // PC'nin zaman damgalari telefon saatine cevrilir
    let alinan = uygula(db, &cevap["paket"], -cevap["kaydirma_ms"].as_i64().unwrap_or(0))?;
    let mut gonderilen_dosya = 0;
    for y in cevap["eksik_sunucuda"].as_array().cloned().unwrap_or_default() {
        if let Some(y) = y.as_str() {
            if let Ok(b) = std::fs::read(db.dizin.join(y)) {
                istek_gonder(&adres, "POST", &format!("/dosya?yol={}", url_kodla(y)), kod, &b, 300)?;
                gonderilen_dosya += 1;
            }
        }
    }
    let mut alinan_dosya = 0;
    let mut dosya_hatasi = Vec::new();
    for y in eksik_dosyalar(db)? {
        match istek_gonder(&adres, "GET", &format!("/dosya?yol={}", url_kodla(&y)), kod, &[], 600) {
            Ok(b) => {
                let tam = db.dizin.join(&y);
                if let Some(d) = tam.parent() { std::fs::create_dir_all(d)?; }
                std::fs::write(tam, b)?;
                alinan_dosya += 1;
            }
            Err(e) => dosya_hatasi.push(format!("{y}: {e}")),
        }
    }
    let yeni = json!({"son_istemci": bas, "son_sunucu": cevap["paket"]["zaman"], "adres": adres, "zaman": crate::util::simdi()});
    ayar::ayar_kaydet(db, "_esitleme", &yeni)?;
    db.calis("INSERT INTO ayar(anahtar, deger) VALUES('_esitleme_kod', ?) ON CONFLICT(anahtar) DO UPDATE SET deger=excluded.deger", &[t(json!(kod).to_string())])?;
    Ok(json!({"gonderilen_kayit": giden, "pc_uyguladi": cevap["uygulanan"], "alinan": alinan,
        "gonderilen_dosya": gonderilen_dosya, "alinan_dosya": alinan_dosya, "dosya_hatalari": dosya_hatasi}))
}
