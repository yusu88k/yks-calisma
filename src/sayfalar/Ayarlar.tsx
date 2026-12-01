// Ayarlar: hicbir deger koda gomulu degil. Sik kullanilanlar form, digerleri JSON.
import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { api, degisti, useApi } from "../api";
import { useAyar } from "../App";
import { Modal, Sekmeler, useBildir, useIs } from "../ui";

const JSON_ALANLAR: [string, string][] = [
  ["katsayilar", "SAY puan katsayıları (her yıl güncelle)"],
  ["hedef_netler", "Hedef netler"],
  ["hedef_bolumler", "Hedef bölümler"],
  ["puan_sira_tablosu", "Puan → sıra noktaları (2+ nokta ile sıra tahmini)"],
  ["sure_hedefleri", "Deneme süre tavanları / tabanları (dk)"],
  ["tekrar_araliklari", "Hata tekrar aralıkları (gün, etikete göre)"],
  ["kart_araliklari", "Kart kutu aralıkları (gün)"],
  ["odak", "Odak zamanlayıcı"],
  ["uyku", "Uyku hedef bandı"],
  ["dersler", "Ders listesi"],
  ["deneme_sablonlari", "Deneme şablonları"],
  ["etiketler", "Etiket adları"],
];

export default function Ayarlar() {
  const [sekme, setSekme] = useState("genel");
  return (
    <div className="ic yigin">
      <div><h1>Ayarlar</h1></div>
      <Sekmeler sekmeler={[["genel", "Genel"], ["sablon", "Günlük şablon"], ["kalip", "Hata kalıpları"], ["gelismis", "Gelişmiş (JSON)"], ["yedek", "Yedek"]]} aktif={sekme} sec={setSekme} />
      {sekme === "genel" && <Genel />}
      {sekme === "sablon" && <Sablonlar />}
      {sekme === "kalip" && <Kaliplar />}
      {sekme === "gelismis" && <Gelismis />}
      {sekme === "yedek" && <Yedek />}
    </div>
  );
}

function useKaydet() {
  const { yenile } = useAyar();
  const is = useIs();
  return async (anahtar: string, deger: any) => { if (await is(() => api("ayar_kaydet", { anahtar, deger }), "Kaydedildi")) { yenile(); degisti(); } };
}

function Genel() {
  const { ayar } = useAyar();
  const kaydet = useKaydet();
  if (!ayar) return null;
  const Sayi = ({ k, ad, ipucu }: { k: string; ad: string; ipucu?: string }) => (
    <label className="alan">{ad}<input type="number" defaultValue={ayar[k]} onBlur={(e) => Number(e.target.value) !== ayar[k] && kaydet(k, Number(e.target.value))} />{ipucu && <span className="ipucu">{ipucu}</span>}</label>
  );
  return (
    <div className="kart">
      <div className="form-izgara" style={{ gridTemplateColumns: "repeat(auto-fill, minmax(220px, 1fr))" }}>
        <Sayi k="ceza_orani" ad="Ceza oranı (kaç yanlış 1 doğru)" ipucu="Şık sayısı 4'e düşerse 3 yap" />
        <Sayi k="obp" ad="OBP (diploma × 5)" />
        <Sayi k="hedef_puan" ad="Hedef yerleştirme puanı" />
        <Sayi k="hedef_sira" ad="Hedef sıralama" />
        <Sayi k="gun_baslangic_saat" ad="Gün başlangıç saati" ipucu="Bu saatten önce yapılan iş önceki güne sayılır" />
        <Sayi k="uc_b_esigi" ad="Kaç B'de konu tekrar listesine girsin" />
        <label className="alan">Tema
          <select value={ayar.tema} onChange={(e) => kaydet("tema", e.target.value)}><option value="sistem">Sistem</option><option value="acik">Açık</option><option value="koyu">Koyu</option></select>
        </label>
      </div>
      <label className="alan" style={{ marginTop: 14 }}>Raporların başına eklenen tanıtım (Claude seni tanısın)
        <textarea rows={3} defaultValue={ayar.rapor_ust_metin} onBlur={(e) => e.target.value !== ayar.rapor_ust_metin && kaydet("rapor_ust_metin", e.target.value)} />
      </label>
    </div>
  );
}

