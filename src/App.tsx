import React, { createContext, useContext, useEffect, useState } from "react";
import { api, cihaz, degisti, useApi } from "./api";
import { ToastSaglayici, useBildir, useRota, git } from "./ui";
import {
  BookOpen, Calculator, ChartColumn, FileText, House, Layers, Library, Map as MapIcon, Menu as MenuIcon,
  MessageSquareText, Moon, NotebookPen, RotateCcw, Settings, Target, Timer, ListChecks, RefreshCw, type LucideIcon,
} from "lucide-react";
import Bugun from "./sayfalar/Bugun";
import Kaynaklar from "./sayfalar/Kaynaklar";
import Takvim from "./sayfalar/Takvim";
import Kitaplar from "./sayfalar/Kitaplar";
import KitapEditor from "./sayfalar/KitapEditor";
import TestCoz from "./sayfalar/TestCoz";
import Hatalar from "./sayfalar/Hatalar";
import Tekrar from "./sayfalar/Tekrar";
import Karma from "./sayfalar/Karma";
import Denemeler from "./sayfalar/Denemeler";
import Kartlar from "./sayfalar/Kartlar";
import Odak from "./sayfalar/Odak";
import Analiz from "./sayfalar/Analiz";
import Puan from "./sayfalar/Puan";
import Uyku from "./sayfalar/Uyku";
import Kopru from "./sayfalar/Kopru";
import Ayarlar from "./sayfalar/Ayarlar";
import SoruTakibi from "./sayfalar/SoruTakibi";
import Esitleme from "./sayfalar/Esitleme";

const AyarCtx = createContext<{ ayar: any; yenile: () => void }>({ ayar: null, yenile: () => {} });
export const useAyar = () => useContext(AyarCtx);

type MenuOge = [string, LucideIcon, string];
const GRUPLAR: [string, MenuOge[]][] = [
  ["", [["bugun", House, "Bugün"], ["tekrar", RotateCcw, "Tekrar"], ["hatalar", NotebookPen, "Hata defteri"]]],
  ["Çalış", [["sorular", ListChecks, "Soru takibi"], ["kitaplar", BookOpen, "Kitaplar"], ["denemeler", FileText, "Denemeler"], ["karma", Target, "Yanlışlardan deneme"], ["kartlar", Layers, "Kural kartları"], ["odak", Timer, "Odak"]]],
  ["Plan", [["kaynaklar", Library, "Kaynaklar"], ["takvim", MapIcon, "Rota ve takvim"], ["uyku", Moon, "Uyku"]]],
  ["Ölç", [["analiz", ChartColumn, "Analiz"], ["puan", Calculator, "Puan"], ["kopru", MessageSquareText, "Claude köprüsü"], ["esitleme", RefreshCw, "Eşitleme"], ["ayarlar", Settings, "Ayarlar"]]],
];
const MENU: MenuOge[] = GRUPLAR.flatMap(([, o]) => o);
const ALT: MenuOge[] = [["bugun", House, "Bugün"], ["sorular", ListChecks, "Sorular"], ["hatalar", NotebookPen, "Hatalar"], ["tekrar", RotateCcw, "Tekrar"], ["menu", MenuIcon, "Menü"]];

const SAYFALAR: Record<string, (p: any) => React.ReactElement> = {
  bugun: Bugun, kaynaklar: Kaynaklar, takvim: Takvim, kitaplar: Kitaplar, kitap: KitapEditor, coz: TestCoz,
  hatalar: Hatalar, tekrar: Tekrar, karma: Karma, denemeler: Denemeler, kartlar: Kartlar, odak: Odak,
  analiz: Analiz, puan: Puan, uyku: Uyku, kopru: Kopru, ayarlar: Ayarlar, sorular: SoruTakibi, esitleme: Esitleme,
};

