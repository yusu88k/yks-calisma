//! Tauri kabugu: arayuz tek bir `api` komutuyla cekirdege konusur.
//! PDF ve fotograflar `dosya_bayt` ile ikili (binary) IPC uzerinden gelir.
//! Masaustu: veri %APPDATA%\YKSApp (CLI ile ortak). Telefon: uygulamanin kendi veri klasoru.
use serde_json::Value;
use std::sync::Mutex;
use tauri::Manager;
use yks_core::{calistir, Db};

struct Durum(Mutex<Db>);

/// async: uzun islemler (esitleme, PDF kopyalama) arayuzu dondurmasin
#[tauri::command]
async fn api(durum: tauri::State<'_, Durum>, komut: String, veri: Option<Value>) -> Result<Value, String> {
    let db = durum.0.lock().map_err(|e| e.to_string())?;
    calistir(&db, &komut, &veri.unwrap_or(Value::Null)).map_err(|e| e.to_string())
}

/// Veri klasoru icindeki bir dosyayi (kitaplar/<uid>/kitap.pdf, fotolar/x.jpg) ham bayt olarak dondurur.
#[tauri::command]
async fn dosya_bayt(durum: tauri::State<'_, Durum>, yol: String) -> Result<tauri::ipc::Response, String> {
    let dizin = durum.0.lock().map_err(|e| e.to_string())?.dizin.clone();
    if yol.contains("..") {
        return Err("gecersiz yol".into());
    }
    let tam = dizin.join(&yol);
    let veri = std::fs::read(&tam).map_err(|e| format!("{}: {e}", tam.display()))?;
    Ok(tauri::ipc::Response::new(veri))
}

/// Arayuz hangi cihazda calistigini bilsin (telefonda esitleme istemcisi, PC'de sunucu)
#[tauri::command]
fn cihaz() -> &'static str {
    if cfg!(mobile) { "telefon" } else { "pc" }
}

fn veritabani(app: &tauri::App) -> Result<Db, Box<dyn std::error::Error>> {
    #[cfg(mobile)]
    {
        let dizin = app.path().app_data_dir()?.join("YKSApp");
        let db = Db::ac(Some(dizin))?;
        yks_core::baslat_bos(&db)?; // telefon tohum veri uretmez, her sey PC'den gelir
        Ok(db)
    }
    #[cfg(desktop)]
    {
        let _ = app;
        let db = Db::ac(None)?;
        yks_core::baslat(&db)?;
        // telefon her an baglanabilsin: esitleme sunucusu uygulama acikken hep acik (kalici kodla)
        let _ = calistir(&db, "esitleme_sunucu_baslat", &Value::Null);
        Ok(db)
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .invoke_handler(tauri::generate_handler![api, dosya_bayt, cihaz])
        .setup(|app| {
            let db = veritabani(app)?;
            app.manage(Durum(Mutex::new(db)));
            // Telefonda pencereyi tauri.android.conf.json olusturur. Masaustunde burada kurulur
            // (istege bagli hata ayiklama portu icin).
            #[cfg(desktop)]
            {
            let mut w = tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::default())
                .title("YKS Çalışma").inner_size(1280.0, 860.0).min_inner_size(380.0, 560.0);
            // Yapay zeka / test kontrolu: YKS_CDP_PORT verilirse WebView2 hata ayiklama portu acilir
            // (araclar/ui-kontrol.mjs). Normal kullanimda kapali.
            #[cfg(windows)]
            if let Ok(port) = std::env::var("YKS_CDP_PORT") {
                if port.chars().all(|c| c.is_ascii_digit()) && !port.is_empty() {
                    // ayri tarayici klasoru: acik olan normal uygulamayla motor paylasilmasin
                    w = w.data_directory(std::env::temp_dir().join(format!("yks-cdp-{port}")));
                    w = w.additional_browser_args(&format!(
                        "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --remote-debugging-port={port}"
                    ));
                }
            }
            w.build()?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("uygulama baslatilamadi");
}