function Sablonlar() {
  const { veri, yenile } = useApi<any[]>("liste", { tablo: "sablon", sirala: "sira, id" });
  const kaynaklar = useApi<any[]>("kaynaklar", { hepsi: true });
  const is = useIs();
  const [f, setF] = useState<any>(null);
  const GUN = ["Pzt", "Sal", "Çar", "Per", "Cum", "Cmt", "Paz"];
  const MOD: [string, string][] = [["normal", "Normal"], ["sinav", "Sınav haftası"], ["tatil", "Tatil"], ["hasta", "Hasta"]];
  return (
    <div className="kart">
      <div className="satir ayri"><h2>Günlük kontrol listesi şablonu</h2><button className="btn ana-btn" onClick={() => setF({ gunler: "1234567", modlar: "normal,tatil", aktif: 1, sira: (veri?.length || 0) + 1 })}>+ Madde</button></div>
      <div className="ipucu">Her gün bu maddeler Bugün ekranına otomatik gelir. Sınav haftasında sadece "Sınav haftası" işaretli maddeler gelir.</div>
      <table className="tablo" style={{ marginTop: 10 }}>
        <thead><tr><th>Madde</th><th>Kaynak</th><th>Hedef</th><th>Günler</th><th>Modlar</th></tr></thead>
        <tbody>
          {(veri || []).map((s) => (
            <tr key={s.id} onClick={() => setF(s)} style={{ cursor: "pointer", opacity: s.aktif ? 1 : 0.5 }}>
              <td>{s.baslik}</td><td className="small">{kaynaklar.veri?.find((k) => k.id === s.kaynak_id)?.ad || "-"}</td><td>{s.hedef_miktar ?? "-"}</td>
              <td className="small">{s.gunler.split("").map((g: string) => GUN[Number(g) - 1]).join(" ")}</td><td className="small">{s.modlar}</td>
            </tr>
          ))}
        </tbody>
      </table>
      {f && (
        <Modal baslik={f.id ? "Maddeyi düzenle" : "Yeni madde"} kapat={() => setF(null)}>
          <div className="form-izgara">
            <label className="alan" style={{ gridColumn: "1/-1" }}>Başlık<input type="text" value={f.baslik || ""} onChange={(e) => setF({ ...f, baslik: e.target.value })} autoFocus /></label>
            <label className="alan">Kaynak<select value={f.kaynak_id || ""} onChange={(e) => setF({ ...f, kaynak_id: e.target.value ? Number(e.target.value) : null })}><option value="">-</option>{(kaynaklar.veri || []).map((k) => <option key={k.id} value={k.id}>{k.ad}</option>)}</select></label>
            <label className="alan">Günlük hedef miktar<input type="number" value={f.hedef_miktar ?? ""} onChange={(e) => setF({ ...f, hedef_miktar: e.target.value ? Number(e.target.value) : null })} /></label>
            <label className="alan" style={{ flexDirection: "row", alignItems: "center", gap: 8 }}><input type="checkbox" checked={!!f.aktif} onChange={(e) => setF({ ...f, aktif: e.target.checked ? 1 : 0 })} />Aktif</label>
          </div>
          <div style={{ marginTop: 10 }} className="satir">
            {GUN.map((g, i) => {
              const k = String(i + 1); const var_ = f.gunler.includes(k);
              return <button key={g} className={"btn kucuk" + (var_ ? " secili" : "")} onClick={() => setF({ ...f, gunler: var_ ? f.gunler.replace(k, "") : (f.gunler + k).split("").sort().join("") })}>{g}</button>;
            })}
          </div>
          <div style={{ marginTop: 10 }} className="satir">
            {MOD.map(([k, a]) => {
              const l: string[] = f.modlar.split(",").filter(Boolean); const var_ = l.includes(k);
              return <button key={k} className={"btn kucuk" + (var_ ? " secili" : "")} onClick={() => setF({ ...f, modlar: (var_ ? l.filter((x) => x !== k) : [...l, k]).join(",") })}>{a}</button>;
            })}
          </div>
          <div className="satir ayri" style={{ marginTop: 14 }}>
            {f.id ? <button className="btn tehlike" onClick={async () => { await is(() => api("sil", { tablo: "sablon", id: f.id })); setF(null); yenile(); }}>Sil</button> : <span />}
            <button className="btn ana-btn" disabled={!f.baslik} onClick={async () => { if (await is(() => api("kaydet", { tablo: "sablon", veri: f }), "Kaydedildi")) { setF(null); yenile(); } }}>Kaydet</button>
          </div>
        </Modal>
      )}
    </div>
  );
}

