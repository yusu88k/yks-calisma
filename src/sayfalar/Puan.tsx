// Puan ve siralama hesaplayici + senaryo karsilastirma. Katsayilar ayarlardan.
import { useEffect, useState } from "react";
import { api, useApi, yuvarla } from "../api";
import { useAyar } from "../App";
import { git, useIs, Yukleniyor } from "../ui";

const ALANLAR: [string, string, number][] = [
  ["tyt_turkce", "TYT Türkçe", 40], ["tyt_sosyal", "TYT Sosyal", 20], ["tyt_mat", "TYT Matematik", 40], ["tyt_fen", "TYT Fen", 20],
  ["ayt_mat", "AYT Matematik", 40], ["ayt_fizik", "AYT Fizik", 14], ["ayt_kimya", "AYT Kimya", 13], ["ayt_biyoloji", "AYT Biyoloji", 13],
];

const VARSAYILAN_SENARYO = [
  { ad: "TYT 79 + AYT 44 (plan)", netler: { tyt_turkce: 30, tyt_sosyal: 16, tyt_mat: 25, tyt_fen: 8, ayt_mat: 21, ayt_fizik: 7, ayt_kimya: 7, ayt_biyoloji: 9 } },
  { ad: "TYT 75 + AYT 46", netler: { tyt_turkce: 29, tyt_sosyal: 15, tyt_mat: 24, tyt_fen: 7, ayt_mat: 23, ayt_fizik: 7, ayt_kimya: 7, ayt_biyoloji: 9 } },
];

