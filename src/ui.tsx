// Ortak bilesenler: gezinme, bildirim, modal, etiket, soru kirpintisi, PDF sayfasi, grafikler.
import React, { createContext, useContext, useEffect, useRef, useState } from "react";
import { dosyaUrl } from "./api";
import { kirp, Kutu, sayfaCiz } from "./pdf";

// ---------------- gezinme (hash) ----------------
export type Rota = { sayfa: string; p: Record<string, string> };
export function rotaOku(): Rota {
  const h = location.hash.replace(/^#\/?/, "");
  const [yol, sorgu] = h.split("?");
  const p: Record<string, string> = {};
  new URLSearchParams(sorgu || "").forEach((v, k) => (p[k] = v));
  return { sayfa: yol || "bugun", p };
}
export function git(sayfa: string, p: Record<string, any> = {}) {
  const q = new URLSearchParams();
  Object.entries(p).forEach(([k, v]) => v != null && v !== "" && q.set(k, String(v)));
  const s = q.toString();
  location.hash = `#/${sayfa}${s ? "?" + s : ""}`;
}
export function useRota() {
  const [r, setR] = useState(rotaOku());
  useEffect(() => {
    const f = () => setR(rotaOku());
    window.addEventListener("hashchange", f);
    return () => window.removeEventListener("hashchange", f);
  }, []);
  return r;
}

// ---------------- bildirim ----------------
type Toast = { id: number; metin: string; hata?: boolean };
const ToastCtx = createContext<(m: string, hata?: boolean) => void>(() => {});
export function ToastSaglayici({ children }: { children: React.ReactNode }) {
  const [liste, setListe] = useState<Toast[]>([]);
  const bildir = (metin: string, hata = false) => {
    const id = Date.now() + Math.random();
    setListe((l) => [...l, { id, metin, hata }]);
    setTimeout(() => setListe((l) => l.filter((t) => t.id !== id)), hata ? 6000 : 2800);
  };
  return (
    <ToastCtx.Provider value={bildir}>
      {children}
      <div className="toastlar">
        {liste.map((t) => (
          <div key={t.id} className={"toast" + (t.hata ? " hata" : "")}>{t.metin}</div>
        ))}
      </div>
    </ToastCtx.Provider>
  );
}
export const useBildir = () => useContext(ToastCtx);

/** async islemi calistir, hatayi bildir */
export function useIs() {
  const bildir = useBildir();
  return async <T,>(f: () => Promise<T>, basari?: string): Promise<T | undefined> => {
    try {
      const r = await f();
      if (basari) bildir(basari);
      return r;
    } catch (e: any) {
      bildir(e.message || String(e), true);
      return undefined;
    }
  };
}

// ---------------- modal ----------------
export function Modal({ baslik, kapat, children, genis }: { baslik: React.ReactNode; kapat: () => void; children: React.ReactNode; genis?: boolean }) {
  useEffect(() => {
    const f = (e: KeyboardEvent) => e.key === "Escape" && kapat();
    window.addEventListener("keydown", f);
    return () => window.removeEventListener("keydown", f);
  }, [kapat]);
  return (
    <div className="ort" onMouseDown={(e) => e.target === e.currentTarget && kapat()}>
      <div className={"modal" + (genis ? " genis" : "")}>
        <div className="modal-ust">
          <h2 style={{ margin: 0 }}>{baslik}</h2>
          <button className="btn hayalet" onClick={kapat} aria-label="Kapat">✕</button>
        </div>
        {children}
      </div>
    </div>
  );
}

export function Sekmeler({ sekmeler, aktif, sec }: { sekmeler: [string, string][]; aktif: string; sec: (k: string) => void }) {
  return (
    <div className="sekmeler">
      {sekmeler.map(([k, a]) => (
        <button key={k} className={aktif === k ? "aktif" : ""} onClick={() => sec(k)}>{a}</button>
      ))}
    </div>
  );
}

export const Bos = ({ children }: { children: React.ReactNode }) => <div className="bos">{children}</div>;
export const Yukleniyor = () => <div className="yukleniyor">Yükleniyor…</div>;
export const Bar = ({ yuzde, renk }: { yuzde: number; renk?: string }) => (
  <div className="bar"><div style={{ width: `${Math.max(0, Math.min(100, yuzde || 0))}%`, background: renk || undefined }} /></div>
);

// ---------------- etiketler ----------------
export const ETIKETLER: [string, string][] = [["B", "Bilgi"], ["D", "Dikkat"], ["Ş", "Şık"], ["Z", "Zaman/boş"]];
export const Etiket = ({ e }: { e?: string | null }) => <span className={"et " + (e || "yok")} title={ETIKETLER.find((x) => x[0] === e)?.[1] || "Etiketsiz"}>{e || "?"}</span>;
export function EtiketSecici({ deger, sec, kucuk }: { deger?: string | null; sec: (e: string) => void; kucuk?: boolean }) {
  return (
    <div className="satir" style={{ gap: 6 }}>
      {ETIKETLER.map(([k, a]) => (
        <button key={k} className={`etbtn ${k}` + (deger === k ? " secili" : "")} style={kucuk ? { width: 38, padding: "3px 0" } : {}} title={a} onClick={() => sec(k)}>{k}</button>
      ))}
    </div>
  );
}

// ---------------- soru gorseli ----------------
export function soruKutulari(h: any): Kutu[] | null {
  if (h.pdf && h.w != null && (h.soru_sayfa ?? h.sayfa)) {
    const ana: Kutu = { sayfa: h.soru_sayfa ?? h.sayfa, x: h.x, y: h.y, w: h.w, h: h.h };
    const ekler: Kutu[] = Array.isArray(h.ekler) ? h.ekler : [];
    return [ana, ...ekler];
  }
  return null;
}

/** Hata ya da soru icin gorsel: PDF kirpintisi > fotograf > yer tutucu */
export function SoruGorseli({ h, genislik = 520, maxYukseklik }: { h: any; genislik?: number; maxYukseklik?: number }) {
  const kap = useRef<HTMLDivElement>(null);
  const [foto, setFoto] = useState<string | null>(null);
  const [hata, setHata] = useState<string | null>(null);
  const [hazir, setHazir] = useState(false);
  const kutular = soruKutulari(h);
  const anahtar = kutular ? JSON.stringify([h.pdf, kutular, genislik]) : h.foto;
  useEffect(() => {
    let iptal = false;
    setHata(null);
    setHazir(false);
    if (kutular) {
      kirp(h.pdf, kutular, genislik)
        .then((c) => {
          if (iptal || !kap.current) return;
          c.className = "kirpinti";
          if (maxYukseklik) c.style.maxHeight = maxYukseklik + "px";
          c.style.width = "auto";
          c.style.maxWidth = "100%";
          kap.current.replaceChildren(c);
          setHazir(true);
        })
        .catch((e) => !iptal && setHata(String(e.message || e)));
    } else if (h.foto) {
      dosyaUrl(h.foto).then((u) => !iptal && setFoto(u)).catch((e) => setHata(String(e)));
    }
    return () => { iptal = true; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [anahtar]);
  if (hata) return <div className="kirpinti-yer">Görsel yüklenemedi: {hata}</div>;
  if (kutular) return <div><div ref={kap} />{!hazir && <div className="kirpinti-yer">PDF'ten kırpılıyor…</div>}</div>;
  if (h.foto) return foto ? <img src={foto} className="kirpinti" style={{ maxHeight: maxYukseklik }} /> : <div className="kirpinti-yer">…</div>;
  return (
    <div className="kirpinti-yer" style={{ minHeight: 60 }}>
      {h.kaynak || "Kaynak?"} {h.sayfa ? `s.${h.sayfa}` : ""} {h.soru_no ? `soru ${h.soru_no}` : ""} (görsel yok)
    </div>
  );
}

// ---------------- PDF sayfasi + kutu cizimi ----------------
export type SayfaKutu = { id?: any; no?: number; x: number; y: number; w: number; h: number; sinif?: string };
export function PdfSayfa({ yol, sayfa, genislik, kutular = [], ciz, kutuTik, seciliId }: {
  yol: string; sayfa: number; genislik: number; kutular?: SayfaKutu[];
  ciz?: (k: { x: number; y: number; w: number; h: number }) => void; kutuTik?: (k: SayfaKutu) => void; seciliId?: any;
}) {
  const kap = useRef<HTMLDivElement>(null);
  const tuval = useRef<HTMLDivElement>(null);
  const [boyut, setBoyut] = useState<{ w: number; h: number } | null>(null);
  const [hata, setHata] = useState<string | null>(null);
  const [cizim, setCizim] = useState<{ x0: number; y0: number; x1: number; y1: number } | null>(null);
  useEffect(() => {
    let iptal = false;
    setHata(null);
    const dpr = window.devicePixelRatio || 1;
    sayfaCiz(yol, sayfa, genislik * dpr)
      .then((c) => {
        if (iptal || !tuval.current) return;
        const kopya = document.createElement("canvas");
        kopya.width = c.width;
        kopya.height = c.height;
        kopya.getContext("2d")!.drawImage(c, 0, 0);
        kopya.style.width = genislik + "px";
        kopya.style.maxWidth = "100%";
        tuval.current.replaceChildren(kopya);
        setBoyut({ w: c.width, h: c.height });
      })
      .catch((e) => !iptal && setHata(String(e.message || e)));
    return () => { iptal = true; };
  }, [yol, sayfa, genislik]);
  const konum = (e: React.PointerEvent) => {
    const r = kap.current!.getBoundingClientRect();
    return { x: Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)), y: Math.min(1, Math.max(0, (e.clientY - r.top) / r.height)) };
  };
  const pd = (e: React.PointerEvent) => {
    if (!ciz || (e.target as HTMLElement).closest(".kutu")) return;
    (e.target as HTMLElement).setPointerCapture?.(e.pointerId);
    const p = konum(e);
    setCizim({ x0: p.x, y0: p.y, x1: p.x, y1: p.y });
  };
  const pm = (e: React.PointerEvent) => cizim && setCizim({ ...cizim, ...(() => { const p = konum(e); return { x1: p.x, y1: p.y }; })() });
  const pu = () => {
    if (!cizim || !ciz) return;
    const x = Math.min(cizim.x0, cizim.x1), y = Math.min(cizim.y0, cizim.y1);
    const w = Math.abs(cizim.x1 - cizim.x0), h = Math.abs(cizim.y1 - cizim.y0);
    setCizim(null);
    if (w > 0.02 && h > 0.015) ciz({ x: r4(x), y: r4(y), w: r4(w), h: r4(h) });
  };
  if (hata) return <div className="hata-kutu">PDF açılamadı: {hata}</div>;
  return (
    <div ref={kap} className="pdf-kap" style={{ width: genislik, maxWidth: "100%", cursor: ciz ? "crosshair" : undefined, touchAction: ciz ? "none" : undefined }}
      onPointerDown={pd} onPointerMove={pm} onPointerUp={pu}>
      {/* tuval: sadece elle yonetilen canvas (React cocugu yok) */}
      <div ref={tuval} />
      {!boyut && <div className="kirpinti-yer" style={{ width: genislik, height: genislik * 1.4 }}>Sayfa {sayfa} çiziliyor…</div>}
      {boyut && kutular.map((k, i) => (
        <div key={k.id ?? i} className={"kutu " + (k.sinif || "") + (seciliId != null && k.id === seciliId ? " secili" : "")}
          style={{ left: `${k.x * 100}%`, top: `${k.y * 100}%`, width: `${k.w * 100}%`, height: `${k.h * 100}%`, cursor: kutuTik ? "pointer" : undefined }}
          onClick={() => kutuTik?.(k)}>
          {k.no != null && <span className="kno">{k.no}</span>}
        </div>
      ))}
      {cizim && (
        <div className="kutu cizim" style={{ left: `${Math.min(cizim.x0, cizim.x1) * 100}%`, top: `${Math.min(cizim.y0, cizim.y1) * 100}%`, width: `${Math.abs(cizim.x1 - cizim.x0) * 100}%`, height: `${Math.abs(cizim.y1 - cizim.y0) * 100}%` }} />
      )}
    </div>
  );
}
const r4 = (x: number) => Math.round(x * 10000) / 10000;

export function useGenislik(ref: React.RefObject<HTMLElement | null>, varsayilan = 600) {
  const [w, setW] = useState(varsayilan);
  useEffect(() => {
    if (!ref.current) return;
    const ro = new ResizeObserver((e) => setW(Math.floor(e[0].contentRect.width)));
    ro.observe(ref.current);
    return () => ro.disconnect();
  }, [ref]);
  return w;
}

// ---------------- grafikler (SVG, bagimliliksiz) ----------------
export const RENKLER = ["#0a84ff", "#ff9f0a", "#30d158", "#bf5af2", "#40c8e0", "#ff375f", "#ffd60a", "#8e8e93"];

export function CizgiGrafik({ seriler, yukseklik = 220, hedefler }: {
  seriler: { ad: string; noktalar: { x: string; y: number }[]; renk?: string }[]; yukseklik?: number; hedefler?: { ad: string; y: number; renk?: string }[];
}) {
  const xler = Array.from(new Set(seriler.flatMap((s) => s.noktalar.map((n) => n.x)))).sort();
  const tumY = [...seriler.flatMap((s) => s.noktalar.map((n) => n.y)), ...(hedefler || []).map((h) => h.y), 0];
  const maxY = Math.max(1, ...tumY) * 1.08;
  const minY = Math.min(0, ...tumY);
  const W = 640, H = yukseklik, sol = 36, alt = 22, ust = 10, sag = 10;
  const px = (x: string) => sol + (xler.length <= 1 ? (W - sol - sag) / 2 : (xler.indexOf(x) / (xler.length - 1)) * (W - sol - sag));
  const py = (y: number) => ust + (1 - (y - minY) / (maxY - minY)) * (H - ust - alt);
  const adim = niceStep(maxY - minY);
  const izgara: number[] = [];
  for (let v = Math.ceil(minY / adim) * adim; v <= maxY; v += adim) izgara.push(v);
  if (!xler.length) return <Bos>Henüz veri yok.</Bos>;
  return (
    <div>
      <svg viewBox={`0 0 ${W} ${H}`} style={{ width: "100%", height: "auto" }} role="img">
        {izgara.map((v) => (
          <g key={v}>
            <line x1={sol} x2={W - sag} y1={py(v)} y2={py(v)} stroke="var(--line)" />
            <text x={sol - 6} y={py(v) + 4} fontSize="10" textAnchor="end" fill="var(--muted)">{Math.round(v * 10) / 10}</text>
          </g>
        ))}
        {(hedefler || []).map((h, i) => (
          <g key={"h" + i}>
            <line x1={sol} x2={W - sag} y1={py(h.y)} y2={py(h.y)} stroke={h.renk || RENKLER[i]} strokeDasharray="4 4" opacity=".7" />
            <text x={W - sag - 2} y={py(h.y) - 3} fontSize="10" textAnchor="end" fill={h.renk || RENKLER[i]}>{h.ad}</text>
          </g>
        ))}
        {xler.map((x, i) => (xler.length < 12 || i % Math.ceil(xler.length / 10) === 0) && (
          <text key={x} x={px(x)} y={H - 6} fontSize="10" textAnchor="middle" fill="var(--muted)">{x.length === 10 ? x.slice(5).split("-").reverse().join(".") : x}</text>
        ))}
        {seriler.map((s, i) => {
          const r = s.renk || RENKLER[i % RENKLER.length];
          const n = s.noktalar.slice().sort((a, b) => (a.x < b.x ? -1 : 1));
          return (
            <g key={s.ad}>
              <polyline fill="none" stroke={r} strokeWidth="2.2" points={n.map((p) => `${px(p.x)},${py(p.y)}`).join(" ")} />
              {n.map((p) => <circle key={p.x} cx={px(p.x)} cy={py(p.y)} r="3.5" fill={r}><title>{`${s.ad} ${p.x}: ${p.y}`}</title></circle>)}
            </g>
          );
        })}
      </svg>
      <div className="satir small" style={{ gap: 12, marginTop: 4 }}>
        {seriler.map((s, i) => (
          <span key={s.ad} className="satir" style={{ gap: 5 }}><span className="renk-nokta" style={{ background: s.renk || RENKLER[i % RENKLER.length] }} />{s.ad}</span>
        ))}
      </div>
    </div>
  );
}
function niceStep(aralik: number) {
  const ham = aralik / 5;
  const us = Math.pow(10, Math.floor(Math.log10(ham || 1)));
  const n = ham / us;
  return (n < 1.5 ? 1 : n < 3 ? 2 : n < 7 ? 5 : 10) * us;
}

export function YatayBarlar({ veri, renk, maks }: { veri: { ad: string; deger: number; alt?: string; renk?: string }[]; renk?: string; maks?: number }) {
  const m = maks ?? Math.max(1, ...veri.map((v) => v.deger));
  if (!veri.length) return <Bos>Veri yok.</Bos>;
  return (
    <div className="yigin" style={{ display: "grid", gap: 8 }}>
      {veri.map((v) => (
        <div key={v.ad}>
          <div className="satir ayri small"><span>{v.ad}</span><b>{v.deger}{v.alt ? <span className="muted"> {v.alt}</span> : null}</b></div>
          <Bar yuzde={(v.deger / m) * 100} renk={v.renk || renk} />
        </div>
      ))}
    </div>
  );
}

/** Yigin cubuk: B/D/S/Z dagilimi */
export function YiginBar({ parcalar }: { parcalar: { ad: string; deger: number; renk: string }[] }) {
  const t = parcalar.reduce((a, p) => a + p.deger, 0) || 1;
  return (
    <div style={{ display: "flex", height: 14, borderRadius: 99, overflow: "hidden", background: "var(--panel2)" }}>
      {parcalar.filter((p) => p.deger > 0).map((p) => (
        <div key={p.ad} title={`${p.ad}: ${p.deger}`} style={{ width: `${(p.deger / t) * 100}%`, background: p.renk }} />
      ))}
    </div>
  );
}

export function IsiHaritasi({ gunler }: { gunler: any[] }) {
  // ilk gunu pazartesiye hizala
  const ilk = gunler[0] ? new Date(gunler[0].tarih).getDay() : 1;
  const bosluk = (ilk + 6) % 7;
  const son = gunler[gunler.length - 1]?.tarih;
  return (
    <div className="isi">
      {Array.from({ length: bosluk }).map((_, i) => <div key={"b" + i} style={{ visibility: "hidden" }} />)}
      {gunler.map((g) => (
        <div key={g.tarih} className={(g.dolu ? (g.minimum && !g.tamam && !g.odak_dk ? "min" : "dolu") : g.mod === "hasta" ? "hasta" : "") + (g.tarih === son ? " bugun" : "")}
          title={`${g.tarih}${g.dolu ? " ✓" : ""}${g.mod ? " (" + g.mod + ")" : ""} ${g.tamam}/${g.gorev} görev, ${g.odak_dk} dk`} />
      ))}
    </div>
  );
}

export function Stat({ etiket, deger, alt, renk }: { etiket: string; deger: React.ReactNode; alt?: React.ReactNode; renk?: string }) {
  return (
    <div className="kart" style={{ padding: 14 }}>
      <div className="small muted">{etiket}</div>
      <div className="big" style={{ color: renk }}>{deger}</div>
      {alt && <div className="small muted">{alt}</div>}
    </div>
  );
}
