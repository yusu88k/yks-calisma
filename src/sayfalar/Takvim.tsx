import { useMemo, useState } from "react";
import { api, AYLAR, bugunStr, degisti, GUNLER, guzelTarih, tarihStr, useApi } from "../api";
import { Modal, Sekmeler, useIs, Yukleniyor } from "../ui";

const TURLER: [string, string, string][] = [
  ["asama", "Rota aşaması", "#3b6cf6"], ["sinav_haftasi", "Okul sınav haftası", "#dc2626"], ["tatil", "Tatil", "#16a34a"],
  ["deneme", "Deneme günü", "#7c3aed"], ["sinav", "Sınav", "#be123c"], ["etkinlik", "Etkinlik", "#64748b"],
];
const renk = (tur: string, r?: string) => r || TURLER.find((t) => t[0] === tur)?.[2] || "#64748b";

export default function Takvim() {
  const [sekme, setSekme] = useState("rota");
  const [olay, setOlay] = useState<any>(null);
  return (
    <div className="ic">
      <div className="ust">
        <div><h1>Rota ve takvim</h1><div className="muted small">Yol haritası aşamaları, kaynakların tahmini bitişi, sınav haftaları.</div></div>
        <button className="btn ana-btn" onClick={() => setOlay({ tur: "etkinlik", bas: bugunStr() })}>+ Etkinlik</button>
      </div>
      <Sekmeler sekmeler={[["rota", "Rota"], ["ay", "Takvim"], ["liste", "Tüm etkinlikler"]]} aktif={sekme} sec={setSekme} />
      {sekme === "rota" && <Rota duzenle={setOlay} />}
      {sekme === "ay" && <Ay duzenle={setOlay} />}
      {sekme === "liste" && <Liste duzenle={setOlay} />}
      {olay && <OlayForm o={olay} kapat={() => setOlay(null)} />}
    </div>
  );
}

