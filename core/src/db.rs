//! Veritabani katmani: SQLite baglantisi, sema, genel JSON yardimcilari.
use anyhow::{anyhow, bail, Result};
use rusqlite::types::{Value as SqlValue, ValueRef};
use rusqlite::{params_from_iter, Connection};
use serde_json::{Map, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub struct Db {
    pub conn: Connection,
    pub dizin: PathBuf,
    /// Esitleme sirasinda true: tetikleyiciler uid/degisti/silinen yazmaz (karsi tarafin degerleri korunur)
    pub esitleniyor: Arc<AtomicBool>,
}

/// Sema surumu. Yeni migration eklersen GOCLER listesine ekle (eskileri degistirme, kullanicinin verisi var).
const GOCLER_SABIT: &[&str] = &[
    // v1
    r#"
CREATE TABLE IF NOT EXISTS ayar(anahtar TEXT PRIMARY KEY, deger TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS kaynak(
  id INTEGER PRIMARY KEY, ad TEXT NOT NULL, ders TEXT NOT NULL DEFAULT '', tur TEXT NOT NULL DEFAULT 'VDK',
  birim_turu TEXT NOT NULL DEFAULT 'sayfa', toplam INTEGER NOT NULL DEFAULT 0, konum INTEGER NOT NULL DEFAULT 0,
  baslangic TEXT, hedef_tarih TEXT, aktif INTEGER NOT NULL DEFAULT 1, renk TEXT, kitap_id INTEGER,
  gunluk_hedef REAL, sira INTEGER NOT NULL DEFAULT 0, rol TEXT, notlar TEXT, olusturma TEXT);
CREATE TABLE IF NOT EXISTS ilerleme(
  id INTEGER PRIMARY KEY, kaynak_id INTEGER NOT NULL REFERENCES kaynak(id) ON DELETE CASCADE,
  tarih TEXT NOT NULL, miktar INTEGER NOT NULL, konum_sonra INTEGER, gorev_id INTEGER, notlar TEXT);
CREATE INDEX IF NOT EXISTS ix_ilerleme ON ilerleme(kaynak_id, tarih);
CREATE TABLE IF NOT EXISTS konu(
  id INTEGER PRIMARY KEY, kaynak_id INTEGER REFERENCES kaynak(id) ON DELETE CASCADE, ders TEXT, tema TEXT,
  ad TEXT NOT NULL, sira INTEGER NOT NULL DEFAULT 0, vdk INTEGER NOT NULL DEFAULT 0, soru INTEGER NOT NULL DEFAULT 0,
  tekrar INTEGER NOT NULL DEFAULT 0, son_tarih TEXT);
CREATE TABLE IF NOT EXISTS gun(tarih TEXT PRIMARY KEY, mod TEXT, minimum INTEGER NOT NULL DEFAULT 0, ozet TEXT, notlar TEXT, uretildi INTEGER NOT NULL DEFAULT 0);
CREATE TABLE IF NOT EXISTS sablon(
  id INTEGER PRIMARY KEY, baslik TEXT NOT NULL, kaynak_id INTEGER REFERENCES kaynak(id) ON DELETE SET NULL,
  hedef_miktar INTEGER, gunler TEXT NOT NULL DEFAULT '1234567', modlar TEXT NOT NULL DEFAULT 'normal,tatil',
  aktif INTEGER NOT NULL DEFAULT 1, sira INTEGER NOT NULL DEFAULT 0);
CREATE TABLE IF NOT EXISTS gorev(
  id INTEGER PRIMARY KEY, tarih TEXT NOT NULL, kaynak_id INTEGER REFERENCES kaynak(id) ON DELETE SET NULL,
  sablon_id INTEGER, baslik TEXT NOT NULL, miktar INTEGER, hedef_miktar INTEGER, tamam INTEGER NOT NULL DEFAULT 0,
  sira INTEGER NOT NULL DEFAULT 0, koken TEXT NOT NULL DEFAULT 'elle');
CREATE INDEX IF NOT EXISTS ix_gorev ON gorev(tarih);
CREATE TABLE IF NOT EXISTS kitap(
  id INTEGER PRIMARY KEY, ad TEXT NOT NULL, ders TEXT, yayin TEXT, tur TEXT NOT NULL DEFAULT 'soru bankası',
  pdf TEXT, sayfa_sayisi INTEGER, sayfa_ofset INTEGER NOT NULL DEFAULT 0, kaynak_id INTEGER, notlar TEXT, olusturma TEXT);
CREATE TABLE IF NOT EXISTS test(
  id INTEGER PRIMARY KEY, kitap_id INTEGER NOT NULL REFERENCES kitap(id) ON DELETE CASCADE, ad TEXT NOT NULL,
  ders TEXT, konu TEXT, sira INTEGER NOT NULL DEFAULT 0, sayfa_bas INTEGER, sayfa_bit INTEGER,
  sik_sayisi INTEGER NOT NULL DEFAULT 5, sure_dk INTEGER);
CREATE TABLE IF NOT EXISTS soru(
  id INTEGER PRIMARY KEY, test_id INTEGER NOT NULL REFERENCES test(id) ON DELETE CASCADE, no INTEGER NOT NULL,
  sayfa INTEGER, x REAL, y REAL, w REAL, h REAL, ekler TEXT, cevap TEXT, konu TEXT, tip TEXT, zorluk INTEGER,
  UNIQUE(test_id, no));
CREATE TABLE IF NOT EXISTS cozum(
  id INTEGER PRIMARY KEY, test_id INTEGER REFERENCES test(id) ON DELETE CASCADE, tarih TEXT NOT NULL, bas TEXT,
  sure_sn INTEGER, cevaplar TEXT NOT NULL DEFAULT '{}', sureler TEXT, dogru INTEGER, yanlis INTEGER, bos INTEGER,
  net REAL, deneme_id INTEGER, notlar TEXT);
CREATE TABLE IF NOT EXISTS hata(
  id INTEGER PRIMARY KEY, tarih TEXT NOT NULL, ders TEXT, konu TEXT, kaynak TEXT, kitap_id INTEGER, test_id INTEGER,
  soru_id INTEGER, sayfa INTEGER, soru_no INTEGER, secilen TEXT, dogru_cevap TEXT, etiket TEXT, neden TEXT,
  kaliplar TEXT NOT NULL DEFAULT '[]', foto TEXT, durum TEXT NOT NULL DEFAULT 'aktif', seviye INTEGER NOT NULL DEFAULT 0,
  sonraki_tekrar TEXT, cozum_id INTEGER, deneme_id INTEGER, notlar TEXT, yildiz INTEGER NOT NULL DEFAULT 0,
  sure_sn INTEGER, olusturma TEXT);
CREATE INDEX IF NOT EXISTS ix_hata_tekrar ON hata(durum, sonraki_tekrar);
CREATE TABLE IF NOT EXISTS hata_tekrar(
  id INTEGER PRIMARY KEY, hata_id INTEGER NOT NULL REFERENCES hata(id) ON DELETE CASCADE, tarih TEXT NOT NULL,
  sonuc INTEGER NOT NULL, secilen TEXT, baglam TEXT, sure_sn INTEGER);
CREATE TABLE IF NOT EXISTS kalip(id INTEGER PRIMARY KEY, ad TEXT NOT NULL UNIQUE, ornek TEXT, cozum TEXT, ders TEXT);
CREATE TABLE IF NOT EXISTS deneme(
  id INTEGER PRIMARY KEY, ad TEXT NOT NULL, tarih TEXT NOT NULL, yayin TEXT, tur TEXT NOT NULL DEFAULT 'TYT',
  ceza_orani REAL NOT NULL DEFAULT 4, kitap_id INTEGER, toplam_sure_dk INTEGER, notlar TEXT);
CREATE TABLE IF NOT EXISTS deneme_test(
  id INTEGER PRIMARY KEY, deneme_id INTEGER NOT NULL REFERENCES deneme(id) ON DELETE CASCADE, ders TEXT NOT NULL,
  soru_sayisi INTEGER, dogru INTEGER NOT NULL DEFAULT 0, yanlis INTEGER NOT NULL DEFAULT 0, bos INTEGER NOT NULL DEFAULT 0,
  isl_dogru INTEGER NOT NULL DEFAULT 0, isl_yanlis INTEGER NOT NULL DEFAULT 0, isl_bos INTEGER NOT NULL DEFAULT 0,
  net_elle REAL, sure_dk INTEGER, test_id INTEGER, sira INTEGER NOT NULL DEFAULT 0);
CREATE TABLE IF NOT EXISTS kart(
  id INTEGER PRIMARY KEY, ders TEXT, konu TEXT, tema TEXT, on_yuz TEXT NOT NULL, arka TEXT, neden TEXT, sik_hata TEXT,
  kutu INTEGER NOT NULL DEFAULT 1, sonraki TEXT, hata_id INTEGER, olusturma TEXT);
CREATE TABLE IF NOT EXISTS kart_tekrar(
  id INTEGER PRIMARY KEY, kart_id INTEGER NOT NULL REFERENCES kart(id) ON DELETE CASCADE, tarih TEXT NOT NULL,
  puan INTEGER NOT NULL, yazilan TEXT);
CREATE TABLE IF NOT EXISTS oturum(
  id INTEGER PRIMARY KEY, bas TEXT NOT NULL, bit TEXT, sure_dk REAL, tarih TEXT, kaynak_id INTEGER, ders TEXT,
  is_adi TEXT, telefon INTEGER, notlar TEXT, plan_dk INTEGER);
CREATE INDEX IF NOT EXISTS ix_oturum ON oturum(tarih);
CREATE TABLE IF NOT EXISTS uyku(tarih TEXT PRIMARY KEY, yatis TEXT, kalkis TEXT, sekerleme_dk INTEGER, notlar TEXT);
CREATE TABLE IF NOT EXISTS takvim(
  id INTEGER PRIMARY KEY, baslik TEXT NOT NULL, tur TEXT NOT NULL DEFAULT 'etkinlik', bas TEXT NOT NULL, bit TEXT,
  mod TEXT, renk TEXT, notlar TEXT, tamam INTEGER NOT NULL DEFAULT 0);
CREATE TABLE IF NOT EXISTS karma(
  id INTEGER PRIMARY KEY, ad TEXT, tarih TEXT, filtre TEXT, hata_ids TEXT NOT NULL DEFAULT '[]', sure_dk INTEGER,
  cevaplar TEXT, sonuc TEXT, bitti INTEGER NOT NULL DEFAULT 0);
CREATE TABLE IF NOT EXISTS ai_not(id INTEGER PRIMARY KEY, tarih TEXT NOT NULL, baslik TEXT, metin TEXT NOT NULL, kaynak TEXT);
"#,
];

/// Esitlenen (uid'li) tablolar, bagimlilik sirasiyla (ebeveyn once).
pub const ESITLENEN: &[&str] = &[
    "kaynak", "kitap", "test", "soru", "konu", "sablon", "gorev", "ilerleme", "deneme", "deneme_test", "cozum",
    "hata", "hata_tekrar", "kalip", "kart", "kart_tekrar", "oturum", "takvim", "karma", "ai_not", "soru_kaydi",
];

pub const ZAMAN_SQL: &str = "strftime('%Y-%m-%dT%H:%M:%f','now')";

/// v2: soru takibi tablosu + esitleme kolonlari (uid, degisti), tetikleyiciler, silinen kayit izi,
/// ilerleme ile Bugun maddesinin geriye donuk baglanmasi.
fn goc_v2() -> String {
    let z = ZAMAN_SQL;
    let mut s = String::from(
        "CREATE TABLE IF NOT EXISTS soru_kaydi(
  id INTEGER PRIMARY KEY, tarih TEXT NOT NULL, ders TEXT NOT NULL, konu TEXT, kaynak_id INTEGER REFERENCES kaynak(id) ON DELETE SET NULL,
  kaynak TEXT, soru INTEGER NOT NULL DEFAULT 0, dogru INTEGER NOT NULL DEFAULT 0, yanlis INTEGER NOT NULL DEFAULT 0, bos INTEGER NOT NULL DEFAULT 0,
  sure_dk REAL, notlar TEXT, olusturma TEXT);
CREATE INDEX IF NOT EXISTS ix_soru_kaydi ON soru_kaydi(ders, tarih);
CREATE TABLE IF NOT EXISTS silinen(id INTEGER PRIMARY KEY, tablo TEXT NOT NULL, anahtar TEXT NOT NULL, zaman TEXT NOT NULL);
CREATE INDEX IF NOT EXISTS ix_silinen ON silinen(zaman);
",
    );
    for t in ESITLENEN {
        s += &format!(
            "ALTER TABLE {t} ADD COLUMN uid TEXT;
ALTER TABLE {t} ADD COLUMN degisti TEXT;
UPDATE {t} SET uid=lower(hex(randomblob(16))), degisti={z};
CREATE UNIQUE INDEX IF NOT EXISTS ux_{t}_uid ON {t}(uid);
CREATE TRIGGER tr_{t}_ek AFTER INSERT ON {t} WHEN esitleniyor()=0 BEGIN
  UPDATE {t} SET uid=COALESCE(NEW.uid, lower(hex(randomblob(16)))), degisti={z} WHERE rowid=NEW.rowid; END;
CREATE TRIGGER tr_{t}_gn AFTER UPDATE ON {t} WHEN esitleniyor()=0 BEGIN
  UPDATE {t} SET degisti={z} WHERE rowid=NEW.rowid; END;
CREATE TRIGGER tr_{t}_sil AFTER DELETE ON {t} WHEN esitleniyor()=0 AND OLD.uid IS NOT NULL BEGIN
  INSERT INTO silinen(tablo, anahtar, zaman) VALUES('{t}', OLD.uid, {z}); END;
"
        );
    }
    for (t, k) in [("gun", "tarih"), ("uyku", "tarih"), ("ayar", "anahtar")] {
        s += &format!(
            "ALTER TABLE {t} ADD COLUMN degisti TEXT;
UPDATE {t} SET degisti={z};
CREATE TRIGGER tr_{t}_ek AFTER INSERT ON {t} WHEN esitleniyor()=0 BEGIN UPDATE {t} SET degisti={z} WHERE {k}=NEW.{k}; END;
CREATE TRIGGER tr_{t}_gn AFTER UPDATE ON {t} WHEN esitleniyor()=0 BEGIN UPDATE {t} SET degisti={z} WHERE {k}=NEW.{k}; END;
"
        );
    }
    // Bugun maddesine baglanmamis ilerlemeleri o gunun ayni kaynakli maddesine bagla (otomatik tik geriye donuk)
    s += "UPDATE gorev SET tamam=1, miktar=COALESCE(miktar,0)+(SELECT SUM(i.miktar) FROM ilerleme i WHERE i.gorev_id IS NULL AND i.tarih=gorev.tarih AND i.kaynak_id=gorev.kaynak_id)
  WHERE kaynak_id IS NOT NULL AND id=(SELECT MIN(g2.id) FROM gorev g2 WHERE g2.tarih=gorev.tarih AND g2.kaynak_id=gorev.kaynak_id)
  AND EXISTS(SELECT 1 FROM ilerleme i WHERE i.gorev_id IS NULL AND i.miktar>0 AND i.tarih=gorev.tarih AND i.kaynak_id=gorev.kaynak_id);
UPDATE ilerleme SET gorev_id=(SELECT MIN(g.id) FROM gorev g WHERE g.tarih=ilerleme.tarih AND g.kaynak_id=ilerleme.kaynak_id) WHERE gorev_id IS NULL AND miktar>0;
";
    s
}

fn gocler() -> Vec<String> {
    let mut v: Vec<String> = GOCLER_SABIT.iter().map(|x| x.to_string()).collect();
    v.push(goc_v2());
    v
}

/// Genel kaydet/sil komutlarina acik tablolar ve yazilabilir kolonlari.
pub const TABLOLAR: &[(&str, &[&str])] = &[
    ("kaynak", &["ad", "ders", "tur", "birim_turu", "toplam", "konum", "baslangic", "hedef_tarih", "aktif", "renk", "kitap_id", "gunluk_hedef", "sira", "rol", "notlar", "olusturma"]),
    ("ilerleme", &["kaynak_id", "tarih", "miktar", "konum_sonra", "gorev_id", "notlar"]),
    ("konu", &["kaynak_id", "ders", "tema", "ad", "sira", "vdk", "soru", "tekrar", "son_tarih"]),
    ("sablon", &["baslik", "kaynak_id", "hedef_miktar", "gunler", "modlar", "aktif", "sira"]),
    ("gorev", &["tarih", "kaynak_id", "sablon_id", "baslik", "miktar", "hedef_miktar", "tamam", "sira", "koken"]),
    ("kitap", &["ad", "ders", "yayin", "tur", "pdf", "sayfa_sayisi", "sayfa_ofset", "kaynak_id", "notlar", "olusturma"]),
    ("test", &["kitap_id", "ad", "ders", "konu", "sira", "sayfa_bas", "sayfa_bit", "sik_sayisi", "sure_dk"]),
    ("soru", &["test_id", "no", "sayfa", "x", "y", "w", "h", "ekler", "cevap", "konu", "tip", "zorluk"]),
    ("cozum", &["test_id", "tarih", "bas", "sure_sn", "cevaplar", "sureler", "dogru", "yanlis", "bos", "net", "deneme_id", "notlar"]),
    ("hata", &["tarih", "ders", "konu", "kaynak", "kitap_id", "test_id", "soru_id", "sayfa", "soru_no", "secilen", "dogru_cevap", "etiket", "neden", "kaliplar", "foto", "durum", "seviye", "sonraki_tekrar", "cozum_id", "deneme_id", "notlar", "yildiz", "sure_sn", "olusturma"]),
    ("hata_tekrar", &["hata_id", "tarih", "sonuc", "secilen", "baglam", "sure_sn"]),
    ("kalip", &["ad", "ornek", "cozum", "ders"]),
    ("deneme", &["ad", "tarih", "yayin", "tur", "ceza_orani", "kitap_id", "toplam_sure_dk", "notlar"]),
    ("deneme_test", &["deneme_id", "ders", "soru_sayisi", "dogru", "yanlis", "bos", "isl_dogru", "isl_yanlis", "isl_bos", "net_elle", "sure_dk", "test_id", "sira"]),
    ("kart", &["ders", "konu", "tema", "on_yuz", "arka", "neden", "sik_hata", "kutu", "sonraki", "hata_id", "olusturma"]),
    ("kart_tekrar", &["kart_id", "tarih", "puan", "yazilan"]),
    ("oturum", &["bas", "bit", "sure_dk", "tarih", "kaynak_id", "ders", "is_adi", "telefon", "notlar", "plan_dk"]),
    ("takvim", &["baslik", "tur", "bas", "bit", "mod", "renk", "notlar", "tamam"]),
    ("karma", &["ad", "tarih", "filtre", "hata_ids", "sure_dk", "cevaplar", "sonuc", "bitti"]),
    ("ai_not", &["tarih", "baslik", "metin", "kaynak"]),
    ("soru_kaydi", &["tarih", "ders", "konu", "kaynak_id", "kaynak", "soru", "dogru", "yanlis", "bos", "sure_dk", "notlar", "olusturma"]),
];

/// Tarih anahtarli tablolar (id yerine tarih birincil anahtar).
pub const TARIHLI: &[(&str, &[&str])] = &[
    ("gun", &["mod", "minimum", "ozet", "notlar", "uretildi"]),
    ("uyku", &["yatis", "kalkis", "sekerleme_dk", "notlar"]),
];

/// Bu kolonlardaki metin JSON olarak cozulur.
const JSON_KOLONLAR: &[&str] = &["kaliplar", "cevaplar", "sureler", "filtre", "hata_ids", "sonuc", "ekler", "deger"];

pub fn kolonlar(tablo: &str) -> Option<&'static [&'static str]> {
    TABLOLAR.iter().find(|(t, _)| *t == tablo).map(|(_, c)| *c)
}