class HataSiniri extends React.Component<{ children: React.ReactNode; anahtar: string }, { hata: Error | null }> {
  state = { hata: null as Error | null };
  static getDerivedStateFromError(hata: Error) { return { hata }; }
  componentDidUpdate(p: { anahtar: string }) { if (p.anahtar !== this.props.anahtar && this.state.hata) this.setState({ hata: null }); }
  render() {
    if (!this.state.hata) return this.props.children;
    return (
      <div className="ic"><div className="hata-kutu">
        <b>Bu ekranda bir hata oldu.</b>
        <div className="mono small" style={{ margin: "8px 0", whiteSpace: "pre-wrap" }}>{this.state.hata.message}</div>
        <div className="satir"><a className="btn" href="#/bugun">Bugün'e dön</a><button className="btn" onClick={() => location.reload()}>Yenile</button></div>
      </div></div>
    );
  }
}

/** Telefon: eslestiyse acilista, one gelince, her degisiklikten 2 sn sonra ve 3 dakikada bir PC ile sessizce esitler.
 *  PC: telefondan veri gelince acik ekrani yeniler. */
function OtomatikEsitleme() {
  const bildir = useBildir();
  useEffect(() => {
    let iptal = false;
    let temizle = () => {};
    cihaz().then((c) => {
      if (iptal) return;
      if (c === "telefon") {
        document.documentElement.classList.add("telefon");
        let calisiyor = false;
        let kendi = false; // esitlemenin kendi tetikledigi yenilemeyi yeni degisiklik sanma
        let zamanlayici: ReturnType<typeof setTimeout> | undefined;
        const calis = async () => {
          if (calisiyor || document.visibilityState === "hidden") return;
          calisiyor = true;
          try {
            const r: any = await api("otomatik_esitle");
            if (r?.durum === "tamam") {
              const gelen = Object.values(r.alinan?.tablolar || {}).reduce((a: number, t: any) => a + (t.eklenen || 0) + (t.guncellenen || 0), 0) as number;
              if (gelen > 0 || r.alinan_dosya > 0) { kendi = true; degisti(); kendi = false; bildir(`PC ile eşitlendi (${gelen} kayıt geldi)`); }
            }
          } catch { /* PC yoksa sessiz gec */ }
          calisiyor = false;
        };
        const degisince = () => { if (kendi) return; clearTimeout(zamanlayici); zamanlayici = setTimeout(calis, 2000); };
        const gorununce = () => document.visibilityState === "visible" && calis();
        calis();
        const aralik = setInterval(calis, 3 * 60 * 1000);
        window.addEventListener("yks-degisti", degisince);
        document.addEventListener("visibilitychange", gorununce);
        temizle = () => { clearInterval(aralik); clearTimeout(zamanlayici); window.removeEventListener("yks-degisti", degisince); document.removeEventListener("visibilitychange", gorununce); };
      } else {
        let son: string | null = null;
        const bak = async () => {
          try {
            const d: any = await api("esitleme_durum");
            const z = d?.son_telefon ? String(d.son_telefon) : null;
            if (son !== null && z !== son) degisti();
            son = z ?? "";
          } catch { /* yoksay */ }
        };
        bak();
        const aralik = setInterval(bak, 4000);
        temizle = () => clearInterval(aralik);
      }
    });
    return () => { iptal = true; temizle(); };
  }, []);
  return null;
}

function Menu() {
  return (
    <div className="ic">
      <h1>Menü</h1>
      <div className="izgara" style={{ marginTop: 14, gridTemplateColumns: "repeat(auto-fill, minmax(140px, 1fr))" }}>
        {MENU.map(([k, Ik, ad]) => (
          <a key={k} className="kart" href={`#/${k}`} style={{ textDecoration: "none", color: "var(--text)", display: "flex", flexDirection: "column", gap: 10, fontWeight: 600 }}>
            <Ik size={22} strokeWidth={1.75} color="var(--accent)" />
            <div>{ad}</div>
          </a>
        ))}
      </div>
    </div>
  );
}

