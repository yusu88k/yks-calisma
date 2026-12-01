// Gunu gelen hatalarin tekrar seansi: cevap gizli, sik sec ya da cozdum/cozemedim.
import { useEffect, useRef, useState } from "react";
import { api, degisti, guzelTarih, useApi } from "../api";
import { Bos, Etiket, git, SoruGorseli, useIs, Yukleniyor } from "../ui";

export default function Tekrar() {
  const { veri } = useApi<any[]>("hatalar", { filtre: { gunu_gelen: true, sirala: "tekrar", limit: 300 } });
  const [liste, setListe] = useState<any[] | null>(null);
  const [i, setI] = useState(0);
  const [secim, setSecim] = useState<string | null>(null);
  const [sonuc, setSonuc] = useState<boolean | null>(null);
  const [ozet, setOzet] = useState({ ok: 0, no: 0 });
  const bas = useRef(Date.now());
  const is = useIs();
  useEffect(() => { if (veri && !liste) setListe(veri); }, [veri]);
  const h = liste?.[i];
  useEffect(() => { setSecim(null); setSonuc(null); bas.current = Date.now(); }, [i]);
  const kaydet = async (ok: boolean, sc?: string) => {
    setSonuc(ok);
    setOzet((o) => ({ ok: o.ok + (ok ? 1 : 0), no: o.no + (ok ? 0 : 1) }));
    await is(() => api("hata_tekrar_sonuc", { id: h.id, sonuc: ok, secilen: sc, sure_sn: Math.round((Date.now() - bas.current) / 1000) }));
    degisti();
  };
  const sec = (x: string) => {
    if (sonuc != null) return;
    setSecim(x);
    kaydet(x === h.dogru_cevap, x);
  };
  useEffect(() => {
    const f = (e: KeyboardEvent) => {
      if (!h) return;
      if (sonuc == null && h.dogru_cevap && /^[a-e]$/i.test(e.key)) sec(e.key.toUpperCase());
      if (sonuc != null && (e.key === "Enter" || e.key === "ArrowRight")) setI(i + 1);
    };
    window.addEventListener("keydown", f);
    return () => window.removeEventListener("keydown", f);
  });
  if (!liste) return <Yukleniyor />;
  if (!h) {
    return (
      <div className="ic yigin">
        <h1>Tekrar</h1>
        <div className="kart">
          {liste.length === 0 ? <Bos>Bugün günü gelen hata yok. ✓<br /><span className="small">İstersen yanlışlardan karma deneme çöz.</span></Bos> : (
            <Bos><div className="big">{ozet.ok}/{liste.length}</div>tekrar tamam. {ozet.no > 0 ? `${ozet.no} soru yarın yeniden gelecek.` : "Hepsini çözdün. "}</Bos>
          )}
          <div className="satir" style={{ justifyContent: "center" }}>
            <button className="btn" onClick={() => git("karma")}>Karma deneme</button>
            <button className="btn" onClick={() => git("kartlar")}>🃏 Kural kartları</button>
            <button className="btn" onClick={() => git("bugun")}>Bugün</button>
          </div>
        </div>
      </div>
    );
  }
  const harfler = "ABCDE".slice(0, h.sik_sayisi || 5).split("");
  return (
    <div className="ic yigin" style={{ maxWidth: 900 }}>
      <div className="ust">
        <div><h1>Tekrar</h1><div className="muted small">{i + 1}/{liste.length} · ✓ {ozet.ok} · ✗ {ozet.no}</div></div>
        <div className="satir small"><Etiket e={h.etiket} /><b>{h.ders}</b><span className="muted">{h.konu}</span></div>
      </div>
      <div className="kart">
        <div className="small muted" style={{ marginBottom: 8 }}>{h.kaynak} {h.soru_no ? `· soru ${h.soru_no}` : ""} · ilk hata {guzelTarih(h.tarih)} · {h.tekrar_sayisi} tekrar ({h.basarisiz} başarısız)</div>
        <SoruGorseli h={h} genislik={820} maxYukseklik={560} />
        <hr />
        {h.dogru_cevap ? (
          <div className="satir" style={{ justifyContent: "center", gap: 10 }}>
            {harfler.map((x) => (
              <button key={x} className={"sik" + (sonuc != null && x === h.dogru_cevap ? " dogru" : sonuc === false && x === secim ? " yanlis" : "")} style={{ width: 48, height: 48, fontSize: 17 }} onClick={() => sec(x)}>{x}</button>
            ))}
          </div>
        ) : sonuc == null && (
          <div className="satir" style={{ justifyContent: "center" }}>
            <span className="small muted">Bu sorunun cevabı kayıtlı değil. Kendin değerlendir:</span>
            <button className="btn" onClick={() => kaydet(true)}>✓ Çözebildim</button>
            <button className="btn" onClick={() => kaydet(false)}>✗ Çözemedim</button>
          </div>
        )}
        {sonuc != null && (
          <div className="yigin" style={{ marginTop: 12, display: "grid", gap: 8 }}>
            <div className={sonuc ? "iyi-kutu" : "hata-kutu"}>
              {sonuc ? "Doğru. Sonraki tekrar daha ileri bir tarihe kaydı." : `Yanlış. Doğru cevap ${h.dogru_cevap || "?"}. Yarın yeniden gelecek.`}
              {!sonuc && h.secilen && secim === h.secilen && <b> İlk seferdeki şıkkı ({h.secilen}) yine seçtin, bu bir kalıp.</b>}
            </div>
            {h.neden && <div className="bilgi-kutu small"><b>İlk seferde neden çekici gelmişti:</b> {h.neden}</div>}
            {(h.kaliplar || []).length > 0 && <div className="satir">{h.kaliplar.map((k: string) => <span key={k} className="chip">{k}</span>)}</div>}
            <div className="satir" style={{ justifyContent: "flex-end" }}><button className="btn ana-btn" onClick={() => setI(i + 1)}>Sonraki → <kbd>Enter</kbd></button></div>
          </div>
        )}
      </div>
    </div>
  );
}
