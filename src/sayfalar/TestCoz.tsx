// Optik cozum: kitaptan ya da ekrandan coz, siklari gir, puanla, yanlislari aninda etiketle.
import { useEffect, useMemo, useRef, useState } from "react";
import { api, bugunStr, degisti, sure, useApi, yuvarla } from "../api";
import { useAyar } from "../App";
import { git, PdfSayfa, Sekmeler, useGenislik, useIs, Yukleniyor } from "../ui";
import { HataKarti } from "./HataBilesen";

type TestDurum = { cevaplar: Record<string, string>; sureler: Record<string, number>; islenmemis: number[]; gecen: number };

export default function TestCoz({ p }: { p: any }) {
  const denemeModu = p.deneme === "1" && p.kitap;
  const kitap = useApi<any>(denemeModu ? "kitap_detay" : null, { id: Number(p.kitap) }, [p.kitap]);
  const tek = useApi<any>(!denemeModu ? "test_detay" : null, { id: Number(p.test) }, [p.test]);
  const testIdleri: number[] = denemeModu ? (kitap.veri?.testler || []).map((t: any) => t.id) : p.test ? [Number(p.test)] : [];
  if (denemeModu ? !kitap.veri : !tek.veri) return <Yukleniyor />;
  return <Cozucu key={testIdleri.join(",")} testIdleri={testIdleri} denemeModu={!!denemeModu} kitap={denemeModu ? kitap.veri : tek.veri.kitap} />;
}

