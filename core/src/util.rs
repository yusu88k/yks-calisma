//! Kucuk yardimcilar: tarih, arguman okuma.
use anyhow::{anyhow, Result};
use chrono::{Datelike, Duration, Local, NaiveDate, Timelike};
use serde_json::Value;

pub fn simdi() -> String {
    Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

/// Gun baslangic saatinden once (or. 04:00) yapilan is bir onceki gune sayilir.
pub fn bugun(gun_bas_saat: u32) -> NaiveDate {
    let n = Local::now();
    let d = n.date_naive();
    if n.hour() < gun_bas_saat {
        d - Duration::days(1)
    } else {
        d
    }
}

pub fn ts(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

pub fn tarih(s: &str) -> Result<NaiveDate> {
    let s = s.get(0..10).unwrap_or(s);
    NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|_| anyhow!("gecersiz tarih: {s} (YYYY-AA-GG olmali)"))
}

pub fn gun_ekle(s: &str, g: i64) -> Result<String> {
    Ok(ts(tarih(s)? + Duration::days(g)))
}

pub fn gun_farki(a: &str, b: &str) -> Result<i64> {
    Ok((tarih(b)? - tarih(a)?).num_days())
}

/// Pazartesi=1 ... Pazar=7
pub fn haftanin_gunu(d: NaiveDate) -> u32 {
    d.weekday().number_from_monday()
}

pub fn hafta_basi(d: NaiveDate) -> NaiveDate {
    d - Duration::days((haftanin_gunu(d) - 1) as i64)
}

pub const GUN_ADLARI: [&str; 7] = ["Pazartesi", "Salı", "Çarşamba", "Perşembe", "Cuma", "Cumartesi", "Pazar"];
pub const AY_ADLARI: [&str; 12] = ["Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim", "Kasım", "Aralık"];

pub fn guzel_tarih(s: &str) -> String {
    match tarih(s) {
        Ok(d) => format!("{} {} {}", d.day(), AY_ADLARI[d.month0() as usize], GUN_ADLARI[d.weekday().num_days_from_monday() as usize]),
        Err(_) => s.to_string(),
    }
}

/// "23:40" -> dakika; gece yarisindan sonrasi (00:00-11:59) 24 saat eklenerek yatis karsilastirmasi icin.
pub fn saat_dk(s: &str) -> Option<i64> {
    let mut p = s.split(':');
    let h: i64 = p.next()?.trim().parse().ok()?;
    let m: i64 = p.next().unwrap_or("0").trim().parse().ok()?;
    Some(h * 60 + m)
}

pub fn yatis_dk(s: &str) -> Option<i64> {
    saat_dk(s).map(|d| if d < 12 * 60 { d + 24 * 60 } else { d })
}

pub fn dk_saat(d: i64) -> String {
    let d = d.rem_euclid(24 * 60);
    format!("{:02}:{:02}", d / 60, d % 60)
}

// ---- arguman okuyucular ----
pub fn s(v: &Value, k: &str) -> Option<String> {
    match v.get(k)? {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}
pub fn i(v: &Value, k: &str) -> Option<i64> {
    match v.get(k)? {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)),
        Value::String(s) => s.trim().parse().ok(),
        Value::Bool(b) => Some(*b as i64),
        _ => None,
    }
}
pub fn f(v: &Value, k: &str) -> Option<f64> {
    match v.get(k)? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().replace(',', ".").parse().ok(),
        _ => None,
    }
}
pub fn b(v: &Value, k: &str) -> Option<bool> {
    match v.get(k)? {
        Value::Bool(b) => Some(*b),
        Value::Number(n) => Some(n.as_i64().unwrap_or(0) != 0),
        Value::String(s) => Some(matches!(s.as_str(), "1" | "true" | "evet")),
        _ => None,
    }
}
pub fn rs(v: &Value, k: &str) -> Result<String> {
    s(v, k).ok_or_else(|| anyhow!("eksik alan: {k}"))
}
pub fn ri(v: &Value, k: &str) -> Result<i64> {
    i(v, k).ok_or_else(|| anyhow!("eksik alan: {k}"))
}

pub fn yuvarla(x: f64, basamak: i32) -> f64 {
    let c = 10f64.powi(basamak);
    (x * c).round() / c
}

/// Basit, bagimsiz rastgele sayi uretici (xorshift). Karma deneme karistirmasi icin yeterli.
pub struct Zar(u64);
impl Zar {
    pub fn yeni() -> Zar {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(42);
        Zar(t | 1)
    }
    pub fn sonraki(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    pub fn karistir<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = (self.sonraki() % (i as u64 + 1)) as usize;
            v.swap(i, j);
        }
    }
}
