// Kural kartlari: once yaz (aktif hatirlama), sonra karsilastir, kendini puanla. Leitner kutulari.
import { useEffect, useState } from "react";
import { api, degisti, guzelTarih, useApi } from "../api";
import { useAyar } from "../App";
import { Bos, Modal, Sekmeler, useIs, Yukleniyor } from "../ui";

export default function Kartlar() {
  const [sekme, setSekme] = useState("calis");
  const ist = useApi<any>("kart_istatistik");
  return (
    <div className="ic yigin">
      <div className="ust">
        <div><h1>Kural kartları</h1><div className="muted small">Önce kitaba bakmadan yaz, sonra karşılaştır. Bildiklerin kutu atlar, bilemediklerin yarın gelir.</div></div>
        {ist.veri && <div className="satir small">{ist.veri.kutular.map((k: any) => <span key={k.kutu} className="chip">Kutu {k.kutu}: {k.sayi}</span>)}</div>}
      </div>
      <Sekmeler sekmeler={[["calis", `Bugün (${ist.veri?.bugun ?? 0})`], ["tema", "Tema tekrarı"], ["liste", `Tüm kartlar (${ist.veri?.toplam ?? 0})`]]} aktif={sekme} sec={setSekme} />
      {sekme === "calis" && <Calis istek={{}} bitti={ist.yenile} />}
      {sekme === "tema" && <TemaSec temalar={ist.veri?.temalar || []} />}
      {sekme === "liste" && <Liste />}
    </div>
  );
}

function TemaSec({ temalar }: { temalar: any[] }) {
  const [tema, setTema] = useState<string | null>(null);
  if (tema) return <div><button className="btn kucuk" onClick={() => setTema(null)}>← Temalar</button><div style={{ marginTop: 10 }}><Calis istek={{ tema, hepsi: true, karisik: true }} bitti={() => {}} /></div></div>;
  return (
    <div className="izgara">
      {temalar.map((t) => (
        <button key={t.tema + t.ders} className="kart" style={{ textAlign: "left", cursor: "pointer" }} onClick={() => setTema(t.tema)}>
          <b>{t.tema}</b><div className="small muted">{t.ders || "-"} · {t.sayi} kart · hepsi karışık</div>
        </button>
      ))}
      {temalar.length === 0 && <Bos>Kart yok.</Bos>}
    </div>
  );
}

function Calis({ istek, bitti }: { istek: any; bitti: () => void }) {
  const { veri } = useApi<any[]>("kartlar_bugun", istek, [JSON.stringify(istek)]);
  const is = useIs();
  const [i, setI] = useState(0);
  const [yazi, setYazi] = useState("");
  const [acik, setAcik] = useState(false);
  const k = veri?.[i];
  useEffect(() => { setYazi(""); setAcik(false); }, [i]);
  const puanla = async (p: number) => {
    await is(() => api("kart_puanla", { id: k.id, puan: p, yazilan: yazi || null }));
    setI(i + 1);
    degisti();
    bitti();
  };
  useEffect(() => {
    const f = (e: KeyboardEvent) => {
      if (!k || (e.target as HTMLElement).tagName === "TEXTAREA") {
        if (e.key === "Enter" && e.ctrlKey) setAcik(true);
        return;
      }
      if (!acik && (e.key === " " || e.key === "Enter")) { e.preventDefault(); setAcik(true); }
      else if (acik && /^[0-3]$/.test(e.key)) puanla(Number(e.key));
    };
    window.addEventListener("keydown", f);
    return () => window.removeEventListener("keydown", f);
  });
  if (!veri) return <Yukleniyor />;
  if (!k) return <div className="kart"><Bos>{veri.length ? `${veri.length} kart bitti. ✓` : "Bugün günü gelen kart yok."}</Bos></div>;
  return (
    <div className="kart" style={{ maxWidth: 760 }}>
      <div className="satir ayri small muted"><span>{k.ders} · {k.konu} · kutu {k.kutu}</span><span>{i + 1}/{veri.length}</span></div>
      <div className="kart-yuz">{k.on_yuz}</div>
      {!acik ? (
        <>
          <textarea rows={3} placeholder="Önce yaz: kuralı / cevabı kendi cümlelerinle (Ctrl+Enter ile aç)" value={yazi} onChange={(e) => setYazi(e.target.value)} autoFocus />
          <div className="satir" style={{ justifyContent: "center", marginTop: 10 }}><button className="btn ana-btn" onClick={() => setAcik(true)}>Cevabı göster</button></div>
        </>
      ) : (
        <div className="yigin">
          {yazi && <div className="bilgi-kutu small"><b>Senin yazdığın:</b> {yazi}</div>}
          <div className="kart" style={{ background: "var(--panel2)", whiteSpace: "pre-wrap" }}>
            <b>{k.arka || "(arka yüz boş)"}</b>
            {k.neden && <div className="small" style={{ marginTop: 8 }}><b>Neden:</b> {k.neden}</div>}
            {k.sik_hata && <div className="small durum-kotu" style={{ marginTop: 4 }}><b>Sık hata:</b> {k.sik_hata}</div>}
          </div>
          <div className="satir" style={{ justifyContent: "center" }}>
            <button className="btn" onClick={() => puanla(0)}>0 · Bilemedim</button>
            <button className="btn" onClick={() => puanla(1)}>1 · Zor</button>
            <button className="btn" onClick={() => puanla(2)}>2 · İyi</button>
            <button className="btn" onClick={() => puanla(3)}>3 · Kolay</button>
          </div>
        </div>
      )}
    </div>
  );
}