function Cozucu({ testIdleri, denemeModu, kitap }: { testIdleri: number[]; denemeModu: boolean; kitap: any }) {
  const is = useIs();
  const { ayar } = useAyar();
  const [testler, setTestler] = useState<any[]>([]);
  const [aktifTest, setAktifTest] = useState(0);
  const [durum, setDurum] = useState<Record<number, TestDurum>>({});
  const [aktifSoru, setAktifSoru] = useState<number | null>(null);
  const [calisiyor, setCalisiyor] = useState(false);
  const [ekran, setEkran] = useState<boolean>(() => localStorage.getItem("coz_ekran") !== "0");
  const [sonuc, setSonuc] = useState<any>(null);
  const [denemeBilgi, setDenemeBilgi] = useState<any>({ ad: kitap.ad, tur: kitap.ders === "AYT" ? "AYT" : "TYT", tarih: bugunStr(), yayin: kitap.yayin || "" });
  const [hizli, setHizli] = useState("");
  const kap = useRef<HTMLDivElement>(null);
  const w = useGenislik(kap, 700);

  useEffect(() => {
    Promise.all(testIdleri.map((id) => api("test_detay", { id }))).then((ts) => {
      setTestler(ts);
      const d: Record<number, TestDurum> = {};
      ts.forEach((t: any) => (d[t.id] = { cevaplar: {}, sureler: {}, islenmemis: [], gecen: 0 }));
      setDurum(d);
    });
  }, []);

  // zamanlayici: aktif test ve aktif soruya sure yazar
  useEffect(() => {
    if (!calisiyor || !testler[aktifTest]) return;
    const tid = testler[aktifTest].id;
    const i = setInterval(() => {
      setDurum((d) => {
        const td = d[tid];
        if (!td) return d;
        const sureler = { ...td.sureler };
        if (aktifSoru != null) sureler[aktifSoru] = (sureler[aktifSoru] || 0) + 1;
        return { ...d, [tid]: { ...td, gecen: td.gecen + 1, sureler } };
      });
    }, 1000);
    return () => clearInterval(i);
  }, [calisiyor, aktifTest, aktifSoru, testler]);

  const t = testler[aktifTest];
  const td = t ? durum[t.id] : null;
  const sikSayisi = t?.sik_sayisi || 5;
  const harfler = "ABCDE".slice(0, sikSayisi).split("");
  const sayfalar = useMemo(() => {
    if (!t || !kitap.pdf) return [];
    const ss = t.sorular.map((s: any) => s.sayfa).filter(Boolean);
    const bas = t.sayfa_bas || (ss.length ? Math.min(...ss) : null);
    const bit = t.sayfa_bit || (ss.length ? Math.max(...ss) : bas);
    if (!bas) return [];
    return Array.from({ length: Math.min(30, bit - bas + 1) }, (_, i) => bas + i);
  }, [t, kitap.pdf]);

  const isaretle = (no: number, h: string) => {
    if (!t) return;
    if (!calisiyor && !sonuc) setCalisiyor(true);
    setAktifSoru(no);
    setDurum((d) => {
      const c = { ...d[t.id].cevaplar };
      if (c[no] === h) delete c[no]; else c[no] = h;
      return { ...d, [t.id]: { ...d[t.id], cevaplar: c } };
    });
  };
  const islenmemisDegis = (no: number) => setDurum((d) => {
    const l = d[t.id].islenmemis;
    return { ...d, [t.id]: { ...d[t.id], islenmemis: l.includes(no) ? l.filter((x) => x !== no) : [...l, no] } };
  });
  const hizliUygula = () => {
    const harf = hizli.toUpperCase().replace(/[^A-E_ .-]/g, "").replace(/[ .-]/g, "_").split("");
    setDurum((d) => {
      const c: Record<string, string> = {};
      t.sorular.forEach((s: any, i: number) => { if (harf[i] && harf[i] !== "_") c[s.no] = harf[i]; });
      return { ...d, [t.id]: { ...d[t.id], cevaplar: c } };
    });
    setHizli("");
    if (!calisiyor) setCalisiyor(true);
  };

  // klavye: 1-5 / a-e ile aktif soruyu isaretle, asagi/yukari ile soru degistir
  useEffect(() => {
    const f = (e: KeyboardEvent) => {
      if (!t || sonuc || (e.target as HTMLElement).tagName === "INPUT") return;
      const nolar = t.sorular.map((s: any) => s.no);
      const idx = aktifSoru == null ? -1 : nolar.indexOf(aktifSoru);
      if (e.key === "ArrowDown" || e.key === "j") { e.preventDefault(); setAktifSoru(nolar[Math.min(nolar.length - 1, idx + 1)]); }
      if (e.key === "ArrowUp" || e.key === "k") { e.preventDefault(); setAktifSoru(nolar[Math.max(0, idx - 1)]); }
      const m = /^[a-e]$/i.test(e.key) ? e.key.toUpperCase() : /^[1-5]$/.test(e.key) ? "ABCDE"[Number(e.key) - 1] : null;
      if (m && aktifSoru != null && harfler.includes(m)) {
        isaretle(aktifSoru, m);
        setTimeout(() => setAktifSoru(nolar[Math.min(nolar.length - 1, idx + 1)]), 120);
      }
    };
    window.addEventListener("keydown", f);
    return () => window.removeEventListener("keydown", f);
  });

  const bitir = async () => {
    if (!confirm(denemeModu ? "Deneme bitirilsin ve puanlansın mı?" : "Test bitirilsin ve puanlansın mı?")) return;
    setCalisiyor(false);
    if (denemeModu) {
      const r = await is(() => api("deneme_optik_kaydet", {
        kitap_id: kitap.id, ...denemeBilgi,
        testler: testler.map((tt) => ({ test_id: tt.id, cevaplar: durum[tt.id].cevaplar, sureler: durum[tt.id].sureler, islenmemis: durum[tt.id].islenmemis, sure_dk: Math.round(durum[tt.id].gecen / 60) })),
      }));
      if (r) { setSonuc({ deneme: r }); degisti(); }
    } else {
      const r: any = await is(() => api("cozum_kaydet", { test_id: t.id, cevaplar: td!.cevaplar, sureler: td!.sureler, sure_sn: td!.gecen, islenmemis: td!.islenmemis }));
      if (r) {
        const hatalar = await api("hatalar", { filtre: { cozum_id: r.cozum_id } });
        // tekrar edilen eski hatalar da gorunsun
        const eski = r.yanlislar.filter((y: any) => y.hata_id && !hatalar.some((h: any) => h.id === y.hata_id));
        const ekHatalar = await Promise.all(eski.map((y: any) => api("hata_detay", { id: y.hata_id })));
        setSonuc({ test: r, hatalar: [...hatalar, ...ekHatalar].sort((a: any, b: any) => (a.soru_no || 0) - (b.soru_no || 0)) });
        degisti();
      }
    }
  };

  if (!t || !td) return <Yukleniyor />;
  if (sonuc) return <Sonuc sonuc={sonuc} t={t} kitap={kitap} />;
  const isaretli = Object.keys(td.cevaplar).length;
  const anahtarsiz = t.sorular.filter((s: any) => !s.cevap).length;
  const tavan = ayar?.sure_hedefleri?.[t.ders]?.tavan;
  return (
    <div className="ic" style={{ maxWidth: 1400 }}>
      <div className="ust">
        <div>
          <a href={`#/kitap?id=${kitap.id}`} className="small">← {kitap.ad}</a>
          <h1>{denemeModu ? "Deneme: " + kitap.ad : t.ad}</h1>
          <div className="muted small">{t.ders || kitap.ders} {t.konu ? "· " + t.konu : ""} · {t.sorular.length} soru {anahtarsiz ? <span className="durum-uyari">· {anahtarsiz} sorunun anahtarı yok</span> : null}</div>
        </div>
        <div className="satir">
          <div className="big mono" style={{ fontSize: 26, color: tavan && td.gecen / 60 > tavan ? "var(--bad)" : undefined }}>{sure(td.gecen)}</div>
          <button className="btn" onClick={() => setCalisiyor(!calisiyor)}>{calisiyor ? "Duraklat" : "Başlat"}</button>
          {kitap.pdf && <button className="btn" onClick={() => { setEkran(!ekran); localStorage.setItem("coz_ekran", ekran ? "0" : "1"); }}>{ekran ? "Sadece optik" : "Ekrandan çöz"}</button>}
          <button className="btn ana-btn" onClick={bitir}>Bitir ve puanla</button>
        </div>
      </div>
      {denemeModu && (
        <>
          <div className="kart" style={{ marginBottom: 12 }}>
            <div className="form-izgara">
              <label className="alan">Deneme adı<input type="text" value={denemeBilgi.ad} onChange={(e) => setDenemeBilgi({ ...denemeBilgi, ad: e.target.value })} /></label>
              <label className="alan">Tür<select value={denemeBilgi.tur} onChange={(e) => setDenemeBilgi({ ...denemeBilgi, tur: e.target.value })}><option>TYT</option><option>AYT</option><option>BRANŞ</option></select></label>
              <label className="alan">Tarih<input type="date" value={denemeBilgi.tarih} onChange={(e) => setDenemeBilgi({ ...denemeBilgi, tarih: e.target.value })} /></label>
              <label className="alan">Yayın<input type="text" value={denemeBilgi.yayin} onChange={(e) => setDenemeBilgi({ ...denemeBilgi, yayin: e.target.value })} /></label>
            </div>
          </div>
          <Sekmeler sekmeler={testler.map((tt, i) => [String(i), `${tt.ad} (${Object.keys(durum[tt.id]?.cevaplar || {}).length}/${tt.sorular.length}) ${sure(durum[tt.id]?.gecen)}`] as [string, string])} aktif={String(aktifTest)} sec={(k) => { setAktifTest(Number(k)); setAktifSoru(null); }} />
        </>
      )}
      <div style={{ display: "grid", gridTemplateColumns: ekran && sayfalar.length ? "minmax(0,1fr) 300px" : "1fr", gap: 14 }} className="coz-izgara">
        <style>{`@media (max-width: 900px){ .coz-izgara{ grid-template-columns: 1fr !important; } }`}</style>
        {ekran && sayfalar.length > 0 && (
          <div ref={kap} className="kart" style={{ padding: 8, maxHeight: "82vh", overflowY: "auto" }}>
            {sayfalar.map((s) => (
              <div key={s} style={{ marginBottom: 10 }}>
                <PdfSayfa yol={kitap.pdf} sayfa={s} genislik={Math.max(300, w - 20)}
                  kutular={t.sorular.filter((q: any) => q.sayfa === s && q.w != null).map((q: any) => ({ id: q.no, no: q.no, x: q.x, y: q.y, w: q.w, h: q.h, sinif: td.cevaplar[q.no] ? "" : "cizim" }))}
                  seciliId={aktifSoru} kutuTik={(b) => setAktifSoru(b.id)} />
              </div>
            ))}
          </div>
        )}
        <div className="kart" style={{ position: "sticky", top: 0, alignSelf: "start", maxHeight: "86vh", overflowY: "auto" }}>
          <div className="satir ayri"><h2>Optik</h2><span className="small muted">{isaretli}/{t.sorular.length}</span></div>
          <div className="satir" style={{ marginBottom: 8 }}>
            <input type="text" className="esnek mono" placeholder="Hızlı: ABCD_E…" value={hizli} onChange={(e) => setHizli(e.target.value)} onKeyDown={(e) => e.key === "Enter" && hizliUygula()} />
            <button className="btn kucuk" onClick={hizliUygula} disabled={!hizli}>Doldur</button>
          </div>
          <div className="optik">
            {t.sorular.map((s: any) => (
              <div key={s.no} className={"optik-satir" + (aktifSoru === s.no ? " aktif" : "")} onClick={() => setAktifSoru(s.no)}>
                <span className="no">{s.no}</span>
                {harfler.map((h) => (
                  <button key={h} className={"sik" + (td.cevaplar[s.no] === h ? " secili" : "")} onClick={(e) => { e.stopPropagation(); isaretle(s.no, h); }}>{h}</button>
                ))}
                <button className={"btn kucuk hayalet" + (td.islenmemis.includes(s.no) ? " secili" : "")} title="İşlenmemiş konu (netten ayrı sayılır, hataya düşmez)" onClick={(e) => { e.stopPropagation(); islenmemisDegis(s.no); }}>İ</button>
                {td.sureler[s.no] ? <span className="small muted" style={{ width: 34, textAlign: "right" }}>{td.sureler[s.no]}s</span> : null}
              </div>
            ))}
          </div>
          <div className="ipucu" style={{ marginTop: 8 }}>Klavye: <kbd>↑</kbd><kbd>↓</kbd> soru, <kbd>A</kbd>-<kbd>E</kbd> ya da <kbd>1</kbd>-<kbd>5</kbd> işaretle. "İ" = işlenmemiş konu. Soru başı süre, aktif satıra yazılır.</div>
        </div>
      </div>
    </div>
  );
}

