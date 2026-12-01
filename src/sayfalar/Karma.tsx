// Yanlislardan deneme: hata defterindeki sorulardan sureli karma deneme.
import { useEffect, useState } from "react";
import { api, degisti, guzelTarih, sure, useApi, yuvarla } from "../api";
import { useAyar } from "../App";
import { Bos, Etiket, git, SoruGorseli, useIs, Yukleniyor } from "../ui";

export default function Karma({ p }: { p: any }) {
  if (p.id) return <KarmaCoz id={Number(p.id)} />;
  return <KarmaListe />;
}

function KarmaListe() {
  const { ayar } = useAyar();
  const is = useIs();
  const { veri } = useApi<any[]>("karma_liste");
  const kaliplar = useApi<any[]>("liste", { tablo: "kalip", sirala: "ad" });
  const [f, setF] = useState<any>({ adet: 20, oncelik: "zayif", sadece_gorselli: true, sadece_aktif: true });
  const olustur = async () => {
    const filtre: any = { sadece_gorselli: f.sadece_gorselli, sadece_aktif: f.sadece_aktif };
    ["ders", "etiket", "kalip", "konu"].forEach((k) => f[k] && (filtre[k] = f[k]));
    const r: any = await is(() => api("karma_olustur", { adet: Number(f.adet), oncelik: f.oncelik, sure_dk: f.sure_dk ? Number(f.sure_dk) : undefined, filtre }));
    if (r) git("karma", { id: r.id });
  };
  return (
    <div className="ic yigin">
      <div><h1>Yanlışlardan deneme</h1><div className="muted small">Hata defterindeki sorulardan süreli karma deneme. Doğru çözdüğün soru tekrar seviyesi atlar, yanlışlar yarın yeniden gelir.</div></div>
      <div className="kart">
        <h2>Yeni karma deneme</h2>
        <div className="form-izgara">
          <label className="alan">Soru sayısı<input type="number" value={f.adet} onChange={(e) => setF({ ...f, adet: e.target.value })} /></label>
          <label className="alan">Süre (dk, boş = soru×1.5)<input type="number" value={f.sure_dk || ""} onChange={(e) => setF({ ...f, sure_dk: e.target.value })} /></label>
          <label className="alan">Ders<select value={f.ders || ""} onChange={(e) => setF({ ...f, ders: e.target.value })}><option value="">Hepsi</option>{(ayar?.dersler || []).map((d: string) => <option key={d}>{d}</option>)}</select></label>
          <label className="alan">Etiket<select value={f.etiket || ""} onChange={(e) => setF({ ...f, etiket: e.target.value })}><option value="">Hepsi</option><option>B</option><option>D</option><option>Ş</option><option>Z</option></select></label>
          <label className="alan">Kalıp<select value={f.kalip || ""} onChange={(e) => setF({ ...f, kalip: e.target.value })}><option value="">Hepsi</option>{(kaliplar.veri || []).map((k) => <option key={k.id}>{k.ad}</option>)}</select></label>
          <label className="alan">Öncelik<select value={f.oncelik} onChange={(e) => setF({ ...f, oncelik: e.target.value })}><option value="zayif">En zayıflar (çok kaçanlar)</option><option value="gunu_gelen">Günü gelenler</option><option value="rastgele">Rastgele</option></select></label>
        </div>
        <div className="satir" style={{ marginTop: 10 }}>
          <label className="satir small"><input type="checkbox" checked={f.sadece_aktif} onChange={(e) => setF({ ...f, sadece_aktif: e.target.checked })} />Sadece aktif (kapananları alma)</label>
          <label className="satir small"><input type="checkbox" checked={f.sadece_gorselli} onChange={(e) => setF({ ...f, sadece_gorselli: e.target.checked })} />Sadece görseli olanlar</label>
          <button className="btn ana-btn" style={{ marginLeft: "auto" }} onClick={olustur}>Oluştur ve başla</button>
        </div>
      </div>
      <div className="kart">
        <h2>Geçmiş</h2>
        {!veri ? <Yukleniyor /> : veri.length === 0 ? <Bos>Henüz karma deneme yok.</Bos> : (
          <table className="tablo">
            <thead><tr><th>Ad</th><th>Soru</th><th>Sonuç</th><th></th></tr></thead>
            <tbody>
              {veri.map((k) => (
                <tr key={k.id}>
                  <td>{k.ad}<div className="small muted">{guzelTarih(k.tarih)}</div></td><td>{k.adet}</td>
                  <td>{k.bitti ? <>{k.sonuc?.dogru}D {k.sonuc?.yanlis}Y {k.sonuc?.bos}B · <b>{yuvarla(k.sonuc?.net)} net</b></> : <span className="durum-uyari">yarım</span>}</td>
                  <td><button className="btn kucuk" onClick={() => git("karma", { id: k.id })}>{k.bitti ? "Gör" : "Devam"}</button></td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}

function KarmaCoz({ id }: { id: number }) {
  const { veri: k, yenile } = useApi<any>("karma_detay", { id }, [id]);
  const is = useIs();
  const [cevap, setCevap] = useState<Record<string, string>>({});
  const [kendi, setKendi] = useState<Record<string, boolean>>({});
  const [gecen, setGecen] = useState(0);
  const [sonuc, setSonuc] = useState<any>(null);
  useEffect(() => {
    if (!k || k.bitti) return;
    const t = setInterval(() => setGecen((g) => g + 1), 1000);
    return () => clearInterval(t);
  }, [k?.id, k?.bitti]);
  if (!k) return <Yukleniyor />;
  const kalan = k.sure_dk * 60 - gecen;
  const s = sonuc || (k.bitti ? k.sonuc : null);
  const liste = new Map<number, any>((s?.liste || []).map((x: any) => [x.hata_id, x]));
  const bitir = async () => {
    if (!confirm("Karma deneme bitirilsin mi?")) return;
    const r = await is(() => api("karma_bitir", { id, cevaplar: cevap, kendi, sure_sn: gecen }));
    if (r) { setSonuc(r); degisti(); yenile(); }
  };
  return (
    <div className="ic yigin" style={{ maxWidth: 960 }}>
      <div className="ust">
        <div><a href="#/karma" className="small">← Karma denemeler</a><h1>{k.ad}</h1><div className="small muted">{k.hatalar.length} soru · {k.sure_dk} dk</div></div>
        {!s ? (
          <div className="satir">
            <div className="big mono" style={{ fontSize: 26, color: kalan < 0 ? "var(--bad)" : undefined }}>{kalan < 0 ? "+" : ""}{sure(Math.abs(kalan))}</div>
            <button className="btn ana-btn" onClick={bitir}>Bitir</button>
          </div>
        ) : (
          <div className="kart" style={{ padding: "8px 16px" }}><b>{s.dogru}D {s.yanlis}Y {s.bos}B</b> · <span className="big" style={{ fontSize: 22 }}>{yuvarla(s.net)} net</span></div>
        )}
      </div>
      {s && s.dersler?.length > 0 && (
        <div className="satir">{s.dersler.map((d: any) => <span key={d.ders} className="chip">{d.ders}: {d.dogru}/{d.dogru + d.yanlis + d.bos}</span>)}</div>
      )}
      {k.hatalar.map((h: any, i: number) => {
        const r = liste.get(h.id);
        const harfler = "ABCDE".slice(0, h.sik_sayisi || 5).split("");
        return (
          <div key={h.id} className="kart">
            <div className="satir ayri small" style={{ marginBottom: 8 }}>
              <div className="satir"><b>{i + 1}.</b><Etiket e={h.etiket} /><span>{h.ders}</span><span className="muted">{h.konu}</span></div>
              {r && <b className={r.sonuc ? "durum-iyi" : "durum-kotu"}>{r.sonuc ? "✓ doğru" : r.sonuc === false ? "✗ yanlış" : "boş"}</b>}
            </div>
            <SoruGorseli h={h} genislik={760} maxYukseklik={480} />
            <div className="satir" style={{ marginTop: 10 }}>
              {h.dogru_cevap ? harfler.map((x) => (
                <button key={x} disabled={!!s} className={"sik" + (cevap[h.id] === x || r?.secilen === x ? " secili" : "") + (s && x === h.dogru_cevap ? " dogru" : "") + (s && r?.secilen === x && x !== h.dogru_cevap ? " yanlis" : "")}
                  onClick={() => setCevap((c) => { const n = { ...c }; if (n[h.id] === x) delete n[h.id]; else n[h.id] = x; return n; })}>{x}</button>
              )) : (
                <>
                  <span className="small muted">Cevap kayıtlı değil:</span>
                  <button disabled={!!s} className={"btn kucuk" + (kendi[h.id] === true ? " secili" : "")} onClick={() => setKendi({ ...kendi, [h.id]: true })}>Çözdüm</button>
                  <button disabled={!!s} className={"btn kucuk" + (kendi[h.id] === false ? " secili" : "")} onClick={() => setKendi({ ...kendi, [h.id]: false })}>Çözemedim</button>
                </>
              )}
              {s && h.neden && <span className="small muted">· ilk seferde: {h.neden}</span>}
            </div>
          </div>
        );
      })}
      {!s && <button className="btn ana-btn buyuk" onClick={bitir}>Bitir ve puanla</button>}
    </div>
  );
}
