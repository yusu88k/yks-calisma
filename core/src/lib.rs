//! yks_core: YKS calisma uygulamasinin cekirdegi.
//! Arayuz (Tauri), komut satiri (yks) ve yapay zeka ajanlari ayni `calistir(komut, veri)` fonksiyonunu kullanir.
pub mod api;
pub mod ayar;
pub mod db;
pub mod deneme;
pub mod diger;
pub mod esitle;
pub mod gun;
pub mod hata;
pub mod kaynak;
pub mod kitap;
pub mod rapor;
pub mod util;

pub use api::{baslat, baslat_bos, calistir, KOMUTLAR};
pub use db::Db;

#[cfg(test)]
mod testler;
