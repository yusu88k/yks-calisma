import { useState } from "react";
import { api, bugunStr, degisti, guzelTarih, kopyala, useApi, yuvarla } from "../api";
import { useAyar } from "../App";
import { Bos, CizgiGrafik, git, Modal, RENKLER, Sekmeler, useBildir, useIs, Yukleniyor } from "../ui";
import { HataKarti } from "./HataBilesen";

const HEDEF_ANAHTAR: Record<string, Record<string, string>> = {
  TYT: { "Türkçe": "tyt_turkce", Sosyal: "tyt_sosyal", Matematik: "tyt_mat", Fen: "tyt_fen" },
  AYT: { Matematik: "ayt_mat", Fizik: "ayt_fizik", Kimya: "ayt_kimya", Biyoloji: "ayt_biyoloji" },
};

export default function Denemeler({ p }: { p: any }) {
  const [tur, setTur] = useState("TYT");
  const { veri, yenile } = useApi<any[]>("denemeler", {});
  const grafik = useApi<any>("deneme_grafik", { tur }, [tur, veri?.length]);
  const kitaplar = useApi<any[]>("kitaplar");
  const { ayar } = useAyar();
  const [form, setForm] = useState<any>(null);
  const [detay, setDetay] = useState<number | null>(p.id ? Number(p.id) : null);
  const [olcu, setOlcu] = useState<"net" | "yanlis">("net");
  if (!veri) return <Yukleniyor />;
  const denemeKitaplari = (kitaplar.veri || []).filter((k) => k.tur === "deneme");
  const seriler = grafik.veri ? Object.entries(grafik.veri.dersler).map(([ad, n]: any) => ({ ad, noktalar: n.map((x: any) => ({ x: x.tarih, y: Number(olcu === "net" ? x.net : x.yanlis) || 0 })) })) : [];
  // hedef cizgisi, ayni dersin seri rengiyle cizilir
  const renkOf = (ad: string) => { const i = seriler.findIndex((s) => s.ad === ad); return i >= 0 ? RENKLER[i % RENKLER.length] : undefined; };
  const hedefler = olcu === "net" ? Object.entries(HEDEF_ANAHTAR[tur] || {}).map(([ad, k]) => ({ ad: `${ad} hedef`, y: ayar?.hedef_netler?.[k], renk: renkOf(ad) })).filter((h) => h.y && h.renk) : [];
  return (
    <div className="ic yigin">
      <div className="ust">
        <div><h1>Denemeler</h1><div className="muted small">Net otomatik (ceza oranı ayarlardan: {ayar?.ceza_orani} yanlış 1 doğru). İşlenmemiş konular netten ayrı.</div></div>
        <div className="satir">
          {denemeKitaplari.length > 0 && (
            <select onChange={(e) => e.target.value && git("coz", { kitap: e.target.value, deneme: 1 })} defaultValue="">
              <option value="">PDF'ten optik deneme…</option>
              {denemeKitaplari.map((k) => <option key={k.id} value={k.id}>{k.ad}</option>)}
            </select>
          )}
          <button className="btn ana-btn" onClick={() => setForm({ tur: "TYT", tarih: bugunStr(), ceza_orani: ayar?.ceza_orani, testler: (ayar?.deneme_sablonlari?.TYT || []).map((t: any) => ({ ders: t.ders, soru_sayisi: t.soru })) })}>+ Deneme gir</button>
        </div>
      </div>
      <div className="kart">
        <div className="satir ayri">
          <Sekmeler sekmeler={[["TYT", "TYT"], ["AYT", "AYT"], ["BRANŞ", "Branş"]]} aktif={tur} sec={setTur} />
          <div className="satir"><button className={"btn kucuk" + (olcu === "net" ? " secili" : "")} onClick={() => setOlcu("net")}>Net</button><button className={"btn kucuk" + (olcu === "yanlis" ? " secili" : "")} onClick={() => setOlcu("yanlis")}>Yanlış sayısı</button></div>
        </div>
        <CizgiGrafik seriler={seriler} hedefler={hedefler} />
      </div>
      <div className="kart tablo-sar">
        <table className="tablo">
          <thead><tr><th>Deneme</th><th>Tür</th><th>Testler</th><th>Toplam</th><th>Süre</th><th></th></tr></thead>
          <tbody>
            {veri.map((d) => (
              <tr key={d.id} style={{ cursor: "pointer" }} onClick={() => setDetay(d.id)}>
                <td><b>{d.ad}</b><div className="small muted">{guzelTarih(d.tarih)} · {d.yayin || "-"}</div></td>
                <td>{d.tur}</td>
                <td className="small">{d.testler.map((t: any) => <span key={t.id} style={{ marginRight: 10 }}>{t.ders} <b>{yuvarla(t.net)}</b></span>)}</td>
                <td><b>{yuvarla(d.toplam_net)}</b>{d.temiz_net !== d.toplam_net && <div className="small muted">temiz {yuvarla(d.temiz_net)}</div>}</td>
                <td className="small">{d.testler.filter((t: any) => t.sure?.durum === "asildi" || t.sure?.durum === "az").map((t: any) => <div key={t.id} className="durum-kotu">{t.ders} süre</div>)}</td>
                <td className="small muted">{d.hata_sayisi ? `${d.hata_sayisi} hata` : ""}</td>
              </tr>
            ))}
          </tbody>
        </table>
        {veri.length === 0 && <Bos>Henüz deneme yok.</Bos>}
      </div>
      {form && <DenemeForm d={form} kapat={() => setForm(null)} kaydedildi={(id) => { setForm(null); yenile(); grafik.yenile(); setDetay(id); }} />}
      {detay && <DenemeDetay id={detay} kapat={() => { setDetay(null); yenile(); grafik.yenile(); }} duzenle={(d) => { setDetay(null); setForm(d); }} />}
    </div>
  );
}