pub fn json_to_sql(v: &Value) -> SqlValue {
    match v {
        Value::Null => SqlValue::Null,
        Value::Bool(b) => SqlValue::Integer(*b as i64),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                SqlValue::Integer(i)
            } else {
                SqlValue::Real(n.as_f64().unwrap_or(0.0))
            }
        }
        Value::String(s) => SqlValue::Text(s.clone()),
        other => SqlValue::Text(other.to_string()),
    }
}

impl Db {
    /// Varsayilan veri dizini: YKS_VERI ortam degiskeni, yoksa %APPDATA%\YKSApp
    pub fn varsayilan_dizin() -> PathBuf {
        if let Ok(d) = std::env::var("YKS_VERI") {
            if !d.trim().is_empty() {
                return PathBuf::from(d);
            }
        }
        if let Ok(a) = std::env::var("APPDATA") {
            return PathBuf::from(a).join("YKSApp");
        }
        let ev = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        PathBuf::from(ev).join(".yksapp")
    }

    pub fn ac(dizin: Option<PathBuf>) -> Result<Db> {
        let dizin = dizin.unwrap_or_else(Db::varsayilan_dizin);
        for alt in ["", "kitaplar", "fotolar", "yedekler", "raporlar"] {
            std::fs::create_dir_all(dizin.join(alt))?;
        }
        let conn = Connection::open(dizin.join("yks.db"))?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
        let esitleniyor = Arc::new(AtomicBool::new(false));
        let bayrak = esitleniyor.clone();
        conn.create_scalar_function("esitleniyor", 0, rusqlite::functions::FunctionFlags::SQLITE_UTF8, move |_| {
            Ok(bayrak.load(Ordering::SeqCst) as i64)
        })?;
        let db = Db { conn, dizin, esitleniyor };
        db.goc()?;
        Ok(db)
    }