function Liste() {
  const { ayar } = useAyar();
  const { veri, yenile } = useApi<any[]>("liste", { tablo: "kart", sirala: "ders, tema, id" });
  const [f, setF] = useState<any>(null);
  const is = useIs();
  if (!veri) return <Yukleniyor />;
  return (
    <div className="yigin">
      <button className="btn ana-btn" onClick={() => setF({ kutu: 1 })}>+ Kart</button>
      <div className="kart tablo-sar">
        <table className="tablo">
          <thead><tr><th>Ders / tema</th><th>Ön yüz</th><th>Kutu</th><th>Sonraki</th></tr></thead>
          <tbody>
            {veri.map((k) => (
              <tr key={k.id} onClick={() => setF(k)} style={{ cursor: "pointer" }}>
                <td className="small"><b>{k.ders}</b><div className="muted">{k.tema || k.konu}</div></td>
                <td>{k.on_yuz}</td><td>{k.kutu}</td><td className="small">{guzelTarih(k.sonraki)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {f && (
        <Modal baslik={f.id ? "Kartı düzenle" : "Yeni kart"} kapat={() => setF(null)}>
          <div className="form-izgara">
            <label className="alan">Ders<select value={f.ders || ""} onChange={(e) => setF({ ...f, ders: e.target.value })}><option value="">-</option>{(ayar?.dersler || []).map((d: string) => <option key={d}>{d}</option>)}</select></label>
            <label className="alan">Konu<input type="text" value={f.konu || ""} onChange={(e) => setF({ ...f, konu: e.target.value })} /></label>
            <label className="alan">Tema<input type="text" value={f.tema || ""} onChange={(e) => setF({ ...f, tema: e.target.value })} placeholder="ör. Tema 1 Sayılar" /></label>
          </div>
          <label className="alan" style={{ marginTop: 8 }}>Ön yüz<textarea rows={2} value={f.on_yuz || ""} onChange={(e) => setF({ ...f, on_yuz: e.target.value })} /></label>
          <label className="alan" style={{ marginTop: 8 }}>Arka yüz (kural)<textarea rows={3} value={f.arka || ""} onChange={(e) => setF({ ...f, arka: e.target.value })} /></label>
          <label className="alan" style={{ marginTop: 8 }}>Neden böyle<textarea rows={2} value={f.neden || ""} onChange={(e) => setF({ ...f, neden: e.target.value })} /></label>
          <label className="alan" style={{ marginTop: 8 }}>Sık hata<input type="text" value={f.sik_hata || ""} onChange={(e) => setF({ ...f, sik_hata: e.target.value })} /></label>
          <div className="satir ayri" style={{ marginTop: 14 }}>
            {f.id ? <button className="btn tehlike" onClick={async () => { await is(() => api("sil", { tablo: "kart", id: f.id })); setF(null); yenile(); }}>Sil</button> : <span />}
            <button className="btn ana-btn" disabled={!f.on_yuz} onClick={async () => {
              const veri = { ...f, sonraki: f.sonraki || new Date().toISOString().slice(0, 10), olusturma: f.olusturma || new Date().toISOString() };
              if (await is(() => api("kaydet", { tablo: "kart", veri }), "Kaydedildi")) { setF(null); yenile(); }
            }}>Kaydet</button>
          </div>
        </Modal>
      )}
    </div>
  );
}