function DenemeForm({ d, kapat, kaydedildi }: { d: any; kapat: () => void; kaydedildi: (id: number) => void }) {
  const { ayar } = useAyar();
  const is = useIs();
  const [f, setF] = useState<any>({ ...d, testler: d.testler.map((t: any) => ({ ...t })) });
  const ceza = Number(f.ceza_orani || 4);
  const tset = (i: number, a: string, v: any) => setF({ ...f, testler: f.testler.map((t: any, j: number) => (j === i ? { ...t, [a]: v === "" ? null : Number(v) } : t)) });
  const sablon = (tur: string) => setF({ ...f, tur, testler: (ayar?.deneme_sablonlari?.[tur] || [{ ders: "", soru: 20 }]).map((t: any) => ({ ders: t.ders, soru_sayisi: t.soru })) });
  const kaydet = async () => {
    const r: any = await is(() => api("deneme_kaydet", { ...f, testler: f.testler.map((t: any) => ({ ...t, bos: null })) }), "Deneme kaydedildi");
    if (r) { degisti(); kaydedildi(r.id); }
  };
  return (
    <Modal baslik={d.id ? "Denemeyi düzenle" : "Deneme gir"} kapat={kapat} genis>
      <div className="form-izgara">
        <label className="alan">Ad<input type="text" value={f.ad || ""} onChange={(e) => setF({ ...f, ad: e.target.value })} autoFocus /></label>
        <label className="alan">Tarih<input type="date" value={f.tarih} onChange={(e) => setF({ ...f, tarih: e.target.value })} /></label>
        <label className="alan">Yayın<input type="text" value={f.yayin || ""} onChange={(e) => setF({ ...f, yayin: e.target.value })} /></label>
        <label className="alan">Tür<select value={f.tur} onChange={(e) => (d.id ? setF({ ...f, tur: e.target.value }) : sablon(e.target.value))}><option>TYT</option><option>AYT</option><option>BRANŞ</option></select></label>
        <label className="alan">Ceza (kaç yanlış 1 doğru)<input type="number" value={f.ceza_orani} onChange={(e) => setF({ ...f, ceza_orani: Number(e.target.value) })} /></label>
      </div>
      <div className="tablo-sar" style={{ marginTop: 12 }}>
        <table className="tablo">
          <thead><tr><th>Test</th><th>Soru</th><th>D</th><th>Y</th><th>Boş</th><th>Net</th><th>Süre dk</th><th title="İşlenmemiş konulardan gelen doğru/yanlış (netten ayrı)">İşlenm. D/Y</th><th></th></tr></thead>
          <tbody>
            {f.testler.map((t: any, i: number) => {
              const bos = (t.soru_sayisi || 0) - (t.dogru || 0) - (t.yanlis || 0);
              const net = t.net_elle ?? (t.dogru || 0) - (t.yanlis || 0) / ceza;
              const sh = ayar?.sure_hedefleri?.[t.ders];
              return (
                <tr key={i}>
                  <td><input type="text" value={t.ders} onChange={(e) => setF({ ...f, testler: f.testler.map((x: any, j: number) => (j === i ? { ...x, ders: e.target.value } : x)) })} style={{ width: 110 }} /></td>
                  <td><input type="number" value={t.soru_sayisi ?? ""} onChange={(e) => tset(i, "soru_sayisi", e.target.value)} style={{ width: 60 }} /></td>
                  <td><input type="number" value={t.dogru ?? ""} onChange={(e) => tset(i, "dogru", e.target.value)} style={{ width: 60 }} /></td>
                  <td><input type="number" value={t.yanlis ?? ""} onChange={(e) => tset(i, "yanlis", e.target.value)} style={{ width: 60 }} /></td>
                  <td className={bos < 0 ? "durum-kotu" : "muted"}>{bos}</td>
                  <td><b>{yuvarla(net)}</b></td>
                  <td><input type="number" value={t.sure_dk ?? ""} onChange={(e) => tset(i, "sure_dk", e.target.value)} style={{ width: 60 }} placeholder={sh?.tavan ? `≤${sh.tavan}` : sh?.taban ? `≥${sh.taban}` : ""} /></td>
                  <td className="satir" style={{ flexWrap: "nowrap" }}><input type="number" value={t.isl_dogru ?? ""} onChange={(e) => tset(i, "isl_dogru", e.target.value)} style={{ width: 48 }} /><input type="number" value={t.isl_yanlis ?? ""} onChange={(e) => tset(i, "isl_yanlis", e.target.value)} style={{ width: 48 }} /></td>
                  <td><button className="btn hayalet kucuk" onClick={() => setF({ ...f, testler: f.testler.filter((_: any, j: number) => j !== i) })}>✕</button></td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
      <button className="btn kucuk" style={{ marginTop: 8 }} onClick={() => setF({ ...f, testler: [...f.testler, { ders: "", soru_sayisi: 20 }] })}>+ test</button>
      <label className="alan" style={{ marginTop: 12 }}>Not (ne oldu, nerede kaydın?)<textarea rows={2} value={f.notlar || ""} onChange={(e) => setF({ ...f, notlar: e.target.value })} /></label>
      <div className="satir" style={{ marginTop: 14, justifyContent: "flex-end" }}>
        <button className="btn" onClick={kapat}>Vazgeç</button>
        <button className="btn ana-btn" disabled={!f.ad} onClick={kaydet}>Kaydet</button>
      </div>
    </Modal>
  );
}

function DenemeDetay({ id, kapat, duzenle }: { id: number; kapat: () => void; duzenle: (d: any) => void }) {
  const { veri: d, yenile } = useApi<any>("deneme_detay", { id }, [id]);
  const is = useIs();
  const bildir = useBildir();
  const [aktar, setAktar] = useState(false);
  if (!d) return null;
  return (
    <Modal baslik={`${d.ad} (${d.tur})`} kapat={kapat} genis>
      <div className="small muted">{guzelTarih(d.tarih)} · {d.yayin || "-"} · ceza {d.ceza_orani}</div>
      <div className="tablo-sar" style={{ marginTop: 10 }}>
        <table className="tablo">
          <thead><tr><th>Test</th><th>D</th><th>Y</th><th>B</th><th>Net</th><th>Temiz</th><th>Süre</th></tr></thead>
          <tbody>
            {d.testler.map((t: any) => (
              <tr key={t.id}><td>{t.ders}</td><td>{t.dogru}</td><td>{t.yanlis}</td><td>{t.bos}</td><td><b>{yuvarla(t.net)}</b>{t.net_elle != null && <span className="small muted"> (elle)</span>}</td><td>{yuvarla(t.temiz_net)}</td>
                <td className={t.sure?.durum === "iyi" ? "durum-iyi small" : t.sure ? "durum-kotu small" : "small muted"}>{t.sure?.metin || (t.sure_dk ? t.sure_dk + " dk" : "-")}</td></tr>
            ))}
            <tr><td><b>Toplam</b></td><td colSpan={3} /><td><b>{yuvarla(d.toplam_net)}</b></td><td>{yuvarla(d.temiz_net)}</td><td /></tr>
          </tbody>
        </table>
      </div>
      {d.notlar && <div className="bilgi-kutu small" style={{ marginTop: 10 }}>{d.notlar}</div>}
      <div className="satir" style={{ marginTop: 12 }}>
        <button className="btn" onClick={async () => { const r: any = await is(() => api("rapor_deneme", { id })); if (r && (await kopyala(r.markdown))) bildir("Rapor panoya kopyalandı, Claude'a yapıştır"); }}>Claude için rapor kopyala</button>
        <button className="btn" onClick={() => setAktar(true)}>Yanlışları hata defterine aktar</button>
        <button className="btn" onClick={() => duzenle(d)}>Düzenle</button>
        <button className="btn tehlike" onClick={async () => { if (confirm("Deneme silinsin mi?")) { await is(() => api("sil", { tablo: "deneme", id })); degisti(); kapat(); } }}>Sil</button>
      </div>
      {d.hatalar.length > 0 && (
        <>
          <h2 style={{ marginTop: 16 }}>Bu denemenin hataları ({d.hatalar.length})</h2>
          <div className="iki">{d.hatalar.map((h: any) => <HataKarti key={h.id} h={h} guncellendi={() => {}} />)}</div>
        </>
      )}
      {aktar && <YanlisAktar d={d} kapat={() => { setAktar(false); yenile(); }} />}
    </Modal>
  );
}

/** Kagit denemenin yanlislarini hizli aktarma: satir basina soru no, isaretledigim, dogru, konu */
function YanlisAktar({ d, kapat }: { d: any; kapat: () => void }) {
  const is = useIs();
  const bildir = useBildir();
  const [ders, setDers] = useState(d.testler[0]?.ders || "");
  const [satirlar, setSatirlar] = useState<any[]>([{ soru_no: "", secilen: "", dogru_cevap: "", konu: "" }]);
  const kaydet = async () => {
    let n = 0;
    for (const s of satirlar.filter((s) => s.soru_no)) {
      const r = await is(() => api("hata_ekle", { ders, konu: s.konu || null, kaynak: d.ad, soru_no: Number(s.soru_no), secilen: s.secilen.toUpperCase(), dogru_cevap: s.dogru_cevap.toUpperCase(), deneme_id: d.id, tarih: d.tarih }));
      if (r) n++;
    }
    bildir(`${n} hata eklendi`);
    degisti();
    kapat();
  };
  const set = (i: number, a: string, v: string) => {
    const yeni = satirlar.map((s, j) => (j === i ? { ...s, [a]: v } : s));
    if (i === satirlar.length - 1 && a === "soru_no" && v) yeni.push({ soru_no: "", secilen: "", dogru_cevap: "", konu: satirlar[i].konu });
    setSatirlar(yeni);
  };
  return (
    <Modal baslik="Yanlışları aktar" kapat={kapat}>
      <label className="alan">Test<select value={ders} onChange={(e) => setDers(e.target.value)}>{d.testler.map((t: any) => <option key={t.id}>{t.ders}</option>)}</select></label>
      <div className="ipucu" style={{ margin: "8px 0" }}>Soru no yazınca yeni satır açılır. Fotoğraf ve etiketi sonra hata defterinden eklersin.</div>
      <table className="tablo">
        <thead><tr><th>Soru</th><th>Benim</th><th>Doğru</th><th>Konu</th></tr></thead>
        <tbody>
          {satirlar.map((s, i) => (
            <tr key={i}>
              <td><input type="number" value={s.soru_no} onChange={(e) => set(i, "soru_no", e.target.value)} style={{ width: 64 }} /></td>
              <td><input type="text" maxLength={1} value={s.secilen} onChange={(e) => set(i, "secilen", e.target.value)} style={{ width: 44 }} /></td>
              <td><input type="text" maxLength={1} value={s.dogru_cevap} onChange={(e) => set(i, "dogru_cevap", e.target.value)} style={{ width: 44 }} /></td>
              <td><input type="text" value={s.konu} onChange={(e) => set(i, "konu", e.target.value)} /></td>
            </tr>
          ))}
        </tbody>
      </table>
      <div className="satir" style={{ marginTop: 14, justifyContent: "flex-end" }}><button className="btn ana-btn" onClick={kaydet}>Aktar</button></div>
    </Modal>
  );
}