    fn goc(&self) -> Result<()> {
        let surum: i64 = self.conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        for (i, sql) in gocler().iter().enumerate() {
            let hedef = (i + 1) as i64;
            if surum < hedef {
                self.conn.execute_batch(&format!("BEGIN; {sql} PRAGMA user_version={hedef}; COMMIT;"))?;
            }
        }
        Ok(())
    }

    pub fn sorgu(&self, sql: &str, p: &[SqlValue]) -> Result<Vec<Value>> {
        let mut st = self.conn.prepare(sql)?;
        let adlar: Vec<String> = st.column_names().iter().map(|s| s.to_string()).collect();
        let mut rows = st.query(params_from_iter(p.iter()))?;
        let mut out = Vec::new();
        while let Some(r) = rows.next()? {
            let mut m = Map::new();
            for (i, ad) in adlar.iter().enumerate() {
                let v = match r.get_ref(i)? {
                    ValueRef::Null => Value::Null,
                    ValueRef::Integer(n) => Value::from(n),
                    ValueRef::Real(f) => Value::from(f),
                    ValueRef::Text(t) => {
                        let s = String::from_utf8_lossy(t).to_string();
                        if JSON_KOLONLAR.contains(&ad.as_str()) {
                            serde_json::from_str(&s).unwrap_or(Value::String(s))
                        } else {
                            Value::String(s)
                        }
                    }
                    ValueRef::Blob(_) => Value::Null,
                };
                m.insert(ad.clone(), v);
            }
            out.push(Value::Object(m));
        }
        Ok(out)
    }

