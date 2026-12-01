import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { api, degisti, useApi } from "../api";
import { useAyar } from "../App";
import { Bar, Bos, git, Modal, useIs, Yukleniyor } from "../ui";

export default function Kitaplar() {
  const { veri, yenile } = useApi<any[]>("kitaplar");
  const [yeni, setYeni] = useState(false);
  const is = useIs();
  const paketAl = async () => {
    const yol = await open({ multiple: false, filters: [{ name: "Kitap paketi", extensions: ["json"] }] });
    if (!yol) return;
    const r: any = await is(() => api("kitap_paketi_ice_al", { yol }));
    if (r) { yenile(); degisti(); git("kitap", { id: r.kitap_id }); }
  };
  if (!veri) return <Yukleniyor />;
  return (
    <div className="ic yigin">
      <div className="ust">
        <div>
          <h1>Kitaplar</h1>
          <div className="muted small">PDF + cevap anahtarı + soru kutuları. Testi çöz, şıkları gir, yanlışlar kırpılıp hata defterine düşsün.</div>
        </div>
        <div className="satir">
          <button className="btn" onClick={paketAl}>Kitap paketi içe al</button>
          <button className="btn ana-btn" onClick={() => setYeni(true)}>+ Kitap</button>
        </div>
      </div>
      <div className="bilgi-kutu small">
        <b>Yeni kitap aldın mı?</b> PDF'i <span className="mono">kitap-paketleri/</span> klasörüne koy, Claude'a "bu kitabı işle" de. Cevap anahtarını ve soru kutularını çıkarıp paket hazırlar, sen buradan içe alırsın. İstersen kitabı elle de ekleyip kutuları kendin çizebilirsin.
      </div>
      {veri.length === 0 && <Bos>Henüz kitap yok.</Bos>}
      <div className="izgara">
        {veri.map((k) => (
          <a key={k.id} href={`#/kitap?id=${k.id}`} className="kart" style={{ textDecoration: "none", color: "inherit" }}>
            <div className="satir ayri"><b>{k.ad}</b><span className="chip">{k.tur}</span></div>
            <div className="small muted">{k.ders || "-"} · {k.yayin || "-"} {k.pdf ? "· PDF ✓" : "· PDF yok"}</div>
            <div style={{ margin: "10px 0 4px" }}><Bar yuzde={k.test_sayisi ? (k.cozulen_test / k.test_sayisi) * 100 : 0} /></div>
            <div className="small muted">
              {k.cozulen_test}/{k.test_sayisi} test çözüldü · {k.soru_sayisi} soru ({k.anahtarli} anahtarlı, {k.kutulu} kutulu) · {k.hata_sayisi} hata
            </div>
          </a>
        ))}
      </div>
      {yeni && <KitapForm kapat={() => setYeni(false)} kaydedildi={(id) => { setYeni(false); yenile(); git("kitap", { id }); }} />}
    </div>
  );
}

export function KitapForm({ k, kapat, kaydedildi }: { k?: any; kapat: () => void; kaydedildi: (id: number) => void }) {
  const { ayar } = useAyar();
  const is = useIs();
  const kaynaklar = useApi<any[]>("kaynaklar", { hepsi: true });
  const [f, setF] = useState<any>(k ? { ...k } : { tur: "soru bankası", sayfa_ofset: 0 });
  const s = (a: string) => (e: any) => setF({ ...f, [a]: e.target.value });
  const pdfSec = async () => {
    const yol = await open({ multiple: false, filters: [{ name: "PDF", extensions: ["pdf"] }] });
    if (yol) setF({ ...f, pdf_yolu: yol, ad: f.ad || String(yol).split(/[\\/]/).pop()?.replace(/\.pdf$/i, "") });
  };
  const kaydet = async () => {
    if (k?.id) {
      const veri: any = { id: k.id, ad: f.ad, ders: f.ders, yayin: f.yayin, tur: f.tur, sayfa_ofset: Number(f.sayfa_ofset || 0), kaynak_id: f.kaynak_id ? Number(f.kaynak_id) : null, notlar: f.notlar };
      if (!(await is(() => api("kaydet", { tablo: "kitap", veri })))) return;
      if (f.pdf_yolu) await is(() => api("kitap_paketi_ice_al", { kitap_id: k.id, paket: { kitap: {} }, pdf_yolu: f.pdf_yolu }));
      kaydedildi(k.id);
    } else {
      const r: any = await is(() => api("kitap_ekle", { ...f, kaynak_id: f.kaynak_id ? Number(f.kaynak_id) : null }), "Kitap eklendi");
      if (r) kaydedildi(r.id);
    }
  };
  return (
    <Modal baslik={k ? "Kitabı düzenle" : "Yeni kitap"} kapat={kapat}>
      <div className="form-izgara">
        <div style={{ gridColumn: "1/-1" }} className="satir">
          <button className="btn" onClick={pdfSec}>PDF seç</button>
          <span className="small muted esnek" style={{ overflow: "hidden", textOverflow: "ellipsis" }}>{f.pdf_yolu || (k?.pdf ? "Mevcut PDF: " + k.pdf : "PDF olmadan da eklenebilir (sadece optik)")}</span>
        </div>
        <label className="alan" style={{ gridColumn: "1/-1" }}>Ad<input type="text" value={f.ad || ""} onChange={s("ad")} /></label>
        <label className="alan">Ders<select value={f.ders || ""} onChange={s("ders")}><option value="">-</option>{(ayar?.dersler || []).concat(["TYT", "AYT"]).map((d: string) => <option key={d}>{d}</option>)}</select></label>
        <label className="alan">Yayın<input type="text" value={f.yayin || ""} onChange={s("yayin")} /></label>
        <label className="alan">Tür<select value={f.tur} onChange={s("tur")}>{["soru bankası", "fasikül", "deneme", "VDK", "diğer"].map((x) => <option key={x}>{x}</option>)}</select></label>
        <label className="alan" title="Kitaptaki sayfa no = PDF sayfa no - ofset">Sayfa ofseti<input type="number" value={f.sayfa_ofset ?? 0} onChange={s("sayfa_ofset")} /></label>
        <label className="alan" style={{ gridColumn: "1/-1" }}>Bağlı kaynak (test çözünce ilerleme yazılsın)
          <select value={f.kaynak_id || ""} onChange={s("kaynak_id")}><option value="">-</option>{(kaynaklar.veri || []).map((x) => <option key={x.id} value={x.id}>{x.ad}</option>)}</select>
        </label>
      </div>
      <div className="satir" style={{ marginTop: 16, justifyContent: "flex-end" }}>
        <button className="btn" onClick={kapat}>Vazgeç</button>
        <button className="btn ana-btn" disabled={!f.ad} onClick={kaydet}>Kaydet</button>
      </div>
    </Modal>
  );
}