function Rota({ duzenle }: { duzenle: (o: any) => void }) {
  const { veri: r } = useApi<any>("rota");
  if (!r) return <Yukleniyor />;
  const tarihler = [r.bugun, ...r.asamalar.flatMap((a: any) => [a.bas, a.bit]), ...r.kaynaklar.flatMap((k: any) => [k.bas, k.hedef, k.tahmini]), ...r.olaylar.map((o: any) => o.bas)].filter(Boolean).sort();
  const bas = new Date(tarihler[0].slice(0, 7) + "-01");
  const sonT = new Date(tarihler[tarihler.length - 1]);
  const son = new Date(sonT.getFullYear(), sonT.getMonth() + 1, 1);
  const top = son.getTime() - bas.getTime();
  const x = (s: string) => ((new Date(s).getTime() - bas.getTime()) / top) * 100;
  const aylar: Date[] = [];
  for (let d = new Date(bas); d < son; d = new Date(d.getFullYear(), d.getMonth() + 1, 1)) aylar.push(d);
  const genislik = Math.max(900, aylar.length * 70);
  const Cubuk = ({ b, s, renk: rk, metin, alt, kesik, onClick }: any) => (
    <div style={{ position: "relative", height: 30, marginBottom: 6 }}>
      <div onClick={onClick} title={metin} style={{ position: "absolute", left: `${x(b)}%`, width: `${Math.max(0.6, x(s) - x(b))}%`, top: 2, height: 26, background: rk, opacity: kesik ? 0.45 : 0.9, borderRadius: 7, color: "#fff", fontSize: 12, padding: "4px 8px", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", cursor: onClick ? "pointer" : undefined, border: kesik ? "2px dashed " + rk : undefined }}>
        {metin}
      </div>
      {alt && <div className="small muted" style={{ position: "absolute", left: `calc(${x(s)}% + 6px)`, top: 6, whiteSpace: "nowrap" }}>{alt}</div>}
    </div>
  );
  return (
    <div className="kart" style={{ overflowX: "auto" }}>
      <div style={{ width: genislik, position: "relative", paddingTop: 26 }}>
        <div style={{ position: "absolute", top: 0, left: 0, right: 0, height: "100%" }}>
          {aylar.map((a) => (
            <div key={a.toISOString()} style={{ position: "absolute", left: `${x(tarihStr(a))}%`, top: 0, bottom: 0, borderLeft: "1px solid var(--line)" }}>
              <span className="small muted" style={{ paddingLeft: 4 }}>{AYLAR[a.getMonth()].slice(0, 3)}{a.getMonth() === 0 ? " " + a.getFullYear() : ""}</span>
            </div>
          ))}
          <div style={{ position: "absolute", left: `${x(r.bugun)}%`, top: 0, bottom: 0, borderLeft: "2px solid var(--bad)" }} title="Bugün" />
        </div>
        <div style={{ position: "relative" }}>
          <h3>Aşamalar</h3>
          {r.asamalar.map((a: any) => <Cubuk key={a.id} b={a.bas} s={a.bit || a.bas} renk="#3b6cf6" metin={a.baslik} onClick={() => duzenle(a)} />)}
          <h3 style={{ marginTop: 10 }}>Kaynaklar (tahmini bitiş, kesikli = tempo yok)</h3>
          {r.kaynaklar.filter((k: any) => k.aktif).map((k: any) => {
            const s = k.tahmini || k.hedef || k.bas;
            return <Cubuk key={k.id} b={k.bas} s={s} renk={k.renk || "#64748b"} kesik={!k.tahmini} metin={`%${k.yuzde}`}
              alt={`${k.ad}${k.tahmini ? ` · bitiş ${guzelTarih(k.tahmini)}` : ""}${k.hedef ? ` · hedef ${guzelTarih(k.hedef)}${k.durum === "geride" ? " (geride)" : ""}` : ""}`} />;
          })}
          <h3 style={{ marginTop: 10 }}>Önemli günler</h3>
          <div style={{ position: "relative", height: 34 }}>
            {r.olaylar.map((o: any) => (
              <div key={o.id} title={`${o.baslik} (${o.bas})`} onClick={() => duzenle(o)} style={{ position: "absolute", left: `${x(o.bas)}%`, width: o.bit ? `${Math.max(0.5, x(o.bit) - x(o.bas))}%` : 10, height: 22, background: renk(o.tur, o.renk), borderRadius: 5, cursor: "pointer" }} />
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}

function Ay({ duzenle }: { duzenle: (o: any) => void }) {
  const [ay, setAy] = useState(() => { const d = new Date(); return new Date(d.getFullYear(), d.getMonth(), 1); });
  const ilk = new Date(ay);
  ilk.setDate(1 - ((ay.getDay() + 6) % 7));
  const gunler = useMemo(() => Array.from({ length: 42 }, (_, i) => { const d = new Date(ilk); d.setDate(ilk.getDate() + i); return d; }), [ay]);
  const bas = tarihStr(gunler[0]), bit = tarihStr(gunler[41]);
  const { veri } = useApi<any>("takvim", { bas, bit }, [bas]);
  const bugun = bugunStr();
  const gunVeri = (s: string) => veri?.gunler.find((g: any) => g.tarih === s);
  const gorev = (s: string) => veri?.gorevler.find((g: any) => g.tarih === s);
  return (
    <div className="kart">
      <div className="satir ayri" style={{ marginBottom: 10 }}>
        <button className="btn" onClick={() => setAy(new Date(ay.getFullYear(), ay.getMonth() - 1, 1))}>←</button>
        <h2 style={{ margin: 0 }}>{AYLAR[ay.getMonth()]} {ay.getFullYear()}</h2>
        <button className="btn" onClick={() => setAy(new Date(ay.getFullYear(), ay.getMonth() + 1, 1))}>→</button>
      </div>
      <div className="ay">
        {GUNLER.map((g) => <div key={g} className="bas">{g}</div>)}
        {gunler.map((d) => {
          const s = tarihStr(d);
          const olaylar = (veri?.olaylar || []).filter((o: any) => o.bas <= s && (o.bit || o.bas) >= s && o.tur !== "asama");
          const gv = gunVeri(s);
          const gr = gorev(s);
          const den = (veri?.denemeler || []).filter((x: any) => x.tarih === s);
          const hed = (veri?.kaynak_hedefleri || []).filter((x: any) => x.hedef_tarih === s);
          return (
            <div key={s} className={"gun" + (d.getMonth() !== ay.getMonth() ? " diger" : "") + (s === bugun ? " bugun" : "")} onClick={() => duzenle({ tur: "etkinlik", bas: s })}>
              <div className="satir ayri"><span className="gno">{d.getDate()}</span>
                <span className="small muted">{gr ? `${gr.tamam || 0}/${gr.toplam}` : ""}{gv?.mod && gv.mod !== "normal" ? " · " + gv.mod : ""}</span></div>
              {olaylar.map((o: any) => <div key={o.id} className="olay" style={{ background: renk(o.tur, o.renk) }} onClick={(e) => { e.stopPropagation(); duzenle(o); }}>{o.baslik}</div>)}
              {den.map((x: any) => <div key={"d" + x.id} className="olay" style={{ background: "#7c3aed" }}>{x.ad}</div>)}
              {hed.map((x: any) => <div key={"h" + x.id} className="olay" style={{ background: x.renk || "#0ea5e9" }}>{x.ad}</div>)}
            </div>
          );
        })}
      </div>
      <div className="ipucu" style={{ marginTop: 8 }}>Güne tıkla: etkinlik ekle. Modlu etkinlik (ör. sınav haftası) o günlerin modunu otomatik değiştirir.</div>
    </div>
  );
}

function Liste({ duzenle }: { duzenle: (o: any) => void }) {
  const { veri } = useApi<any[]>("liste", { tablo: "takvim", sirala: "bas" });
  if (!veri) return <Yukleniyor />;
  return (
    <div className="kart tablo-sar">
      <table className="tablo">
        <thead><tr><th>Başlık</th><th>Tür</th><th>Başlangıç</th><th>Bitiş</th><th>Mod</th></tr></thead>
        <tbody>
          {veri.map((o) => (
            <tr key={o.id} onClick={() => duzenle(o)} style={{ cursor: "pointer" }}>
              <td><span className="renk-nokta" style={{ background: renk(o.tur, o.renk), marginRight: 6 }} />{o.baslik}</td>
              <td>{TURLER.find((t) => t[0] === o.tur)?.[1] || o.tur}</td><td>{guzelTarih(o.bas)}</td><td>{guzelTarih(o.bit)}</td><td>{o.mod || "-"}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function OlayForm({ o, kapat }: { o: any; kapat: () => void }) {
  const is = useIs();
  const [f, setF] = useState<any>({ ...o });
  const s = (a: string) => (e: any) => setF({ ...f, [a]: e.target.value });
  const kaydet = async () => {
    const veri = { ...f, bit: f.bit || null, mod: f.mod || null };
    if (veri.tur === "sinav_haftasi" && !o.id && !f.mod) veri.mod = "sinav";
    if (await is(() => api("kaydet", { tablo: "takvim", veri }), "Kaydedildi")) { degisti(); kapat(); }
  };
  return (
    <Modal baslik={o.id ? "Etkinliği düzenle" : "Yeni etkinlik"} kapat={kapat}>
      <div className="form-izgara">
        <label className="alan" style={{ gridColumn: "1/-1" }}>Başlık<input type="text" value={f.baslik || ""} onChange={s("baslik")} autoFocus /></label>
        <label className="alan">Tür<select value={f.tur} onChange={s("tur")}>{TURLER.map(([k, a]) => <option key={k} value={k}>{a}</option>)}</select></label>
        <label className="alan">Başlangıç<input type="date" value={f.bas || ""} onChange={s("bas")} /></label>
        <label className="alan">Bitiş<input type="date" value={f.bit || ""} onChange={s("bit")} /></label>
        <label className="alan">Gün modu<select value={f.mod || ""} onChange={s("mod")}><option value="">(değiştirme)</option><option value="sinav">Sınav haftası</option><option value="tatil">Tatil</option><option value="hasta">Hasta</option></select></label>
        <label className="alan" style={{ gridColumn: "1/-1" }}>Not<textarea rows={2} value={f.notlar || ""} onChange={s("notlar")} /></label>
      </div>
      {f.tur === "sinav_haftasi" && <div className="ipucu" style={{ marginTop: 8 }}>Sınav haftası seçince gün modu otomatik "Sınav haftası" olur: görev listesi minimuma iner, zincir korunur.</div>}
      <div className="satir ayri" style={{ marginTop: 16 }}>
        {o.id ? <button className="btn tehlike" onClick={async () => { await is(() => api("sil", { tablo: "takvim", id: o.id })); degisti(); kapat(); }}>Sil</button> : <span />}
        <div className="satir"><button className="btn" onClick={kapat}>Vazgeç</button><button className="btn ana-btn" disabled={!f.baslik || !f.bas} onClick={kaydet}>Kaydet</button></div>
      </div>
    </Modal>
  );
}
