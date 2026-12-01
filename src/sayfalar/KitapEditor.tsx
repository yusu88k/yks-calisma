import { useEffect, useMemo, useRef, useState } from "react";
import { api, degisti, guzelTarih, kopyala, useApi, yuvarla } from "../api";
import { sayfaSayisi } from "../pdf";
import { git, Modal, PdfSayfa, Sekmeler, useBildir, useGenislik, useIs, Yukleniyor } from "../ui";
import { KitapForm } from "./Kitaplar";

export default function KitapEditor({ p }: { p: any }) {
  const id = Number(p.id);
  const { veri: k, yenile } = useApi<any>("kitap_detay", { id }, [id]);
  const [sekme, setSekme] = useState(p.test ? "editor" : "testler");
  const [duzenle, setDuzenle] = useState(false);
  const is = useIs();
  const bildir = useBildir();
  if (!k) return <Yukleniyor />;
  return (
    <div className="ic">
      <div className="ust">
        <div>
          <a href="#/kitaplar" className="small">← Kitaplar</a>
          <h1>{k.ad}</h1>
          <div className="muted small">{k.ders || "-"} · {k.yayin || "-"} · {k.tur} · {k.testler.length} test {k.pdf ? "" : "· PDF yok (sadece optik)"}</div>
        </div>
        <div className="satir">
          {k.tur === "deneme" && k.testler.length > 0 && <button className="btn ana-btn" onClick={() => git("coz", { kitap: id, deneme: 1 })}>Deneme olarak çöz</button>}
          <button className="btn" onClick={async () => { const r = await is(() => api("kitap_disa_aktar", { id })); if (r && (await kopyala(JSON.stringify(r, null, 2)))) bildir("Paket JSON panoya kopyalandı"); }}>Paketi kopyala</button>
          <button className="btn" onClick={() => setDuzenle(true)}>Düzenle</button>
        </div>
      </div>
      <Sekmeler sekmeler={[["testler", "Testler"], ["editor", "Sayfa editörü (soru kutuları)"]]} aktif={sekme} sec={setSekme} />
      {sekme === "testler" && <Testler k={k} yenile={yenile} editoreGit={(tid) => { git("kitap", { id, test: tid }); setSekme("editor"); }} />}
      {sekme === "editor" && (k.pdf ? <Editor k={k} yenile={yenile} baslangicTest={p.test ? Number(p.test) : undefined} /> : <div className="uyari-kutu">Bu kitabın PDF'i yok. "Düzenle" ile PDF ekleyebilirsin.</div>)}
      {duzenle && <KitapForm k={k} kapat={() => setDuzenle(false)} kaydedildi={() => { setDuzenle(false); yenile(); }} />}
      <div style={{ marginTop: 30 }}>
        <button className="btn tehlike kucuk" onClick={async () => {
          if (!confirm(`"${k.ad}" kitabı, testleri ve çözümleri silinsin mi? (Hata defterindeki kayıtlar kalır ama kırpıntıları gider.)`)) return;
          await is(() => api("sil", { tablo: "kitap", id })); degisti(); git("kitaplar");
        }}>Kitabı sil</button>
      </div>
    </div>
  );
}

function Testler({ k, yenile, editoreGit }: { k: any; yenile: () => void; editoreGit: (tid: number) => void }) {
  const is = useIs();
  const [yeni, setYeni] = useState<any>(null);
  const [anahtar, setAnahtar] = useState<any>(null);
  return (
    <div className="yigin">
      <div className="kart tablo-sar">
        <table className="tablo">
          <thead><tr><th>Test</th><th>Konu</th><th>Sayfa</th><th>Soru</th><th>Son çözüm</th><th></th></tr></thead>
          <tbody>
            {k.testler.map((t: any) => (
              <tr key={t.id}>
                <td><b>{t.ad}</b><div className="small muted">{t.ders || k.ders}</div></td>
                <td className="small">{t.konu || "-"}</td>
                <td className="small">{t.sayfa_bas ? `${t.sayfa_bas}${t.sayfa_bit && t.sayfa_bit !== t.sayfa_bas ? "-" + t.sayfa_bit : ""}` : "-"}</td>
                <td className="small">{t.soru_sayisi}
                  <div className={t.anahtarli < t.soru_sayisi ? "durum-uyari" : "muted"}>{t.anahtarli} anahtar · {t.kutulu} kutu</div></td>
                <td className="small">{t.son_cozum ? <>{t.son_cozum.dogru}D {t.son_cozum.yanlis}Y {t.son_cozum.bos}B · <b>{yuvarla(t.son_cozum.net)} net</b><div className="muted">{guzelTarih(t.son_cozum.tarih)} · {t.cozum_sayisi}×</div></> : <span className="muted">çözülmedi</span>}</td>
                <td>
                  <div className="satir" style={{ justifyContent: "flex-end" }}>
                    <button className="btn kucuk ana-btn" onClick={() => git("coz", { test: t.id })}>Çöz</button>
                    <button className="btn kucuk" onClick={() => setAnahtar(t)}>Anahtar</button>
                    {k.pdf && <button className="btn kucuk" onClick={() => editoreGit(t.id)}>Kutular</button>}
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
        {k.testler.length === 0 && <div className="bos">Test yok. Ekle ya da kitap paketini içe al.</div>}
      </div>
      <button className="btn" onClick={() => setYeni({ soru_sayisi: 12, sik_sayisi: k.tur === "deneme" ? 5 : 5 })}>+ Test ekle</button>
      {yeni && (
        <Modal baslik="Yeni test" kapat={() => setYeni(null)}>
          <div className="form-izgara">
            <label className="alan" style={{ gridColumn: "1/-1" }}>Ad<input type="text" value={yeni.ad || ""} onChange={(e) => setYeni({ ...yeni, ad: e.target.value })} autoFocus placeholder="Test 7" /></label>
            <label className="alan">Ders<input type="text" value={yeni.ders ?? k.ders ?? ""} onChange={(e) => setYeni({ ...yeni, ders: e.target.value })} /></label>
            <label className="alan">Konu<input type="text" value={yeni.konu || ""} onChange={(e) => setYeni({ ...yeni, konu: e.target.value })} /></label>
            <label className="alan">Soru sayısı<input type="number" value={yeni.soru_sayisi} onChange={(e) => setYeni({ ...yeni, soru_sayisi: Number(e.target.value) })} /></label>
            <label className="alan">Şık sayısı<select value={yeni.sik_sayisi} onChange={(e) => setYeni({ ...yeni, sik_sayisi: Number(e.target.value) })}><option value={5}>5 (A-E)</option><option value={4}>4 (A-D)</option></select></label>
            <label className="alan">PDF sayfa (baş)<input type="number" value={yeni.sayfa_bas || ""} onChange={(e) => setYeni({ ...yeni, sayfa_bas: Number(e.target.value) || null })} /></label>
            <label className="alan">PDF sayfa (son)<input type="number" value={yeni.sayfa_bit || ""} onChange={(e) => setYeni({ ...yeni, sayfa_bit: Number(e.target.value) || null })} /></label>
            <label className="alan" style={{ gridColumn: "1/-1" }}>Cevap anahtarı (opsiyonel)<input type="text" className="mono" value={yeni.anahtar || ""} onChange={(e) => setYeni({ ...yeni, anahtar: e.target.value.toUpperCase() })} placeholder="CADBEABD..." /></label>
          </div>
          <div className="satir" style={{ marginTop: 16, justifyContent: "flex-end" }}>
            <button className="btn ana-btn" disabled={!yeni.ad} onClick={async () => { if (await is(() => api("test_olustur", { kitap_id: k.id, ...yeni }), "Test eklendi")) { setYeni(null); yenile(); } }}>Ekle</button>
          </div>
        </Modal>
      )}
      {anahtar && <AnahtarModal t={anahtar} kapat={() => { setAnahtar(null); yenile(); }} />}
    </div>
  );
}

function AnahtarModal({ t, kapat }: { t: any; kapat: () => void }) {
  const { veri } = useApi<any>("test_detay", { id: t.id }, [t.id]);
  const is = useIs();
  const [metin, setMetin] = useState<string | null>(null);
  useEffect(() => { if (veri && metin == null) setMetin(veri.sorular.map((s: any) => s.cevap || "_").join("")); }, [veri]);
  if (!veri || metin == null) return null;
  return (
    <Modal baslik={`${t.ad}: cevap anahtarı`} kapat={kapat}>
      <div className="ipucu">Sırayla harfleri yaz (bilinmeyen için _). "1-A 2-C" biçimi de olur. Soru sayısından uzunsa yeni sorular eklenir.</div>
      <input type="text" className="mono" style={{ width: "100%", fontSize: 20, letterSpacing: 4, marginTop: 8 }} value={metin} onChange={(e) => setMetin(e.target.value.toUpperCase())} autoFocus />
      <div className="small muted" style={{ marginTop: 6 }}>{metin.replace(/[^A-Z_?]/g, "").length} harf · {veri.sorular.length} soru</div>
      <div className="satir" style={{ marginTop: 16, justifyContent: "flex-end" }}>
        <button className="btn ana-btn" onClick={async () => { if (await is(() => api("cevap_anahtari_gir", { test_id: t.id, anahtar: metin }), "Anahtar kaydedildi")) kapat(); }}>Kaydet</button>
      </div>
    </Modal>
  );
}

function Editor({ k, yenile, baslangicTest }: { k: any; yenile: () => void; baslangicTest?: number }) {
  const is = useIs();
  const [testId, setTestId] = useState<number | undefined>(baslangicTest ?? k.testler[0]?.id);
  const test = useApi<any>(testId ? "test_detay" : null, { id: testId }, [testId]);
  const [sayfa, setSayfa] = useState<number>(() => k.testler.find((t: any) => t.id === testId)?.sayfa_bas || 1);
  const [toplamSayfa, setToplamSayfa] = useState<number>(k.sayfa_sayisi || 0);
  const [secili, setSecili] = useState<any>(null);
  const [ekMod, setEkMod] = useState(false);
  const [zoom, setZoom] = useState(1);
  const kap = useRef<HTMLDivElement>(null);
  const w = useGenislik(kap, 700);
  useEffect(() => { sayfaSayisi(k.pdf).then(setToplamSayfa).catch(() => {}); }, [k.pdf]);
  useEffect(() => {
    const t = k.testler.find((t: any) => t.id === testId);
    if (t?.sayfa_bas) setSayfa(t.sayfa_bas);
    setSecili(null);
  }, [testId]);
  const sorular: any[] = test.veri?.sorular || [];
  const kutular = useMemo(() => {
    const out: any[] = [];
    for (const s of sorular) {
      if (s.w != null && s.sayfa === sayfa) out.push({ id: s.id, no: s.no, x: s.x, y: s.y, w: s.w, h: s.h, sinif: s.cevap ? "" : "yanlis" });
      (s.ekler || []).forEach((e: any, i: number) => e.sayfa === sayfa && out.push({ id: `${s.id}-e${i}`, no: s.no, x: e.x, y: e.y, w: e.w, h: e.h }));
    }
    return out;
  }, [sorular, sayfa]);
  const sonraki = sorular.find((s) => s.w == null);
  const ciz = async (b: { x: number; y: number; w: number; h: number }) => {
    if (!testId) return;
    let hedef = secili || sonraki;
    if (!hedef) {
      // yeni soru ekle
      const no = (sorular[sorular.length - 1]?.no || 0) + 1;
      await is(() => api("soru_kaydet", { test_id: testId, no, sayfa, ...b }));
    } else if (ekMod && hedef.w != null) {
      const ekler = [...(hedef.ekler || []), { sayfa, ...b }];
      await is(() => api("soru_kaydet", { test_id: testId, no: hedef.no, ekler }));
      setEkMod(false);
    } else {
      await is(() => api("soru_kaydet", { test_id: testId, no: hedef.no, sayfa, ...b }));
    }
    setSecili(null);
    await test.yenile();
    yenile();
  };
  const seciliSoru = secili ? sorular.find((s) => s.id === secili.id) : null;
  const guncelle = async (alan: any) => {
    if (!seciliSoru) return;
    await is(() => api("soru_kaydet", { test_id: testId, no: seciliSoru.no, ...alan }));
    await test.yenile();
    yenile();
  };
  useEffect(() => {
    const f = (e: KeyboardEvent) => {
      if ((e.target as HTMLElement).tagName === "INPUT") return;
      if (e.key === "ArrowRight") setSayfa((s) => Math.min(toplamSayfa || 9999, s + 1));
      if (e.key === "ArrowLeft") setSayfa((s) => Math.max(1, s - 1));
      if (e.key === "Escape") setSecili(null);
      if (seciliSoru && /^[a-eA-E]$/.test(e.key)) guncelle({ cevap: e.key.toUpperCase() });
      if (seciliSoru && e.key === "Delete") guncelle({ x: null, y: null, w: null, h: null, ekler: null });
    };
    window.addEventListener("keydown", f);
    return () => window.removeEventListener("keydown", f);
  });
  return (
    <div style={{ display: "grid", gridTemplateColumns: "minmax(0,1fr) 300px", gap: 14 }} className="editor-izgara">
      <style>{`@media (max-width: 900px){ .editor-izgara{ grid-template-columns: 1fr !important; } }`}</style>
      <div className="kart" style={{ padding: 10 }}>
        <div className="satir ayri" style={{ marginBottom: 8 }}>
          <div className="satir">
            <button className="btn kucuk" onClick={() => setSayfa(Math.max(1, sayfa - 1))}>←</button>
            <input type="number" value={sayfa} onChange={(e) => setSayfa(Math.max(1, Number(e.target.value) || 1))} style={{ width: 70 }} />
            <span className="small muted">/ {toplamSayfa || "?"}</span>
            <button className="btn kucuk" onClick={() => setSayfa(Math.min(toplamSayfa || 9999, sayfa + 1))}>→</button>
            {k.sayfa_ofset ? <span className="small muted">kitapta s.{sayfa - k.sayfa_ofset}</span> : null}
          </div>
          <div className="satir">
            <button className="btn kucuk" onClick={() => setZoom(Math.max(0.5, zoom - 0.25))}>−</button>
            <span className="small">{Math.round(zoom * 100)}%</span>
            <button className="btn kucuk" onClick={() => setZoom(Math.min(2.5, zoom + 0.25))}>+</button>
          </div>
        </div>
        <div className="ipucu" style={{ marginBottom: 8 }}>
          Sürükleyerek kutu çiz: {secili ? <b>soru {seciliSoru?.no} {ekMod ? "(ek kutu)" : "(yeniden)"}</b> : sonraki ? <b>sıradaki kutusuz soru: {sonraki.no}</b> : <b>yeni soru eklenir</b>}. Kutuya tıkla: seç. Seçiliyken A-E: cevap, Delete: kutuyu sil, ←/→: sayfa.
        </div>
        <div ref={kap} style={{ overflow: "auto", maxHeight: "78vh" }}>
          <PdfSayfa yol={k.pdf} sayfa={sayfa} genislik={Math.round(Math.max(300, w - 4) * zoom)} kutular={kutular} ciz={ciz} seciliId={secili?.id}
            kutuTik={(b) => { const id = typeof b.id === "string" ? Number(String(b.id).split("-")[0]) : b.id; setSecili({ id }); }} />
        </div>
      </div>
      <div className="yigin">
        <div className="kart">
          <label className="alan">Test
            <select value={testId || ""} onChange={(e) => setTestId(Number(e.target.value))}>
              {k.testler.map((t: any) => <option key={t.id} value={t.id}>{t.ad} ({t.kutulu}/{t.soru_sayisi})</option>)}
            </select>
          </label>
          {test.veri && (
            <div className="satir small" style={{ marginTop: 8 }}>
              <span>Sayfa aralığı:</span>
              <button className="btn kucuk" onClick={async () => { await is(() => api("kaydet", { tablo: "test", veri: { id: testId, sayfa_bas: sayfa, sayfa_bit: Math.max(sayfa, test.veri.sayfa_bit || sayfa) } })); test.yenile(); yenile(); }}>baş = {sayfa}</button>
              <button className="btn kucuk" onClick={async () => { await is(() => api("kaydet", { tablo: "test", veri: { id: testId, sayfa_bit: sayfa } })); test.yenile(); yenile(); }}>son = {sayfa}</button>
              <span className="muted">({test.veri.sayfa_bas || "?"}-{test.veri.sayfa_bit || "?"})</span>
            </div>
          )}
        </div>
        {seciliSoru && (
          <div className="kart">
            <div className="satir ayri"><h2>Soru {seciliSoru.no}</h2><button className="btn hayalet kucuk" onClick={() => setSecili(null)}>✕</button></div>
            <div className="satir" style={{ gap: 4 }}>
              {"ABCDE".slice(0, test.veri?.sik_sayisi || 5).split("").map((h) => (
                <button key={h} className={"sik" + (seciliSoru.cevap === h ? " secili" : "")} onClick={() => guncelle({ cevap: h })}>{h}</button>
              ))}
            </div>
            <label className="alan" style={{ marginTop: 10 }}>Konu<input type="text" defaultValue={seciliSoru.konu || ""} key={seciliSoru.id} onBlur={(e) => e.target.value !== (seciliSoru.konu || "") && guncelle({ konu: e.target.value })} /></label>
            <div className="satir" style={{ marginTop: 10 }}>
              <button className={"btn kucuk" + (ekMod ? " secili" : "")} onClick={() => setEkMod(!ekMod)} title="Soru iki sütuna ya da sayfaya taşıyorsa">+ ek kutu</button>
              <button className="btn kucuk tehlike" onClick={() => guncelle({ x: null, y: null, w: null, h: null, ekler: null })}>Kutuyu sil</button>
            </div>
          </div>
        )}
        <div className="kart" style={{ maxHeight: "55vh", overflowY: "auto" }}>
          <h2>Sorular</h2>
          <div className="optik">
            {sorular.map((s) => (
              <div key={s.id} className={"optik-satir" + (secili?.id === s.id ? " aktif" : "")} style={{ cursor: "pointer" }} onClick={() => { setSecili({ id: s.id }); if (s.sayfa) setSayfa(s.sayfa); }}>
                <span className="no">{s.no}</span>
                <span className="esnek small">{s.w != null ? `s.${s.sayfa}` : <span className="durum-uyari">kutu yok</span>}{s.konu ? ` · ${s.konu}` : ""}</span>
                <b className={s.cevap ? "" : "durum-kotu"}>{s.cevap || "?"}</b>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
