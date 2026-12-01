import { useEffect, useState } from "react";
import { api, guzelTarih, useApi } from "../api";
import { useAyar } from "../App";
import { Bos, Etiket, EtiketSecici, git, Sekmeler, SoruGorseli, useIs, Yukleniyor } from "../ui";
import { HataDetay, HataEkleForm, HataKarti, HizliEtiket } from "./HataBilesen";

export default function Hatalar({ p }: { p: any }) {
  const { ayar } = useAyar();
  const [filtre, setFiltre] = useState<any>({ durum: "aktif" });
  const [sekme, setSekme] = useState(p.sekme || "liste");
  const [gorunum, setGorunum] = useState<"kart" | "tablo">(() => (localStorage.getItem("hata_gorunum") as any) || "kart");
  const { veri, yenile, setVeri } = useApi<any[]>("hatalar", { filtre: { ...filtre, limit: 300 } }, [JSON.stringify(filtre)]);
  const [ekle, setEkle] = useState(!!p.yeni);
  const [detay, setDetay] = useState<number | null>(p.id ? Number(p.id) : null);
  useEffect(() => { if (p.sekme) setSekme(p.sekme); if (p.id) setDetay(Number(p.id)); if (p.yeni) setEkle(true); }, [p.sekme, p.id, p.yeni]);
  const kaynaklar = useApi<any[]>("sql_oku", { sql: "SELECT DISTINCT kaynak FROM hata WHERE kaynak IS NOT NULL ORDER BY kaynak" });
  const kaliplar = useApi<any[]>("liste", { tablo: "kalip", sirala: "ad" });
  const f = (a: string) => (e: any) => setFiltre({ ...filtre, [a]: e.target.value || undefined });
  const etiketsizSayi = useApi<any[]>("sql_oku", { sql: "SELECT COUNT(*) AS n FROM hata WHERE (etiket IS NULL OR etiket='') AND durum='aktif'" }, [veri?.length]);
  return (
    <div className="ic yigin">
      <div className="ust">
        <div><h1>Hata defteri</h1><div className="muted small">Uygulamanın kalbi. Her yanlış etiketlenir, etiketine göre tekrar zamanı gelir.</div></div>
        <div className="satir">
          <button className="btn" onClick={() => git("karma")}>Yanlışlardan deneme</button>
          <button className="btn" onClick={() => git("tekrar")}>Tekrar seansı</button>
          <button className="btn ana-btn" onClick={() => setEkle(true)}>+ Hata kaydı</button>
        </div>
      </div>
      <Sekmeler sekmeler={[["liste", "Liste"], ["etiketsiz", `Hızlı etiketleme (${etiketsizSayi.veri?.[0]?.n ?? 0})`], ["gezgin", "Tek tek göster"]]} aktif={sekme} sec={setSekme} />
      {sekme !== "etiketsiz" && (
        <div className="kart" style={{ padding: 12 }}>
          <div className="satir">
            <select value={filtre.ders || ""} onChange={f("ders")}><option value="">Tüm dersler</option>{(ayar?.dersler || []).map((d: string) => <option key={d}>{d}</option>)}</select>
            <select value={filtre.etiket || ""} onChange={f("etiket")}><option value="">Tüm etiketler</option><option value="B">B bilgi</option><option value="D">D dikkat</option><option value="Ş">Ş şık</option><option value="Z">Z zaman</option><option value="yok">Etiketsiz</option></select>
            <select value={filtre.durum || ""} onChange={f("durum")}><option value="">Tüm durumlar</option><option value="aktif">Aktif</option><option value="kapandi">Kapandı</option></select>
            <select value={filtre.kaynak || ""} onChange={f("kaynak")}><option value="">Tüm kaynaklar</option>{(kaynaklar.veri || []).map((k) => <option key={k.kaynak}>{k.kaynak}</option>)}</select>
            <select value={filtre.kalip || ""} onChange={f("kalip")}><option value="">Tüm kalıplar</option>{(kaliplar.veri || []).map((k) => <option key={k.id}>{k.ad}</option>)}</select>
            <input type="date" value={filtre.bas || ""} onChange={f("bas")} title="Başlangıç" />
            <input type="search" placeholder="Ara (konu, neden, not)" value={filtre.metin || ""} onChange={f("metin")} className="esnek" />
            <label className="satir small"><input type="checkbox" checked={!!filtre.yildizli} onChange={(e) => setFiltre({ ...filtre, yildizli: e.target.checked || undefined })} />★</label>
            {sekme === "liste" && <button className="btn kucuk" onClick={() => { const g = gorunum === "kart" ? "tablo" : "kart"; setGorunum(g); localStorage.setItem("hata_gorunum", g); }}>{gorunum === "kart" ? "Tablo" : "▦ Kart"}</button>}
          </div>
        </div>
      )}
      {sekme === "liste" && (!veri ? <Yukleniyor /> : veri.length === 0 ? <Bos>Bu filtrede hata yok.</Bos> : gorunum === "kart" ? (
        <div className="iki">
          {veri.map((h, i) => <HataKarti key={h.id} h={h} ac={() => setDetay(h.id)} guncellendi={(y) => setVeri(veri.map((x, j) => (j === i ? { ...x, ...y } : x)))} />)}
        </div>
      ) : (
        <div className="kart tablo-sar">
          <table className="tablo">
            <thead><tr><th></th><th>Tarih</th><th>Ders / konu</th><th>Kaynak</th><th>Ben→Doğru</th><th>Neden</th><th>Kalıp</th><th>Tekrar</th></tr></thead>
            <tbody>
              {veri.map((h) => (
                <tr key={h.id} onClick={() => setDetay(h.id)} style={{ cursor: "pointer" }}>
                  <td><Etiket e={h.etiket} /></td><td className="small">{guzelTarih(h.tarih)}</td>
                  <td><b>{h.ders}</b> <span className="muted small">{h.konu}</span></td>
                  <td className="small">{h.kaynak} {h.soru_no ? `#${h.soru_no}` : ""}</td>
                  <td>{h.secilen || "-"}→<b>{h.dogru_cevap || "?"}</b></td>
                  <td className="small">{h.neden || ""}</td>
                  <td className="small">{(h.kaliplar || []).join(", ")}</td>
                  <td className="small">{h.durum === "kapandi" ? "✓ kapandı" : guzelTarih(h.sonraki_tekrar)} {h.basarisiz ? <span className="durum-kotu">({h.basarisiz}✗)</span> : null}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      ))}
      {sekme === "etiketsiz" && <HizliEtiketleme bitti={() => { setSekme("liste"); yenile(); }} />}
      {sekme === "gezgin" && veri && <Gezgin hatalar={veri} ac={setDetay} />}
      {ekle && <HataEkleForm kapat={() => { setEkle(false); yenile(); }} />}
      {detay && <HataDetay id={detay} kapat={() => { setDetay(null); yenile(); }} />}
    </div>
  );
}

/** Etiketsiz hatalar tek tek, buyuk gorselle. Klavye: B D S Z, Enter = sonraki */
function HizliEtiketleme({ bitti }: { bitti: () => void }) {
  const { veri, yenile } = useApi<any[]>("hatalar", { filtre: { etiket: "yok", durum: "aktif", sirala: "eski", limit: 200 } });
  const [i, setI] = useState(0);
  const is = useIs();
  const h = veri?.[i];
  useEffect(() => {
    const f = async (e: KeyboardEvent) => {
      if (!h || (e.target as HTMLElement).tagName === "INPUT") return;
      const m: Record<string, string> = { b: "B", d: "D", s: "Ş", ş: "Ş", z: "Z" };
      const et = m[e.key.toLowerCase()];
      if (et) { await is(() => api("hata_guncelle", { id: h.id, etiket: et })); setI(i + 1); }
      if (e.key === "ArrowRight" || e.key === "Enter") setI(i + 1);
      if (e.key === "ArrowLeft") setI(Math.max(0, i - 1));
    };
    window.addEventListener("keydown", f);
    return () => window.removeEventListener("keydown", f);
  });
  if (!veri) return <Yukleniyor />;
  if (!h) return <div className="kart"><Bos>Etiketsiz hata kalmadı. ✓ <div style={{ marginTop: 10 }}><button className="btn" onClick={() => { yenile(); setI(0); bitti(); }}>Listeye dön</button></div></Bos></div>;
  return (
    <div className="kart">
      <div className="satir ayri"><b>{i + 1}/{veri.length}</b><span className="ipucu">Klavye: <kbd>B</kbd> <kbd>D</kbd> <kbd>S</kbd> <kbd>Z</kbd> etiketle ve geç · <kbd>→</kbd> atla</span></div>
      <div className="satir small" style={{ margin: "6px 0 10px" }}><b>{h.ders}</b> {h.konu} · {h.kaynak} {h.soru_no ? `· soru ${h.soru_no}` : ""} · senin <b className="durum-kotu">{h.secilen || "boş"}</b> doğru <b className="durum-iyi">{h.dogru_cevap}</b></div>
      <SoruGorseli h={h} genislik={760} maxYukseklik={520} />
      <div style={{ marginTop: 12 }}><HizliEtiket h={h} guncellendi={(y) => y.etiket && setI(i + 1)} /></div>
      <div className="satir" style={{ marginTop: 12, justifyContent: "space-between" }}>
        <button className="btn" onClick={() => setI(Math.max(0, i - 1))}>← Önceki</button>
        <button className="btn" onClick={() => setI(i + 1)}>Atla →</button>
      </div>
    </div>
  );
}

/** "Yanlislarimi tek tek goster": cevap gizli, once kendin dusun, sonra ac. */
function Gezgin({ hatalar, ac }: { hatalar: any[]; ac: (id: number) => void }) {
  const [i, setI] = useState(0);
  const [goster, setGoster] = useState(false);
  const h = hatalar[i];
  useEffect(() => setGoster(false), [i]);
  useEffect(() => {
    const f = (e: KeyboardEvent) => {
      if ((e.target as HTMLElement).tagName === "INPUT") return;
      if (e.key === "ArrowRight") setI((x) => Math.min(hatalar.length - 1, x + 1));
      if (e.key === "ArrowLeft") setI((x) => Math.max(0, x - 1));
      if (e.key === " ") { e.preventDefault(); setGoster((g) => !g); }
    };
    window.addEventListener("keydown", f);
    return () => window.removeEventListener("keydown", f);
  }, [hatalar.length]);
  if (!h) return <Bos>Bu filtrede hata yok.</Bos>;
  return (
    <div className="kart">
      <div className="satir ayri">
        <div className="satir"><Etiket e={h.etiket} /><b>{h.ders}</b><span className="muted">{h.konu}</span></div>
        <span className="small muted">{i + 1}/{hatalar.length} · <kbd>←</kbd><kbd>→</kbd> gez, <kbd>boşluk</kbd> cevabı aç</span>
      </div>
      <div style={{ margin: "12px 0" }}><SoruGorseli h={h} genislik={800} maxYukseklik={560} /></div>
      {goster ? (
        <div className="yigin" style={{ display: "grid", gap: 8 }}>
          <div className="satir"><span>Senin: <b className="durum-kotu">{h.secilen || "boş"}</b></span><span>Doğru: <b className="durum-iyi">{h.dogru_cevap || "?"}</b></span><span className="muted small">{h.kaynak} {h.soru_no ? `#${h.soru_no}` : ""} · {guzelTarih(h.tarih)}</span></div>
          {h.neden && <div className="bilgi-kutu small"><b>O zaman neden çekici geldi:</b> {h.neden}</div>}
          {h.notlar && <div className="small">{h.notlar}</div>}
          {(h.kaliplar || []).length > 0 && <div className="satir">{h.kaliplar.map((k: string) => <span key={k} className="chip">{k}</span>)}</div>}
        </div>
      ) : <button className="btn" onClick={() => setGoster(true)}>Cevabı göster</button>}
      <div className="satir" style={{ marginTop: 14, justifyContent: "space-between" }}>
        <button className="btn" disabled={i === 0} onClick={() => setI(i - 1)}>← Önceki</button>
        <button className="btn hayalet" onClick={() => ac(h.id)}>Detay / düzenle</button>
        <button className="btn" disabled={i >= hatalar.length - 1} onClick={() => setI(i + 1)}>Sonraki →</button>
      </div>
    </div>
  );
}

export { EtiketSecici };
