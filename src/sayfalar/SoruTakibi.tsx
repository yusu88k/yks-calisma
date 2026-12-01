// Soru takibi: paragraf fasikulu, test, konu tarama... Dogru/yanlisi 10 saniyede gir, grafikle izle.
import { useEffect, useMemo, useRef, useState } from "react";
import { api, degisti, guzelTarih, useApi, yuvarla } from "../api";
import { useAyar } from "../App";
import { Bos, CizgiGrafik, RENKLER, Sekmeler, useBildir, useIs, Yukleniyor } from "../ui";

const SON_KEY = "soru_kaydi_son";

export default function SoruTakibi() {
  const { ayar } = useAyar();
  const is = useIs();
  const bildir = useBildir();
  const kaynaklar = useApi<any[]>("kaynaklar", { hepsi: true });
  const [gun, setGun] = useState(90);
  const oz = useApi<any>("soru_kaydi_ozet", { gun }, [gun]);
  const [olcu, setOlcu] = useState<"yuzde" | "net">("yuzde");
  const son = useMemo(() => { try { return JSON.parse(localStorage.getItem(SON_KEY) || "{}"); } catch { return {}; } }, []);
  const [f, setF] = useState<any>({ ders: son.ders || "Paragraf", kaynak_id: son.kaynak_id || "", soru: son.soru ?? 30, dogru: "", yanlis: "", sure_dk: "", ilerleme: son.ilerleme ?? true });
  const dogruRef = useRef<HTMLInputElement>(null);
  useEffect(() => { dogruRef.current?.focus(); }, []);

  const dersler: string[] = ayar?.dersler || [];
  const uygunKaynak = (kaynaklar.veri || []).filter((k) => !f.ders || k.ders === f.ders || (f.ders === "Paragraf" && k.ders === "Türkçe"));
  const dogru = Number(f.dogru || 0), yanlis = Number(f.yanlis || 0);
  const soru = f.soru === "" || f.soru == null ? dogru + yanlis : Number(f.soru);
  const bos = Math.max(0, soru - dogru - yanlis);
  const hatali = dogru + yanlis > soru;
  const ceza = oz.veri?.ceza || 4;
  const kaydet = async () => {
    if (!f.ders || hatali || (!dogru && !yanlis)) return;
    const r = await is(() => api("soru_kaydi_ekle", { ...f, kaynak_id: f.kaynak_id ? Number(f.kaynak_id) : null, soru, dogru, yanlis, sure_dk: f.sure_dk ? Number(f.sure_dk) : null, ilerleme: !!(f.kaynak_id && f.ilerleme) }));
    if (!r) return;
    try { localStorage.setItem(SON_KEY, JSON.stringify({ ders: f.ders, kaynak_id: f.kaynak_id, soru: f.soru, ilerleme: f.ilerleme })); } catch { /* bos */ }
    bildir(`${dogru}/${soru} · %${yuvarla((dogru / Math.max(1, soru)) * 100, 0)} · ${yuvarla(dogru - yanlis / ceza)} net${(r as any).ilerleme?.otomatik_tik ? " · listede tiklendi" : ""}`);
    setF({ ...f, dogru: "", yanlis: "", sure_dk: "" });
    dogruRef.current?.focus();
    oz.yenile();
    degisti();
  };
  const sayi = (a: string) => ({
    value: f[a], inputMode: "numeric" as const, type: "number",
    onChange: (e: any) => setF({ ...f, [a]: e.target.value }),
    onKeyDown: (e: any) => e.key === "Enter" && kaydet(),
    style: { fontSize: 22, fontWeight: 600, textAlign: "center" as const, width: "100%" },
  });

  const seriler = useMemo(() => {
    const m: Record<string, { x: string; y: number }[]> = {};
    (oz.veri?.seri || []).forEach((s: any) => (m[s.ders] ||= []).push({ x: s.tarih, y: Number(olcu === "yuzde" ? s.yuzde : s.net) }));
    return Object.entries(m).map(([ad, noktalar], i) => ({ ad, noktalar, renk: RENKLER[i % RENKLER.length] }));
  }, [oz.veri, olcu]);

  return (
    <div className="ic yigin">
      <div>
        <h1>Soru takibi</h1>
        <div className="muted small">Fasikülü, testi bitirince doğru ve yanlışı gir. Ders ders yüzdeyi ve neti grafikte izle.</div>
      </div>

      <div className="kart">
        <div className="satir" style={{ gap: 6, marginBottom: 14 }}>
          {dersler.map((d) => (
            <button key={d} className={"btn kucuk" + (f.ders === d ? " secili" : "")} onClick={() => setF({ ...f, ders: d, kaynak_id: "" })}>{d}</button>
          ))}
        </div>
        <div className="form-izgara" style={{ gridTemplateColumns: "repeat(auto-fill, minmax(120px, 1fr))", alignItems: "end" }}>
          <label className="alan" style={{ gridColumn: "span 2" }}>Kaynak
            <select value={f.kaynak_id} onChange={(e) => setF({ ...f, kaynak_id: e.target.value })}>
              <option value="">(kaynaksız)</option>
              {uygunKaynak.map((k) => <option key={k.id} value={k.id}>{k.ad}</option>)}
            </select>
          </label>
          <label className="alan">Soru<input {...sayi("soru")} /></label>
          <label className="alan">Doğru<input ref={dogruRef} {...sayi("dogru")} /></label>
          <label className="alan">Yanlış<input {...sayi("yanlis")} /></label>
          <label className="alan">Süre (dk)<input {...sayi("sure_dk")} /></label>
        </div>
        <div className="satir ayri" style={{ marginTop: 14 }}>
          <div className="satir small">
            <span className={hatali ? "durum-kotu" : "muted"}>{hatali ? "Doğru + yanlış soru sayısını geçiyor" : `Boş ${bos} · %${soru ? yuvarla((dogru / soru) * 100, 0) : 0} · ${yuvarla(dogru - yanlis / ceza)} net`}</span>
            {f.kaynak_id && (
              <label className="satir small" style={{ gap: 6, marginLeft: 8 }}>
                <input type="checkbox" checked={!!f.ilerleme} onChange={(e) => setF({ ...f, ilerleme: e.target.checked })} />
                Kaynağa +1 (fasikül / test bitti)
              </label>
            )}
          </div>
          <button className="btn ana-btn" disabled={hatali || (!dogru && !yanlis)} onClick={kaydet}>Kaydet</button>
        </div>
      </div>

      {!oz.veri ? <Yukleniyor /> : (
        <>
          <div className="izgara" style={{ gridTemplateColumns: "repeat(auto-fill, minmax(220px, 1fr))" }}>
            {oz.veri.hafta.length === 0 && <div className="kart"><Bos>Bu hafta kayıt yok.</Bos></div>}
            {oz.veri.hafta.map((d: any) => {
              const ay = oz.veri.ay.find((x: any) => x.ders === d.ders);
              const fark = ay ? d.yuzde - ay.yuzde : 0;
              return (
                <div key={d.ders} className="kart">
                  <div className="stat-etiket">{d.ders} · bu hafta</div>
                  <div className="big">%{yuvarla(d.yuzde, 1)}</div>
                  <div className="stat-alt">{d.dogru}/{d.soru} doğru · {yuvarla(d.net)} net{d.soru_basi_sn ? ` · soru başı ${d.soru_basi_sn} sn` : ""}</div>
                  {ay && ay.soru > d.soru && <div className={"small " + (fark >= 0 ? "durum-iyi" : "durum-kotu")} style={{ marginTop: 4 }}>{fark >= 0 ? "+" : ""}{yuvarla(fark, 1)} puan, 30 günlük ortalamaya göre</div>}
                </div>
              );
            })}
          </div>

          <div className="kart">
            <div className="satir ayri">
              <Sekmeler sekmeler={[["yuzde", "Başarı %"], ["net", "Net"]]} aktif={olcu} sec={(k) => setOlcu(k as any)} />
              <select value={gun} onChange={(e) => setGun(Number(e.target.value))}>
                <option value={30}>Son 30 gün</option><option value={90}>Son 3 ay</option><option value={365}>Son 1 yıl</option>
              </select>
            </div>
            <CizgiGrafik seriler={seriler} hedefler={olcu === "yuzde" ? [{ ad: "%90", y: 90, renk: "var(--faint)" }] : []} />
          </div>

          <div className="kart tablo-sar">
            <h2>Son kayıtlar</h2>
            {oz.veri.kayitlar.length === 0 ? <Bos>Henüz kayıt yok.</Bos> : (
              <table className="tablo">
                <thead><tr><th>Tarih</th><th>Ders</th><th>Kaynak</th><th>D / Y / B</th><th>%</th><th>Süre</th><th></th></tr></thead>
                <tbody>
                  {oz.veri.kayitlar.map((k: any) => (
                    <tr key={k.id}>
                      <td>{guzelTarih(k.tarih)}</td><td>{k.ders}</td><td className="small muted">{k.kaynak || "-"}</td>
                      <td>{k.dogru} / {k.yanlis} / {k.bos}</td>
                      <td><b>%{yuvarla((k.dogru / Math.max(1, k.soru)) * 100, 0)}</b></td>
                      <td className="small">{k.sure_dk ? `${k.sure_dk} dk` : "-"}</td>
                      <td><button className="btn hayalet kucuk" onClick={async () => { if (confirm("Kayıt silinsin mi?")) { await is(() => api("sil", { tablo: "soru_kaydi", id: k.id })); oz.yenile(); } }}>Sil</button></td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
          </div>
        </>
      )}
    </div>
  );
}