    pub fn tek(&self, sql: &str, p: &[SqlValue]) -> Result<Option<Value>> {
        Ok(self.sorgu(sql, p)?.into_iter().next())
    }

    pub fn sayi(&self, sql: &str, p: &[SqlValue]) -> Result<f64> {
        let v: Option<f64> = self.conn.query_row(sql, params_from_iter(p.iter()), |r| r.get(0))?;
        Ok(v.unwrap_or(0.0))
    }

    pub fn calis(&self, sql: &str, p: &[SqlValue]) -> Result<usize> {
        Ok(self.conn.execute(sql, params_from_iter(p.iter()))?)
    }

    pub fn getir(&self, tablo: &str, id: i64) -> Result<Value> {
        kolonlar(tablo).ok_or_else(|| anyhow!("bilinmeyen tablo: {tablo}"))?;
        self.tek(&format!("SELECT * FROM {tablo} WHERE id=?"), &[SqlValue::Integer(id)])?
            .ok_or_else(|| anyhow!("{tablo} #{id} bulunamadi"))
    }

    /// veri.id varsa UPDATE, yoksa INSERT. Sadece izinli kolonlar yazilir. id dondurur.
    pub fn kaydet(&self, tablo: &str, veri: &Value) -> Result<i64> {
        let izin = kolonlar(tablo).ok_or_else(|| anyhow!("bilinmeyen tablo: {tablo}"))?;
        let obj = veri.as_object().ok_or_else(|| anyhow!("veri nesne olmali"))?;
        let mut adlar = Vec::new();
        let mut degerler = Vec::new();
        for (k, v) in obj {
            if izin.contains(&k.as_str()) {
                adlar.push(k.clone());
                degerler.push(json_to_sql(v));
            }
        }
        let id = obj.get("id").and_then(|v| v.as_i64()).filter(|i| *i > 0);
        match id {
            Some(id) => {
                if !adlar.is_empty() {
                    let set: Vec<String> = adlar.iter().map(|a| format!("{a}=?")).collect();
                    degerler.push(SqlValue::Integer(id));
                    let n = self.calis(&format!("UPDATE {tablo} SET {} WHERE id=?", set.join(",")), &degerler)?;
                    if n == 0 {
                        bail!("{tablo} #{id} bulunamadi");
                    }
                }
                Ok(id)
            }
            None => {
                if adlar.is_empty() {
                    bail!("kaydedilecek alan yok");
                }
                let soru: Vec<&str> = adlar.iter().map(|_| "?").collect();
                self.calis(
                    &format!("INSERT INTO {tablo}({}) VALUES({})", adlar.join(","), soru.join(",")),
                    &degerler,
                )?;
                Ok(self.conn.last_insert_rowid())
            }
        }
    }