function Sonuc({ sonuc, t, kitap }: { sonuc: any; t: any; kitap: any }) {
  const [hatalar, setHatalar] = useState<any[]>(sonuc.hatalar || sonuc.deneme?.hatalar || []);
  const r = sonuc.test;
  const d = sonuc.deneme;
  const etiketsiz = hatalar.filter((h) => !h.etiket).length;
  return (
    <div className="ic yigin">
      <div className="ust">
        <div>
          <a href={`#/kitap?id=${kitap.id}`} className="small">← {kitap.ad}</a>
          <h1>{d ? d.ad : t.ad}: sonuç</h1>
        </div>
        <div className="satir">
          {d && <button className="btn" onClick={() => git("denemeler", { id: d.id })}>Deneme detayı</button>}
          <button className="btn" onClick={() => git("kitap", { id: kitap.id })}>Kitaba dön</button>
        </div>
      </div>
      {r && (
        <div className="dort">
          <div className="kart"><div className="small muted">Net</div><div className="big">{yuvarla(r.net)}</div></div>
          <div className="kart"><div className="small muted">Doğru</div><div className="big durum-iyi">{r.dogru}</div></div>
          <div className="kart"><div className="small muted">Yanlış</div><div className="big durum-kotu">{r.yanlis}</div></div>
          <div className="kart"><div className="small muted">Boş</div><div className="big">{r.bos}</div>{r.anahtarsiz ? <div className="small durum-uyari">{r.anahtarsiz} anahtarsız soru sayılmadı</div> : null}</div>
        </div>
      )}
      {d && (
        <div className="kart tablo-sar">
          <table className="tablo">
            <thead><tr><th>Test</th><th>D</th><th>Y</th><th>B</th><th>Net</th><th>Temiz net</th><th>Süre</th></tr></thead>
            <tbody>
              {d.testler.map((x: any) => (
                <tr key={x.id}><td>{x.ders}</td><td>{x.dogru}</td><td>{x.yanlis}</td><td>{x.bos}</td><td><b>{yuvarla(x.net)}</b></td><td>{yuvarla(x.temiz_net)}</td>
                  <td className={x.sure?.durum === "asildi" || x.sure?.durum === "az" ? "durum-kotu" : ""}>{x.sure?.metin || (x.sure_dk ? x.sure_dk + " dk" : "-")}</td></tr>
              ))}
              <tr><td><b>Toplam</b></td><td colSpan={3}></td><td><b>{yuvarla(d.toplam_net)}</b></td><td>{yuvarla(d.temiz_net)}</td><td></td></tr>
            </tbody>
          </table>
        </div>
      )}
      {r?.kapanan_tekrar?.length > 0 && <div className="iyi-kutu small">Daha önce yanlış yaptığın {r.kapanan_tekrar.length} soruyu bu sefer doğru çözdün, tekrar olarak sayıldı. </div>}
      {hatalar.length > 0 ? (
        <>
          <div className="satir ayri">
            <h2 style={{ margin: 0 }}>Yanlışlar ({hatalar.length}) {etiketsiz > 0 && <span className="durum-uyari small">· {etiketsiz} etiketsiz</span>}</h2>
            <span className="ipucu">Sıcağı sıcağına etiketle: B bilgi, D dikkat, Ş şık, Z zaman. 10 saniye.</span>
          </div>
          <div className="iki">
            {hatalar.map((h, i) => <HataKarti key={h.id} h={h} guncellendi={(y) => setHatalar((l) => l.map((x, j) => (j === i ? { ...x, ...y } : x)))} />)}
          </div>
        </>
      ) : (r && r.yanlis === 0 && <div className="iyi-kutu">Yanlış yok. Temiz iş. ✓</div>)}
      {r?.yanlislar?.some((y: any) => y.islenmemis) && <div className="small muted">İşlenmemiş konudaki yanlışlar hata defterine eklenmedi.</div>}
    </div>
  );
}