export default function App() {
  const rota = useRota();
  const ayarlar = useApi("ayarlar");
  const sayac = useApi<any>("bugun");
  const [hazir, setHazir] = useState(false);
  useEffect(() => {
    api("veri_dizini").then(() => setHazir(true)).catch(() => setHazir(true));
  }, []);
  useEffect(() => {
    const t = ayarlar.veri?.tema;
    if (t === "acik") document.documentElement.dataset.theme = "light";
    else if (t === "koyu") document.documentElement.dataset.theme = "dark";
    else delete document.documentElement.dataset.theme;
  }, [ayarlar.veri?.tema]);
  // klavye kisayollari: g+b bugun, g+h hatalar ...
  useEffect(() => {
    let g = false;
    const f = (e: KeyboardEvent) => {
      const el = e.target as HTMLElement;
      if (["INPUT", "TEXTAREA", "SELECT"].includes(el.tagName)) return;
      if (e.key === "g") { g = true; setTimeout(() => (g = false), 800); return; }
      if (g) {
        const m: Record<string, string> = { b: "bugun", h: "hatalar", t: "tekrar", k: "kitaplar", d: "denemeler", o: "odak", a: "analiz", c: "kopru" };
        if (m[e.key]) git(m[e.key]);
        g = false;
      }
    };
    window.addEventListener("keydown", f);
    return () => window.removeEventListener("keydown", f);
  }, []);
  const Sayfa = rota.sayfa === "menu" ? Menu : SAYFALAR[rota.sayfa] || Bugun;
  const rozet: Record<string, number> = {
    tekrar: sayac.veri?.hata_tekrar || 0,
    hatalar: sayac.veri?.etiketsiz_hata || 0,
    kartlar: sayac.veri?.kart_tekrar || 0,
  };
  const aktifUst = rota.sayfa === "kitap" || rota.sayfa === "coz" ? "kitaplar" : rota.sayfa;
  return (
    <AyarCtx.Provider value={{ ayar: ayarlar.veri, yenile: ayarlar.yenile }}>
      <ToastSaglayici>
        <OtomatikEsitleme />
        <div className="app">
          <nav className="yan">
            <div className="logo">YKS <span>2028</span></div>
            {GRUPLAR.map(([g, ogeler]) => (
              <div key={g || "ana"}>
                {g && <div className="grup">{g}</div>}
                {ogeler.map(([k, Ik, ad]) => (
                  <a key={k} href={`#/${k}`} className={aktifUst === k ? "aktif" : ""}>
                    <Ik size={18} strokeWidth={1.75} />{ad}
                    {rozet[k] ? <span className={"rozet" + (k === "tekrar" ? " kirmizi" : "")}>{rozet[k]}</span> : null}
                  </a>
                ))}
              </div>
            ))}
            <div style={{ marginTop: "auto", padding: "16px 10px 0", lineHeight: 1.9 }} className="ipucu">
              <kbd>g</kbd> <kbd>b</kbd> bugün · <kbd>g</kbd> <kbd>t</kbd> tekrar<br /><kbd>g</kbd> <kbd>h</kbd> hatalar · <kbd>g</kbd> <kbd>c</kbd> Claude
            </div>
          </nav>
          <main className="ana">
            {hazir && ayarlar.veri ? <HataSiniri anahtar={location.hash}><Sayfa p={rota.p} /></HataSiniri> : <div className="yukleniyor">Açılıyor…</div>}
          </main>
          <nav className="alt-bar">
            {ALT.map(([k, Ik, ad]) => (
              <a key={k} href={`#/${k}`} className={aktifUst === k ? "aktif" : ""}><Ik size={22} strokeWidth={1.75} />{ad}</a>
            ))}
          </nav>
        </div>
      </ToastSaglayici>
    </AyarCtx.Provider>
  );
}