    /// Tarih anahtarli tablolara (gun, uyku) upsert.
    pub fn tarihli_kaydet(&self, tablo: &str, tarih: &str, veri: &Value) -> Result<()> {
        let izin = TARIHLI
            .iter()
            .find(|(t, _)| *t == tablo)
            .map(|(_, c)| *c)
            .ok_or_else(|| anyhow!("bilinmeyen tablo: {tablo}"))?;
        self.calis(&format!("INSERT OR IGNORE INTO {tablo}(tarih) VALUES(?)"), &[SqlValue::Text(tarih.into())])?;
        if let Some(obj) = veri.as_object() {
            for (k, v) in obj {
                if izin.contains(&k.as_str()) {
                    self.calis(
                        &format!("UPDATE {tablo} SET {k}=? WHERE tarih=?"),
                        &[json_to_sql(v), SqlValue::Text(tarih.into())],
                    )?;
                }
            }
        }
        Ok(())
    }

    pub fn sil(&self, tablo: &str, id: i64) -> Result<usize> {
        kolonlar(tablo).ok_or_else(|| anyhow!("bilinmeyen tablo: {tablo}"))?;
        self.calis(&format!("DELETE FROM {tablo} WHERE id=?"), &[SqlValue::Integer(id)])
    }

    pub fn esitleme_modu(&self, acik: bool) {
        self.esitleniyor.store(acik, Ordering::SeqCst);
    }

    pub fn tum_tablolar() -> Vec<&'static str> {
        let mut v: Vec<&str> = vec!["ayar"];
        v.extend(TARIHLI.iter().map(|(t, _)| *t));
        v.extend(TABLOLAR.iter().map(|(t, _)| *t));
        v
    }
}

pub fn t(s: impl Into<String>) -> SqlValue {
    SqlValue::Text(s.into())
}
pub fn n(i: i64) -> SqlValue {
    SqlValue::Integer(i)
}