export default function Puan() {
  const { ayar } = useAyar();
  const guncel = useApi<any>("guncel_netler");
  const is = useIs();
  const [netler, setNetler] = useState<Record<string, number>>(ayar?.hedef_netler || {});
  const [obp, setObp] = useState<number>(ayar?.obp || 0);
  const [sonuc, setSonuc] = useState<any>(null);
  const [senaryolar, setSenaryolar] = useState<any[]>(() => { try { return JSON.parse(localStorage.getItem("senaryolar") || "") } catch { return VARSAYILAN_SENARYO; } });
  const [ssonuc, setSsonuc] = useState<any[]>([]);
  useEffect(() => { api("puan_hesapla", { netler, obp }).then(setSonuc).catch(() => {}); }, [JSON.stringify(netler), obp]);
  useEffect(() => {
    try { localStorage.setItem("senaryolar", JSON.stringify(senaryolar)); } catch { /* bos */ }
    api<any[]>("puan_senaryolar", { senaryolar: senaryolar.map((s) => ({ ...s, obp })) }).then(setSsonuc).catch(() => {});
  }, [JSON.stringify(senaryolar), obp]);
  if (!sonuc) return <Yukleniyor />;
  return (
    <div className="ic yigin">
      <div><h1>Puan ve sıralama</h1><div className="muted small">{ayar?.katsayilar?.yil} katsayılarıyla SAY tahmini. Katsayıları Ayarlar'dan her yıl güncelle.</div></div>
      <div className="uyari-kutu small">{sonuc.uyari}</div>
      <div className="iki">
        <div className="kart">
          <div className="satir ayri"><h2>Netler</h2>
            <div className="satir">
              <button className="btn kucuk" onClick={() => setNetler(ayar?.hedef_netler || {})}>Hedef netler</button>
              <button className="btn kucuk" onClick={() => guncel.veri && setNetler(guncel.veri.netler)} title={guncel.veri?.kaynak?.map((k: any) => k.ad).join(", ")}>Son denemeler</button>
            </div>
          </div>
          <table className="tablo">
            <tbody>
              {ALANLAR.map(([k, ad, maks]) => (
                <tr key={k}>
                  <td>{ad}</td>
                  <td><input type="number" step="0.25" min={0} max={maks} value={netler[k] ?? ""} onChange={(e) => setNetler({ ...netler, [k]: Number(e.target.value) })} style={{ width: 80 }} /></td>
                  <td className="small muted">× {ayar?.katsayilar?.[k]} = {sonuc.katkilar[k]}</td>
                  <td className="small muted">hedef {ayar?.hedef_netler?.[k] ?? "-"}{guncel.veri?.netler?.[k] != null ? ` · son ${guncel.veri.netler[k]}` : ""}</td>
                </tr>
              ))}
              <tr><td>OBP</td><td><input type="number" value={obp} onChange={(e) => setObp(Number(e.target.value))} style={{ width: 80 }} /></td><td className="small muted">× {ayar?.katsayilar?.obp_katsayi} = {sonuc.obp_katki}</td><td className="small muted">diploma notu × 5</td></tr>
            </tbody>
          </table>
        </div>
        <div className="yigin">
          <div className="dort" style={{ gridTemplateColumns: "1fr 1fr" }}>
            <div className="kart"><div className="small muted">Ham SAY</div><div className="big">{yuvarla(sonuc.ham_say)}</div><div className="small muted">TYT {yuvarla(sonuc.tyt_net)} + AYT {yuvarla(sonuc.ayt_net)} net</div></div>
            <div className="kart"><div className="small muted">Yerleştirme</div><div className="big" style={{ color: sonuc.hedefe_fark <= 0 ? "var(--ok)" : undefined }}>{yuvarla(sonuc.yerlestirme)}</div><div className="small muted">hedef {sonuc.hedef_puan}</div></div>
          </div>
          <div className="kart">
            {sonuc.hedefe_fark > 0 ? (
              <>
                <h2>Hedefe {yuvarla(sonuc.hedefe_fark)} puan var</h2>
                <div className="small">Bu farkı kapatmak için yaklaşık: <b>{sonuc.gereken.ayt_mat_net}</b> AYT mat neti <span className="muted">ya da</span> <b>{sonuc.gereken.ayt_fen_net}</b> AYT fen neti <span className="muted">ya da</span> <b>{sonuc.gereken.tyt_net}</b> TYT neti.</div>
                <div className="small muted" style={{ marginTop: 6 }}>1 AYT mat neti ≈ {yuvarla((ayar?.katsayilar?.ayt_mat || 3) / (ayar?.katsayilar?.tyt_mat || 1.32), 1)} TYT neti. TYT taban, AYT kaldıraç.</div>
              </>
            ) : <h2 className="durum-iyi">Hedef puanın üstündesin (+{yuvarla(-sonuc.hedefe_fark)}). ✓</h2>}
            {sonuc.sira_tahmini && <div style={{ marginTop: 8 }}>Tahmini sıra: <b>~{Number(sonuc.sira_tahmini).toLocaleString("tr-TR")}</b></div>}
            {!sonuc.sira_tahmini && <div className="small muted" style={{ marginTop: 8 }}>Sıralama tahmini için Ayarlar → puan-sıra tablosuna en az 2 nokta gir.</div>}
          </div>
          <div className="kart">
            <h2>Hedef bölümler</h2>
            <table className="tablo">
              <tbody>
                {(sonuc.hedef_bolumler || []).map((b: any) => (
                  <tr key={b.ad}><td>{b.ad}{b.kontenjan ? <span className="small muted"> · {b.kontenjan} kişi</span> : null}</td><td><b>{Number(b.taban_sira).toLocaleString("tr-TR")}</b></td>
                    <td className="small">{sonuc.sira_tahmini ? (sonuc.sira_tahmini <= b.taban_sira ? <span className="durum-iyi">yetişir</span> : <span className="durum-kotu">{Number(sonuc.sira_tahmini - b.taban_sira).toLocaleString("tr-TR")} sıra geride</span>) : ""}</td></tr>
                ))}
              </tbody>
            </table>
            {(sonuc.hedef_bolumler || [])[0]?.gecmis && <div className="small muted" style={{ marginTop: 6 }}>Geçmiş: {Object.entries(sonuc.hedef_bolumler[0].gecmis).map(([y, s]: any) => `${y}: ${Number(s).toLocaleString("tr-TR")}`).join(" · ")}. Küçük kontenjan, çok oynak.</div>}
          </div>
        </div>
      </div>
      <div className="kart tablo-sar">
        <div className="satir ayri"><h2>Senaryo karşılaştırma</h2><button className="btn kucuk" onClick={() => setSenaryolar([...senaryolar, { ad: "Yeni senaryo", netler: { ...netler } }])}>+ mevcut netlerden senaryo</button></div>
        <table className="tablo">
          <thead><tr><th>Senaryo</th>{ALANLAR.map(([k, ad]) => <th key={k} className="small">{ad.replace("Matematik", "Mat")}</th>)}<th>Yerleştirme</th><th></th></tr></thead>
          <tbody>
            {senaryolar.map((s, i) => (
              <tr key={i}>
                <td><input type="text" value={s.ad} onChange={(e) => setSenaryolar(senaryolar.map((x, j) => (j === i ? { ...x, ad: e.target.value } : x)))} style={{ width: 170 }} /></td>
                {ALANLAR.map(([k]) => <td key={k}><input type="number" step="0.25" value={s.netler[k] ?? ""} onChange={(e) => setSenaryolar(senaryolar.map((x, j) => (j === i ? { ...x, netler: { ...x.netler, [k]: Number(e.target.value) } } : x)))} style={{ width: 54 }} /></td>)}
                <td><b>{yuvarla(ssonuc[i]?.yerlestirme)}</b><div className="small muted">TYT {yuvarla(ssonuc[i]?.tyt_net, 1)} / AYT {yuvarla(ssonuc[i]?.ayt_net, 1)}</div></td>
                <td><button className="btn hayalet kucuk" onClick={() => setSenaryolar(senaryolar.filter((_, j) => j !== i))}>✕</button></td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <button className="btn kucuk" onClick={() => git("ayarlar")}>Katsayıları / hedefleri düzenle →</button>
    </div>
  );
}