function Kaliplar() {
  const { veri, yenile } = useApi<any[]>("liste", { tablo: "kalip", sirala: "ders, ad" });
  const is = useIs();
  const [f, setF] = useState<any>(null);
  return (
    <div className="kart">
      <div className="satir ayri"><h2>Bilinen hata kalıpların</h2><button className="btn ana-btn" onClick={() => setF({})}>+ Kalıp</button></div>
      <table className="tablo" style={{ marginTop: 8 }}>
        <thead><tr><th>Kalıp</th><th>Örnek</th><th>Çözüm</th><th>Ders</th></tr></thead>
        <tbody>{(veri || []).map((k) => <tr key={k.id} onClick={() => setF(k)} style={{ cursor: "pointer" }}><td><b>{k.ad}</b></td><td className="small">{k.ornek}</td><td className="small">{k.cozum}</td><td className="small">{k.ders}</td></tr>)}</tbody>
      </table>
      {f && (
        <Modal baslik={f.id ? "Kalıbı düzenle" : "Yeni kalıp"} kapat={() => setF(null)}>
          {["ad", "ornek", "cozum", "ders"].map((a) => <label key={a} className="alan" style={{ marginTop: 8 }}>{{ ad: "Ad", ornek: "Örnek", cozum: "Çözüm", ders: "Ders (boş = hepsi)" }[a]}<input type="text" value={f[a] || ""} onChange={(e) => setF({ ...f, [a]: e.target.value })} /></label>)}
          <div className="satir ayri" style={{ marginTop: 14 }}>
            {f.id ? <button className="btn tehlike" onClick={async () => { await is(() => api("sil", { tablo: "kalip", id: f.id })); setF(null); yenile(); }}>Sil</button> : <span />}
            <button className="btn ana-btn" disabled={!f.ad} onClick={async () => { if (await is(() => api("kaydet", { tablo: "kalip", veri: f }), "Kaydedildi")) { setF(null); yenile(); } }}>Kaydet</button>
          </div>
        </Modal>
      )}
    </div>
  );
}

function Gelismis() {
  const { ayar } = useAyar();
  const kaydet = useKaydet();
  const [hata, setHata] = useState<Record<string, string>>({});
  if (!ayar) return null;
  return (
    <div className="iki">
      {JSON_ALANLAR.map(([k, ad]) => (
        <div key={k} className="kart">
          <h3>{ad}</h3>
          <textarea rows={Math.min(14, JSON.stringify(ayar[k], null, 2).split("\n").length + 1)} className="mono" style={{ fontSize: 12.5 }} defaultValue={JSON.stringify(ayar[k], null, 2)}
            onBlur={(e) => {
              try { const v = JSON.parse(e.target.value); setHata({ ...hata, [k]: "" }); if (JSON.stringify(v) !== JSON.stringify(ayar[k])) kaydet(k, v); }
              catch (er: any) { setHata({ ...hata, [k]: er.message }); }
            }} />
          {hata[k] && <div className="small durum-kotu">JSON hatalı: {hata[k]}</div>}
        </div>
      ))}
    </div>
  );
}

function Yedek() {
  const is = useIs();
  const bildir = useBildir();
  const d = useApi<any>("veri_dizini");
  return (
    <div className="kart yigin">
      <div className="small">Veri klasörü: <span className="mono">{d.veri?.dizin}</span></div>
      <div className="satir">
        <button className="btn ana-btn" onClick={async () => { const r: any = await is(() => api("yedek_al")); if (r) bildir("Yedek alındı: " + r.json); }}>Yedek al (JSON + SQLite)</button>
        <button className="btn" onClick={async () => { const r: any = await is(() => api("hatalar_csv")); if (r) bildir("CSV: " + r.yol); }}>Hataları CSV'ye aktar</button>
        <button className="btn tehlike" onClick={async () => {
          const yol = await open({ multiple: false, filters: [{ name: "Yedek", extensions: ["json"] }] });
          if (!yol || !confirm("Tüm veriler bu yedekle değiştirilecek (önce otomatik yedek alınır). Emin misin?")) return;
          if (await is(() => api("yedek_yukle", { yol }), "Yedek yüklendi")) location.reload();
        }}>Yedekten geri yükle</button>
      </div>
      <div className="ipucu">PDF'ler ve fotoğraflar <span className="mono">kitaplar/</span> ve <span className="mono">fotolar/</span> klasöründe. Tam yedek için veri klasörünü komple kopyala (USB, Drive).</div>
    </div>
  );
}
