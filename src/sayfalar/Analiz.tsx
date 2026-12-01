// Analiz: hata kaliplari, B/D/S/Z dagilimi, konu isi haritasi, sik analizi, haftalik trend, zincir.
import { useState } from "react";
import { guzelTarih, useApi } from "../api";
import { Bos, CizgiGrafik, git, IsiHaritasi, Stat, YatayBarlar, YiginBar, Yukleniyor } from "../ui";

const RENK: Record<string, string> = { B: "var(--B)", D: "var(--D)", "Ş": "var(--S)", Z: "var(--Z)", "?": "var(--line)" };

export default function Analiz() {
  const [donem, setDonem] = useState<string>("");
  const { veri: a } = useApi<any>("hata_analiz", donem ? { bas: donem } : {}, [donem]);
  const gecmis = useApi<any[]>("gun_gecmisi", { gun: 182 });
  const z = useApi<any>("zincir");
  if (!a) return <Yukleniyor />;
  const dersler: Record<string, Record<string, number>> = {};
  a.etiket_ders.forEach((r: any) => { (dersler[r.ders] ||= {})[r.etiket] = r.sayi; });
  const tekrarOran = a.tekrar.toplam ? Math.round(((a.tekrar.basarili || 0) / a.tekrar.toplam) * 100) : null;
  const harfler = Array.from(new Set([...Object.keys(a.sik.secilen), ...Object.keys(a.sik.isaretleme)])).sort();
  const gecmisAy = (g: number) => { const d = new Date(); d.setDate(d.getDate() - g); return d.toISOString().slice(0, 10); };
  return (
    <div className="ic yigin">
      <div className="ust">
        <div><h1>Analiz</h1><div className="muted small">Kalıp buradan çıkar. Debug ettiğin şey kalıcı olur.</div></div>
        <select value={donem} onChange={(e) => setDonem(e.target.value)}>
          <option value="">Tüm zamanlar</option><option value={gecmisAy(7)}>Son 7 gün</option><option value={gecmisAy(30)}>Son 30 gün</option><option value={gecmisAy(90)}>Son 3 ay</option>
        </select>
      </div>
      <div className="dort">
        <Stat etiket="Toplam hata" deger={a.toplam} alt={`${a.kapanan} kapandı`} />
        <Stat etiket="Tekrar başarısı" deger={tekrarOran != null ? `%${tekrarOran}` : "-"} alt={`${a.tekrar.toplam || 0} tekrar`} />
        <Stat etiket="Zincir" deger={`${z.veri?.zincir ?? "-"} gün`} alt={`en uzun ${z.veri?.en_uzun ?? "-"}`} />
        <Stat etiket="3 B uyarısı" deger={a.uc_b.length} renk={a.uc_b.length ? "var(--bad)" : undefined} alt="konu tekrar listesinde" />
      </div>
      {a.uc_b.length > 0 && (
        <div className="hata-kutu">
          <b>Aynı konudan 3+ bilgi hatası, tekrar listesine:</b>
          <div className="satir" style={{ marginTop: 6 }}>{a.uc_b.map((u: any) => <span key={u.ders + u.konu} className="chip tik" onClick={() => git("hatalar")}>{u.ders} / {u.konu}: {u.sayi}</span>)}</div>
        </div>
      )}
      <div className="iki">
        <div className="kart">
          <h2>Ders bazında B / D / Ş / Z</h2>
          {Object.keys(dersler).length === 0 && <Bos>Hata yok.</Bos>}
          <div style={{ display: "grid", gap: 10 }}>
            {Object.entries(dersler).map(([d, e]) => {
              const top = Object.values(e).reduce((x, y) => x + y, 0);
              return (
                <div key={d}>
                  <div className="satir ayri small"><b>{d}</b><span className="muted">{["B", "D", "Ş", "Z", "?"].filter((k) => e[k]).map((k) => `${k} ${e[k]}`).join(" · ")} · {top}</span></div>
                  <YiginBar parcalar={["B", "D", "Ş", "Z", "?"].map((k) => ({ ad: k, deger: e[k] || 0, renk: RENK[k] }))} />
                </div>
              );
            })}
          </div>
          <div className="satir small muted" style={{ marginTop: 10 }}>{["B bilgi", "D dikkat", "Ş şık", "Z zaman", "? etiketsiz"].map((x) => <span key={x} className="satir" style={{ gap: 4 }}><span className="renk-nokta" style={{ background: RENK[x[0]] }} />{x}</span>)}</div>
        </div>
        <div className="kart">
          <h2>En sık kalıplar</h2>
          <YatayBarlar veri={a.kaliplar.map((k: any) => ({ ad: k.kalip, deger: k.sayi }))} renk="var(--D)" />
        </div>
      </div>
      <div className="kart">
        <h2>Haftalık trend (son 8 hafta)</h2>
        <CizgiGrafik seriler={[
          { ad: "Toplam", noktalar: a.haftalar.map((h: any) => ({ x: h.hafta, y: h.toplam || 0 })), renk: "#64748b" },
          { ad: "B", noktalar: a.haftalar.map((h: any) => ({ x: h.hafta, y: h.b || 0 })), renk: "#7c3aed" },
          { ad: "D", noktalar: a.haftalar.map((h: any) => ({ x: h.hafta, y: h.d || 0 })), renk: "#ea580c" },
          { ad: "Ş", noktalar: a.haftalar.map((h: any) => ({ x: h.hafta, y: h.s || 0 })), renk: "#0891b2" },
        ]} yukseklik={180} />
      </div>
      <div className="iki">
        <div className="kart tablo-sar">
          <h2>Konu ısı haritası</h2>
          {a.konu.length === 0 ? <Bos>Veri yok.</Bos> : (
            <table className="tablo">
              <thead><tr><th>Ders / konu</th><th>Hata</th><th>B</th><th>D</th><th>Ş</th><th>Kapanan</th></tr></thead>
              <tbody>
                {a.konu.map((k: any) => {
                  const m = Math.max(...a.konu.map((x: any) => x.sayi));
                  return (
                    <tr key={k.ders + k.konu}>
                      <td><b>{k.ders}</b> <span className="small muted">{k.konu}</span></td>
                      <td><span style={{ display: "inline-block", minWidth: 30, padding: "1px 8px", borderRadius: 6, background: `color-mix(in srgb, var(--bad) ${Math.round((k.sayi / m) * 70) + 8}%, transparent)` }}>{k.sayi}</span></td>
                      <td>{k.b || ""}</td><td>{k.d || ""}</td><td>{k.s || ""}</td><td className="muted">{k.kapanan || ""}</td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          )}
        </div>
        <div className="kart">
          <h2>Şık analizi</h2>
          {harfler.length === 0 ? <Bos>Optik çözüm ya da şıklı hata yok.</Bos> : (
            <>
              <table className="tablo">
                <thead><tr><th>Şık</th><th>Yanlışta seçtiğin</th><th>Kaçırdığın doğru</th><th>Genel işaretleme</th><th>Anahtarda</th></tr></thead>
                <tbody>{harfler.map((h) => <tr key={h}><td><b>{h}</b></td><td>{a.sik.secilen[h] || 0}</td><td>{a.sik.kacan_dogru[h] || 0}</td><td>{a.sik.isaretleme[h] || 0}</td><td>{a.sik.anahtar[h] || 0}</td></tr>)}</tbody>
              </table>
              {a.sik.ciftler.length > 0 && <div className="satir small" style={{ marginTop: 8 }}>En sık karışan (doğru→senin): {a.sik.ciftler.map((c: any) => <span key={c.cift} className="chip">{c.cift} ×{c.sayi}</span>)}</div>}
              {a.sik.yorum.map((y: string) => <div key={y} className="uyari-kutu small" style={{ marginTop: 8 }}>{y}</div>)}
            </>
          )}
        </div>
      </div>
      <div className="iki">
        <div className="kart">
          <h2>İnatçı hatalar (2+ kez tekrar kaçırdın)</h2>
          {a.inatci.length === 0 ? <Bos>Yok. </Bos> : <div className="liste">{a.inatci.map((h: any) => (
            <div key={h.id} className="satir ayri small" style={{ cursor: "pointer" }} onClick={() => git("hatalar", { id: h.id })}>
              <span><b>{h.ders}</b> {h.konu} · {h.kaynak} {h.soru_no ? `#${h.soru_no}` : ""}</span><span className="durum-kotu">{h.basarisiz}✗</span>
            </div>
          ))}</div>}
        </div>
        <div className="kart">
          <h2>Kaynak dağılımı</h2>
          <YatayBarlar veri={a.kaynak.map((k: any) => ({ ad: k.kaynak, deger: k.sayi }))} />
        </div>
      </div>
      <div className="kart">
        <h2>Son 6 ay</h2>
        <div style={{ overflowX: "auto" }}>{gecmis.veri && <IsiHaritasi gunler={gecmis.veri} />}</div>
        <div className="small muted" style={{ marginTop: 6 }}>Açık gün: {gecmis.veri?.filter((g) => g.dolu).length}/{gecmis.veri?.length} · ilk kayıt {guzelTarih(gecmis.veri?.find((g) => g.dolu)?.tarih)}</div>
      </div>
    </div>
  );
}
