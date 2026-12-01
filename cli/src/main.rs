//! yks: komut satiri. Uygulamanin yaptigi her seyi (ayni veritabaniyla) buradan yapabilirsin.
//!
//!   yks komutlar                         tum komutlar
//!   yks bugun                            bugun ekrani (JSON)
//!   yks hata_guncelle id=3 etiket=D      anahtar=deger bicimi
//!   yks hatalar '{"filtre":{"ders":"Matematik"}}'
//!   yks rapor_haftalik                   markdown'i duz yazar
//!   echo {...} | yks plan_ice_al -       stdin'den JSON
//!   --veri <klasor>  baska veri klasoru,  --json  raporlari da JSON yaz,  --ham  tek satir JSON
use serde_json::{json, Map, Value};
use std::io::Read;
use yks_core::{baslat, baslat_bos, calistir, Db, KOMUTLAR};

fn deger(s: &str) -> Value {
    serde_json::from_str(s).unwrap_or_else(|_| Value::String(s.to_string()))
}

fn yardim() {
    println!("yks - YKS çalışma uygulaması komut satırı\n");
    println!("Kullanım: yks <komut> [JSON | anahtar=deger ... | -]\n");
    for (k, a, o) in KOMUTLAR {
        println!("  {k:<22} {a}\n  {:<22} örnek: {o}", "");
    }
    println!("\nSeçenekler: --veri <klasör>  --json  --ham");
    println!("Veri klasörü: {}", Db::varsayilan_dizin().display());
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut veri_dizini = None;
    let mut zorla_json = false;
    let mut ham = false;
    let mut telefon = false;
    let mut k = 0;
    while k < args.len() {
        match args[k].as_str() {
            "--veri" if k + 1 < args.len() => {
                veri_dizini = Some(std::path::PathBuf::from(args.remove(k + 1)));
                args.remove(k);
            }
            "--json" => { zorla_json = true; args.remove(k); }
            "--ham" => { ham = true; args.remove(k); }
            "--telefon" => { telefon = true; args.remove(k); }
            _ => k += 1,
        }
    }
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "yardim" | "help") {
        yardim();
        return;
    }
    let komut = args[0].replace('-', "_");
    // "yks rapor haftalik" -> rapor_haftalik
    let (komut, geri) = if komut == "rapor" && args.len() > 1 && !args[1].contains('=') && !args[1].starts_with('{') {
        (format!("rapor_{}", args[1]), &args[2..])
    } else {
        (komut, &args[1..])
    };
    let veri: Value = if geri.is_empty() {
        json!({})
    } else if geri.len() == 1 && geri[0] == "-" {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s).expect("stdin okunamadi");
        // plan_ice_al'a duz metin de verilebilir
        serde_json::from_str(&s).unwrap_or_else(|_| json!({"metin": s}))
    } else if geri.len() == 1 && geri[0].trim_start().starts_with('{') {
        serde_json::from_str(&geri[0]).unwrap_or_else(|e| {
            eprintln!("JSON hatalı: {e}");
            std::process::exit(2)
        })
    } else {
        let mut m = Map::new();
        for a in geri {
            match a.split_once('=') {
                Some((k, v)) => { m.insert(k.to_string(), deger(v)); }
                None => { m.insert("id".into(), deger(a)); }
            }
        }
        Value::Object(m)
    };
    let db = match Db::ac(veri_dizini) {
        Ok(d) => d,
        Err(e) => { eprintln!("veritabanı açılamadı: {e}"); std::process::exit(1) }
    };
    if let Err(e) = if telefon { baslat_bos(&db).map(|_| true) } else { baslat(&db) } {
        eprintln!("kurulum hatası: {e}");
        std::process::exit(1)
    }
    match calistir(&db, &komut, &veri) {
        Ok(sonuc) => {
            if !zorla_json && komut.starts_with("rapor_") {
                if let Some(md) = sonuc["markdown"].as_str() {
                    println!("{md}");
                    return;
                }
            }
            if !zorla_json && komut == "plan_sema" {
                println!("{}", sonuc["metin"].as_str().unwrap_or(""));
                return;
            }
            let s = if ham { serde_json::to_string(&sonuc) } else { serde_json::to_string_pretty(&sonuc) };
            println!("{}", s.unwrap_or_default());
        }
        Err(e) => {
            eprintln!("hata: {e}");
            std::process::exit(1)
        }
    }
}
