//! Uctan uca testler: `cargo test -p yks_core`
use crate::ayar::bugun_str;
use crate::db::{n, t, Db};
use crate::util::gun_ekle;
use crate::{baslat, calistir};
use serde_json::{json, Value};

fn gecici_db(ad: &str) -> Db {
    let d = std::env::temp_dir().join(format!("yks_test_{ad}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let db = Db::ac(Some(d)).unwrap();
    baslat(&db).unwrap();
    db
}

fn c(db: &Db, k: &str, v: Value) -> Value {
    calistir(db, k, &v).unwrap_or_else(|e| panic!("{k} hata: {e}"))
}

#[test]
fn ilk_kurulum_ve_bugun() {
    let db = gecici_db("bugun");
    assert!(!baslat(&db).unwrap(), "ikinci kurulum calismamali");
    let b = c(&db, "bugun", json!({}));
    let gorevler = b["gorevler"].as_array().unwrap();
    assert_eq!(gorevler.len(), 4, "sablondan 4 gorev uretilmeli");
    // ikinci cagri tekrar uretmemeli
    let b2 = c(&db, "bugun", json!({}));
    assert_eq!(b2["gorevler"].as_array().unwrap().len(), 4);
    assert_eq!(b["zincir"]["zincir"], 0);
    // Fizik gorevini 5 sayfa ile tikle
    let fizik = gorevler.iter().find(|g| g["baslik"].as_str().unwrap().starts_with("Fizik")).unwrap();
    let kid = fizik["kaynak_id"].as_i64().unwrap();
    let r = c(&db, "gorev_tik", json!({"id": fizik["id"], "miktar": 5}));
    assert_eq!(r["tamam"], true);
    assert_eq!(r["zincir"]["zincir"], 1);
    assert_eq!(db.getir("kaynak", kid).unwrap()["konum"], 5);
    // geri al -> konum 0
    c(&db, "gorev_tik", json!({"id": fizik["id"]}));
    assert_eq!(db.getir("kaynak", kid).unwrap()["konum"], 0);
    // sinav modunda sadece paragraf uretilir (yarin icin)
    let yarin = gun_ekle(&bugun_str(&db), 1).unwrap();
    c(&db, "gun_mod", json!({"tarih": yarin, "mod": "sinav"}));
    let y = c(&db, "bugun", json!({"tarih": yarin}));
    assert_eq!(y["gorevler"].as_array().unwrap().len(), 1);
}

#[test]
fn zincir_iki_bos_gunde_kopar() {
    let db = gecici_db("zincir");
    let bugun = bugun_str(&db);
    let g = |k: i64| gun_ekle(&bugun, -k).unwrap();
    for k in [1, 2, 4, 5, 6] {
        db.calis("INSERT INTO gorev(tarih, baslik, tamam) VALUES(?, 'x', 1)", &[t(g(k))]).unwrap();
    }
    // 3 gun once tek bos gun: tolere edilir -> 1,2,4,5,6 = 5
    assert_eq!(c(&db, "zincir", json!({}))["zincir"], 5);
    // 7 ve 8 bos, 9 dolu -> 9 sayilmaz
    db.calis("INSERT INTO gorev(tarih, baslik, tamam) VALUES(?, 'x', 1)", &[t(g(9))]).unwrap();
    assert_eq!(c(&db, "zincir", json!({}))["zincir"], 5);
    // hasta gunu notr: 3 gun onceyi hasta yap, 7 ve 8'i doldur -> 1..9 hepsi
    db.calis("INSERT INTO gun(tarih, mod) VALUES(?, 'hasta')", &[t(g(3))]).unwrap();
    for k in [7, 8] {
        db.calis("INSERT INTO gorev(tarih, baslik, tamam) VALUES(?, 'x', 1)", &[t(g(k))]).unwrap();
    }
    assert_eq!(c(&db, "zincir", json!({}))["zincir"], 8);
}

fn ornek_kitap(db: &Db) -> (i64, i64) {
    let paket = json!({"kitap": {"ad": "Deneme Kitabı", "ders": "Matematik", "yayin": "Test"},
        "testler": [{"ad": "Test 1", "konu": "Fonksiyonlar", "sorular": [
            {"no": 1, "sayfa": 1, "x": 0.05, "y": 0.1, "w": 0.4, "h": 0.2, "cevap": "A"},
            {"no": 2, "sayfa": 1, "x": 0.05, "y": 0.3, "w": 0.4, "h": 0.2, "cevap": "B"},
            {"no": 3, "sayfa": 1, "x": 0.55, "y": 0.1, "w": 0.4, "h": 0.2, "cevap": "C", "konu": "Bileşke"},
            {"no": 4, "sayfa": 1, "x": 0.55, "y": 0.3, "w": 0.4, "h": 0.2}
        ]}]});
    let r = c(db, "kitap_paketi_ice_al", json!({"paket": paket}));
    let kid = r["kitap_id"].as_i64().unwrap();
    let tid = db.tek("SELECT id FROM test WHERE kitap_id=?", &[n(kid)]).unwrap().unwrap()["id"].as_i64().unwrap();
    (kid, tid)
}

#[test]
fn optik_puanlama_ve_hata_dongusu() {
    let db = gecici_db("optik");
    let (kid, tid) = ornek_kitap(&db);
    // anahtarsiz 4. soruya anahtar ekle
    c(&db, "cevap_anahtari_gir", json!({"test_id": tid, "anahtar": "D", "ilk_no": 4}));
    let r = c(&db, "cozum_kaydet", json!({"test_id": tid, "cevaplar": {"1": "A", "2": "C", "3": "", "4": "D"}}));
    assert_eq!(r["dogru"], 2);
    assert_eq!(r["yanlis"], 1);
    assert_eq!(r["bos"], 1);
    assert_eq!(r["net"], 1.75);
    let yanlis = r["yanlislar"].as_array().unwrap();
    assert_eq!(yanlis.len(), 1, "bos hata varsayilan olarak kaydedilmez");
    let hid = yanlis[0]["hata_id"].as_i64().unwrap();
    let h = c(&db, "hata_detay", json!({"id": hid}));
    assert_eq!(h["dogru_cevap"], "B");
    assert_eq!(h["secilen"], "C");
    assert_eq!(h["kitap_id"], kid);
    assert!(h["w"].as_f64().is_some(), "kirpma kutusu join ile gelmeli");
    // etiket D -> ilk tekrar 2 gun sonra
    c(&db, "hata_guncelle", json!({"id": hid, "etiket": "d", "kaliplar": ["Soru kökünü kaçırma"]}));
    let h = db.getir("hata", hid).unwrap();
    assert_eq!(h["etiket"], "D");
    assert_eq!(h["sonraki_tekrar"], gun_ekle(h["tarih"].as_str().unwrap(), 2).unwrap());
    // ayni testi tekrar coz: 2. soru yine yanlis -> yeni hata acilmaz, seviye sifir
    let r2 = c(&db, "cozum_kaydet", json!({"test_id": tid, "cevaplar": {"1": "A", "2": "D", "3": "C", "4": "D"}}));
    assert_eq!(r2["yanlislar"][0]["hata_id"], hid);
    assert_eq!(db.sayi("SELECT COUNT(*) FROM hata", &[]).unwrap(), 1.0);
    // D araliklari [2,7,21,42] -> 4 basarili tekrar kapatir
    for k in 0..4 {
        let s = c(&db, "hata_tekrar_sonuc", json!({"id": hid, "sonuc": true}));
        assert_eq!(s["durum"], if k == 3 { "kapandi" } else { "aktif" });
    }
    let a = c(&db, "hata_analiz", json!({}));
    assert_eq!(a["kapanan"], 1.0);
    assert_eq!(a["kaliplar"][0]["kalip"], "Soru kökünü kaçırma");
}

#[test]
fn karma_deneme() {
    let db = gecici_db("karma");
    let (_, tid) = ornek_kitap(&db);
    c(&db, "cozum_kaydet", json!({"test_id": tid, "cevaplar": {"1": "B", "2": "C", "3": "D"}}));
    let k = c(&db, "karma_olustur", json!({"adet": 10}));
    assert_eq!(k["adet"], 3);
    let d = c(&db, "karma_detay", json!({"id": k["id"]}));
    let ids: Vec<i64> = d["hatalar"].as_array().unwrap().iter().map(|h| h["id"].as_i64().unwrap()).collect();
    let mut cev = serde_json::Map::new();
    for hid in &ids {
        let h = db.getir("hata", *hid).unwrap();
        cev.insert(hid.to_string(), h["dogru_cevap"].clone());
    }
    cev.insert(ids[0].to_string(), json!("E"));
    let s = c(&db, "karma_bitir", json!({"id": k["id"], "cevaplar": cev}));
    assert_eq!(s["dogru"], 2);
    assert_eq!(s["yanlis"], 1);
    assert!(calistir(&db, "karma_bitir", &json!({"id": k["id"]})).is_err(), "iki kez bitirilemez");
}

#[test]
fn deneme_puan_rapor_plan_yedek() {
    let db = gecici_db("deneme");
    let d = c(&db, "deneme_kaydet", json!({"ad": "Hız ve Renk 1", "tur": "TYT", "testler": [
        {"ders": "Türkçe", "soru_sayisi": 40, "dogru": 30, "yanlis": 8, "sure_dk": 50},
        {"ders": "Matematik", "soru_sayisi": 40, "dogru": 20, "yanlis": 4, "isl_dogru": 1, "isl_yanlis": 2, "sure_dk": 70}]}));
    assert_eq!(d["testler"][0]["net"], 28.0);
    assert_eq!(d["testler"][0]["bos"], 2);
    assert_eq!(d["testler"][0]["sure"]["durum"], "asildi");
    assert_eq!(d["testler"][1]["sure"]["durum"], "az");
    assert_eq!(d["testler"][1]["temiz_net"], 18.5);
    // kurulumdaki Cap denemesi: Mat 12D 17Y = 7.75, Turkce elle 26.5
    let cap = c(&db, "denemeler", json!({"tur": "TYT"}));
    let cap = cap.as_array().unwrap().iter().find(|x| x["ad"].as_str().unwrap().starts_with("Çap")).unwrap().clone();
    assert_eq!(cap["testler"][2]["net"], 7.75);
    assert_eq!(cap["toplam_net"], 52.25);

    let p = c(&db, "puan_hesapla", json!({"netler": {"tyt_turkce": 30}, "obp": 470}));
    assert_eq!(p["ham_say"], 172.47);
    assert_eq!(p["obp_katki"], 56.4);

    let r = c(&db, "rapor_haftalik", json!({}));
    assert!(r["markdown"].as_str().unwrap().contains("Haftalık rapor"));
    let r = c(&db, "rapor_genel", json!({}));
    assert!(r["markdown"].as_str().unwrap().contains("Aktif kaynaklar"));
    c(&db, "rapor_deneme", json!({"id": d["id"]}));

    let cevap = "Analiz şöyle... \n```json\n{\"yks_plan\":1,\"notlar\":[{\"baslik\":\"Dikkat\",\"metin\":\"Kökü oku {önemli}\"}],\"gorevler\":[{\"baslik\":\"20 fonksiyon sorusu\",\"kaynak\":\"Mikro\"}],\"kartlar\":[{\"ders\":\"Matematik\",\"on_yuz\":\"f(g(x))?\",\"arka\":\"içten dışa\"}],\"kaynak_hedefleri\":[{\"kaynak\":\"Altuğ\",\"hedef_tarih\":\"2027-01-10\"}],\"hata_guncelle\":[{\"id\":999}]}\n```\nkolay gelsin";
    let on = c(&db, "plan_ice_al", json!({"metin": cevap, "onizleme": true}));
    assert_eq!(on["uygulandi"], false);
    assert_eq!(db.sayi("SELECT COUNT(*) FROM ai_not", &[]).unwrap(), 0.0);
    let pl = c(&db, "plan_ice_al", json!({"metin": cevap}));
    assert_eq!(pl["ozet"]["gorevler"], 1);
    assert_eq!(pl["ozet"]["kaynak_hedefleri"], 1);
    assert_eq!(pl["uyarilar"].as_array().unwrap().len(), 1);
    let g = db.tek("SELECT g.*, k.ad AS kad FROM gorev g JOIN kaynak k ON k.id=g.kaynak_id WHERE g.koken='plan'", &[]).unwrap().unwrap();
    assert_eq!(g["kad"], "Mikro Orijinal MÖF");

    // yedek -> sil -> geri yukle
    let y = c(&db, "yedek_al", json!({}));
    let once = db.sayi("SELECT COUNT(*) FROM kart", &[]).unwrap();
    db.calis("DELETE FROM kart", &[]).unwrap();
    c(&db, "yedek_yukle", json!({"yol": y["json"]}));
    assert_eq!(db.sayi("SELECT COUNT(*) FROM kart", &[]).unwrap(), once);
    assert!(calistir(&db, "sql_oku", &json!({"sql": "DELETE FROM kart"})).is_err());
    assert_eq!(c(&db, "sql_oku", json!({"sql": "SELECT COUNT(*) AS n FROM kart"}))[0]["n"], once);
}

#[test]
fn kart_odak_uyku() {
    let db = gecici_db("kart");
    let k = c(&db, "kartlar_bugun", json!({}));
    let id = k[0]["id"].clone();
    let r = c(&db, "kart_puanla", json!({"id": id, "puan": 2}));
    assert_eq!(r["kutu"], 2);
    let r = c(&db, "kart_puanla", json!({"id": id, "puan": 0}));
    assert_eq!(r["kutu"], 1);
    let o = c(&db, "oturum_bas", json!({"kaynak_id": 1, "telefon": true}));
    assert!(o["bit"].is_null());
    let o = c(&db, "oturum_bitir", json!({"sure_dk": 45, "miktar": 2}));
    assert_eq!(o["sure_dk"], 45.0);
    assert_eq!(db.getir("kaynak", 1).unwrap()["konum"], 2);
    let u = c(&db, "uyku_kaydet", json!({"tarih": bugun_str(&db), "yatis": "01:10", "kalkis": "07:00"}));
    assert_eq!(u["bant_disi"].as_array().unwrap().len(), 1);
    assert!(c(&db, "komutlar", json!({})).as_array().unwrap().len() > 60);
}

#[test]
fn otomatik_tik_ve_soru_kaydi() {
    let db = gecici_db("otik");
    let b = c(&db, "bugun", json!({}));
    let par = b["gorevler"].as_array().unwrap().iter().find(|g| g["baslik"].as_str().unwrap().starts_with("Paragraf")).unwrap().clone();
    let kid = par["kaynak_id"].as_i64().unwrap();
    let konum0 = db.getir("kaynak", kid).unwrap()["konum"].as_i64().unwrap();
    // paragraf fasikulu: 30 soru 28D 2Y, kaynaga +1 -> Bugun maddesi otomatik tiklenir
    let r = c(&db, "soru_kaydi_ekle", json!({"ders": "Paragraf", "kaynak_id": kid, "soru": 30, "dogru": 28, "yanlis": 2, "sure_dk": 35, "ilerleme": true}));
    assert_eq!(r["ilerleme"]["otomatik_tik"], par["id"]);
    let g = db.getir("gorev", par["id"].as_i64().unwrap()).unwrap();
    assert_eq!(g["tamam"], 1);
    assert_eq!(db.getir("kaynak", kid).unwrap()["konum"].as_i64().unwrap(), konum0 + 1);
    // tik kaldirilinca ilerleme geri alinir
    c(&db, "gorev_tik", json!({"id": par["id"]}));
    assert_eq!(db.getir("kaynak", kid).unwrap()["konum"].as_i64().unwrap(), konum0);
    let oz = c(&db, "soru_kaydi_ozet", json!({}));
    assert_eq!(oz["hafta"][0]["ders"], "Paragraf");
    assert_eq!(oz["hafta"][0]["yuzde"], 93.3);
    assert_eq!(oz["hafta"][0]["net"], 27.5);
    assert_eq!(oz["hafta"][0]["soru_basi_sn"], 70.0);
    assert_eq!(c(&db, "zincir", json!({}))["bugun_dolu"], true);
}

fn gonder(kaynak: &Db, hedef: &Db, son: &str) -> String {
    let p = crate::esitle::degisenler(kaynak, son).unwrap();
    crate::esitle::uygula(hedef, &p, 0).unwrap();
    p["zaman"].as_str().unwrap().to_string()
}

#[test]
fn esitleme_iki_yonlu() {
    let pc = gecici_db("es_pc");
    let tel = {
        let d = std::env::temp_dir().join(format!("yks_test_es_tel_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let db = Db::ac(Some(d)).unwrap();
        crate::baslat_bos(&db).unwrap();
        db
    };
    let (_, tid) = ornek_kitap(&pc);
    c(&pc, "bugun", json!({}));
    // ilk esitleme: telefon her seyi alir
    let s_pc = gonder(&pc, &tel, "0");
    for tb in ["kaynak", "kitap", "test", "soru", "kart", "kalip", "takvim", "gorev", "deneme_test"] {
        let say = |d: &Db| d.sayi(&format!("SELECT COUNT(*) FROM {tb}"), &[]).unwrap();
        assert_eq!(say(&pc), say(&tel), "{tb} sayisi");
    }
    let s_tel = crate::esitle::simdi_utc(&tel).unwrap();
    // ikisi de bugunun gorevlerini kendi uretir: cift olmamali
    c(&tel, "bugun", json!({}));
    // telefonda: test coz (hata olusur), gorev tikle, soru kaydi
    let tel_tid = tel.tek("SELECT t.id FROM test t WHERE t.uid=(SELECT uid FROM test WHERE id=?)", &[]).ok().flatten();
    let _ = tel_tid;
    let tel_test = tel.sayi("SELECT id FROM test LIMIT 1", &[]).unwrap() as i64;
    let r = c(&tel, "cozum_kaydet", json!({"test_id": tel_test, "cevaplar": {"1": "B", "2": "B", "3": "C"}}));
    let hid = r["yanlislar"][0]["hata_id"].as_i64().unwrap();
    c(&tel, "hata_guncelle", json!({"id": hid, "etiket": "D", "neden": "telefondan"}));
    let g = tel.tek("SELECT id FROM gorev WHERE sablon_id IS NOT NULL LIMIT 1", &[]).unwrap().unwrap();
    c(&tel, "gorev_tik", json!({"id": g["id"]}));
    // PC'de ayni anda: takvim ekle, bir karti sil
    c(&pc, "kaydet", json!({"tablo": "takvim", "veri": {"baslik": "Okul sınavı", "tur": "sinav_haftasi", "bas": "2026-12-07", "mod": "sinav"}}));
    let kart = pc.sayi("SELECT MIN(id) FROM kart", &[]).unwrap() as i64;
    c(&pc, "sil", json!({"tablo": "kart", "id": kart}));
    // esitle: telefon -> PC, PC -> telefon
    gonder(&tel, &pc, &s_tel);
    gonder(&pc, &tel, &s_pc);
    // PC'de hata var ve dogru soruya/kitaba bagli
    let h = pc.tek("SELECT h.*, s.no AS sno, t.id AS ptest FROM hata h JOIN soru s ON s.id=h.soru_id JOIN test t ON t.id=h.test_id", &[]).unwrap().unwrap();
    assert_eq!(h["etiket"], "D");
    assert_eq!(h["neden"], "telefondan");
    assert_eq!(h["sno"], 1);
    assert_eq!(h["ptest"], tid);
    // gorevler cift degil, tik PC'ye gecti
    let bugun = bugun_str(&pc);
    assert_eq!(pc.sayi("SELECT COUNT(*) FROM gorev WHERE tarih=?", &[t(&bugun)]).unwrap(), 4.0);
    assert_eq!(tel.sayi("SELECT COUNT(*) FROM gorev WHERE tarih=?", &[t(&bugun)]).unwrap(), 4.0);
    assert_eq!(pc.sayi("SELECT SUM(tamam) FROM gorev WHERE tarih=?", &[t(&bugun)]).unwrap(), 1.0);
    // takvim telefona geldi, silinen kart telefondan da gitti
    assert_eq!(tel.sayi("SELECT COUNT(*) FROM takvim WHERE baslik='Okul sınavı'", &[]).unwrap(), 1.0);
    assert_eq!(tel.sayi("SELECT COUNT(*) FROM kart", &[]).unwrap(), pc.sayi("SELECT COUNT(*) FROM kart", &[]).unwrap());
    // ayni satir iki tarafta degisirse son yazan kazanir
    let ph = pc.sayi("SELECT id FROM hata LIMIT 1", &[]).unwrap() as i64;
    let s2 = crate::esitle::simdi_utc(&pc).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(15));
    c(&tel, "hata_guncelle", json!({"id": hid, "neden": "eski"}));
    std::thread::sleep(std::time::Duration::from_millis(15));
    c(&pc, "hata_guncelle", json!({"id": ph, "neden": "yeni"}));
    gonder(&tel, &pc, &s2);
    gonder(&pc, &tel, &s2);
    assert_eq!(pc.getir("hata", ph).unwrap()["neden"], "yeni");
    assert_eq!(tel.getir("hata", hid).unwrap()["neden"], "yeni");
}

#[test]
fn esitleme_http() {
    let pc = gecici_db("http_pc");
    let tel = {
        let d = std::env::temp_dir().join(format!("yks_test_http_tel_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let db = Db::ac(Some(d)).unwrap();
        crate::baslat_bos(&db).unwrap();
        db
    };
    // PC'de bir fotografli hata: dosya da telefona gitmeli
    std::fs::write(pc.dizin.join("fotolar").join("deneme.jpg"), b"jpegverisi").unwrap();
    c(&pc, "hata_ekle", json!({"ders": "Matematik", "foto": "fotolar/deneme.jpg", "secilen": "A", "dogru_cevap": "C"}));
    let s = c(&pc, "esitleme_sunucu_baslat", json!({"port": 47991}));
    let kod = s["kod"].as_str().unwrap().to_string();
    assert!(calistir(&tel, "esitle", &json!({"adres": "127.0.0.1:47991", "kod": "000000x"})).is_err(), "yanlis kod reddedilmeli");
    let r = c(&tel, "esitle", json!({"adres": "127.0.0.1:47991", "kod": kod}));
    assert_eq!(r["alinan_dosya"], 1);
    assert_eq!(std::fs::read(tel.dizin.join("fotolar/deneme.jpg")).unwrap(), b"jpegverisi");
    assert_eq!(tel.sayi("SELECT COUNT(*) FROM kaynak", &[]).unwrap(), 8.0);
    // telefonda yeni fotografli hata -> PC'ye gider
    std::fs::write(tel.dizin.join("fotolar").join("tel.jpg"), b"telefon").unwrap();
    c(&tel, "hata_ekle", json!({"ders": "Fizik", "foto": "fotolar/tel.jpg"}));
    // kalici kod: sunucu yeniden acilsa da ayni
    assert_eq!(crate::esitle::sunucu_kodu(&pc).unwrap(), kod);
    // otomatik esitleme: bilinen son adresle PC'yi bulur
    let r2 = c(&tel, "otomatik_esitle", json!({}));
    assert_eq!(r2["durum"], "tamam");
    assert_eq!(r2["gonderilen_dosya"], 1);
    assert_eq!(std::fs::read(pc.dizin.join("fotolar/tel.jpg")).unwrap(), b"telefon");
    assert_eq!(pc.sayi("SELECT COUNT(*) FROM hata WHERE ders='Fizik'", &[]).unwrap(), 1.0);
    c(&pc, "esitleme_sunucu_durdur", json!({}));
}

#[test]
fn esitleme_saat_farki() {
    // telefonun saati 10 dk geride: telefondaki yeni degisiklik yine de kazanmali
    let pc = gecici_db("saat_pc");
    let tel = {
        let d = std::env::temp_dir().join(format!("yks_test_saat_tel_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let db = Db::ac(Some(d)).unwrap();
        crate::baslat_bos(&db).unwrap();
        db
    };
    c(&pc, "bugun", json!({}));
    gonder(&pc, &tel, "0");
    let s_tel = crate::esitle::simdi_utc(&tel).unwrap();
    let g = tel.tek("SELECT id FROM gorev LIMIT 1", &[]).unwrap().unwrap()["id"].as_i64().unwrap();
    c(&tel, "gorev_tik", json!({"id": g}));
    // telefonun damgasini 10 dk geri al (geri kalmis saat)
    let geri = |z: &str| crate::esitle::kaydir(z, -600_000);
    tel.esitleme_modu(true);
    let d = tel.tek("SELECT degisti FROM gorev WHERE id=?", &[n(g)]).unwrap().unwrap()["degisti"].as_str().unwrap().to_string();
    tel.calis("UPDATE gorev SET degisti=? WHERE id=?", &[t(geri(&d)), n(g)]).unwrap();
    tel.esitleme_modu(false);
    let p = crate::esitle::degisenler(&tel, &geri(&s_tel)).unwrap();
    // kaydirma yokken PC eski kalirdi; +10 dk kaydirma ile telefon kazanir
    crate::esitle::uygula(&pc, &p, 600_000).unwrap();
    let uid = tel.tek("SELECT uid FROM gorev WHERE id=?", &[n(g)]).unwrap().unwrap()["uid"].as_str().unwrap().to_string();
    assert_eq!(pc.tek("SELECT tamam FROM gorev WHERE uid=?", &[t(uid)]).unwrap().unwrap()["tamam"], 1);
}

#[test]
fn kronometre_tamamla() {
    let db = gecici_db("krono");
    let b = c(&db, "bugun", json!({}));
    let par = b["gorevler"].as_array().unwrap().iter().find(|g| g["baslik"].as_str().unwrap().starts_with("Paragraf")).unwrap().clone();
    let kid = par["kaynak_id"].as_i64().unwrap();
    assert_eq!(par["kaynak_ders"], "Paragraf");
    c(&db, "oturum_bas", json!({"kaynak_id": kid, "ders": "Paragraf"}));
    assert_eq!(c(&db, "bugun", json!({}))["aktif_oturum"]["kaynak_id"], kid);
    let konum0 = db.getir("kaynak", kid).unwrap()["konum"].as_i64().unwrap();
    let r = c(&db, "oturum_tamamla", json!({"sure_dk": 32, "miktar": 1, "soru": 30, "dogru": 28, "yanlis": 2}));
    assert_eq!(r["oturum"]["sure_dk"], 32.0);
    assert_eq!(db.getir("kaynak", kid).unwrap()["konum"].as_i64().unwrap(), konum0 + 1);
    assert_eq!(db.getir("gorev", par["id"].as_i64().unwrap()).unwrap()["tamam"], 1);
    let sk = db.tek("SELECT * FROM soru_kaydi", &[]).unwrap().unwrap();
    assert_eq!(sk["dogru"], 28);
    assert_eq!(sk["sure_dk"], 32.0);
    assert!(c(&db, "bugun", json!({}))["aktif_oturum"].is_null());
    // miktarsiz bitirme de maddeyi tikler
    let fiz = b["gorevler"].as_array().unwrap().iter().find(|g| g["baslik"].as_str().unwrap().starts_with("Fizik")).unwrap().clone();
    c(&db, "oturum_bas", json!({"kaynak_id": fiz["kaynak_id"]}));
    c(&db, "oturum_tamamla", json!({}));
    assert_eq!(db.getir("gorev", fiz["id"].as_i64().unwrap()).unwrap()["tamam"], 1);
}
