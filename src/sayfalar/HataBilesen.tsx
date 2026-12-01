// Hata kartlari ve hizli etiketleme: optik sonucu, hata defteri ve tekrar ekranlarinda ortak.
import { useEffect, useState } from "react";
import { api, degisti, fotoKucult, guzelTarih, useApi } from "../api";
import { useAyar } from "../App";
import { Etiket, EtiketSecici, Modal, SoruGorseli, useBildir, useIs } from "../ui";

export function useKaliplar() {
  return useApi<any[]>("liste", { tablo: "kalip", sirala: "ad" });
}

/** Tek satirda etiket + neden + kalip: 10 saniye kurali */
export function HizliEtiket({ h, guncellendi, kompakt }: { h: any; guncellendi?: (h: any) => void; kompakt?: boolean }) {
  const is = useIs();
  const kaliplar = useKaliplar();
  const [neden, setNeden] = useState(h.neden || "");
  const [kal, setKal] = useState<string[]>(h.kaliplar || []);
  const [yeniKalip, setYeniKalip] = useState("");
  useEffect(() => { setNeden(h.neden || ""); setKal(h.kaliplar || []); }, [h.id]);
  const kaydet = async (alan: any) => {
    const r = await is(() => api("hata_guncelle", { id: h.id, ...alan }));
    if (r) { guncellendi?.({ ...h, ...r }); degisti(); }
  };
  const kalipDegis = (ad: string) => {
    const yeni = kal.includes(ad) ? kal.filter((x) => x !== ad) : [...kal, ad];
    setKal(yeni);
    kaydet({ kaliplar: yeni });
  };
  // Turkce hatalarinda paragraf kaliplari da, geometri hatalarinda matematik kaliplari da gelsin
  const AKRABA: Record<string, string[]> = { "Türkçe": ["Paragraf"], Paragraf: ["Türkçe"], Geometri: ["Matematik"], "AYT Matematik": ["Matematik"], Matematik: ["Geometri"] };
  const uyar = (d: string) => !d || !h.ders || d === h.ders || h.ders.includes(d) || (AKRABA[h.ders] || []).includes(d);
  const ilgili = (kaliplar.veri || []).filter((k) => uyar(k.ders) || kal.includes(k.ad));
  return (
    <div className="yigin" style={{ display: "grid", gap: 8 }}>
      <div className="satir">
        <EtiketSecici deger={h.etiket} sec={(e) => kaydet({ etiket: e })} kucuk={kompakt} />
        <input type="text" className="esnek" placeholder="Yanlış şık neden çekici geldi? (tek cümle)" value={neden} onChange={(e) => setNeden(e.target.value)}
          onBlur={() => neden !== (h.neden || "") && kaydet({ neden })} onKeyDown={(e) => e.key === "Enter" && (e.target as HTMLInputElement).blur()} />
      </div>
      <div className="satir" style={{ gap: 5 }}>
        {ilgili.map((k) => (
          <span key={k.id} className={"chip tik" + (kal.includes(k.ad) ? " secili" : "")} onClick={() => kalipDegis(k.ad)} title={k.cozum || ""}>{k.ad}</span>
        ))}
        <input type="text" placeholder="+ yeni kalıp" value={yeniKalip} onChange={(e) => setYeniKalip(e.target.value)} style={{ width: 130, padding: "2px 8px", fontSize: 12 }}
          onKeyDown={async (e) => {
            if (e.key !== "Enter" || !yeniKalip.trim()) return;
            await is(() => api("kaydet", { tablo: "kalip", veri: { ad: yeniKalip.trim(), ders: h.ders || null } }));
            kaliplar.yenile();
            kalipDegis(yeniKalip.trim());
            setYeniKalip("");
          }} />
      </div>
    </div>
  );
}

export function HataKarti({ h, guncellendi, ac }: { h: any; guncellendi?: (h: any) => void; ac?: () => void }) {
  return (
    <div className="kart" style={{ padding: 12 }}>
      <div className="satir ayri" style={{ marginBottom: 8 }}>
        <div className="satir small" style={{ gap: 6 }}>
          <Etiket e={h.etiket} />
          <b>{h.ders || "?"}</b><span className="muted">{h.konu || ""}</span>
        </div>
        <div className="satir small muted">
          {h.kaynak || ""} {h.test_ad ? `· ${h.test_ad}` : ""} {h.soru_no ? `· soru ${h.soru_no}` : ""}
          {ac && <button className="btn kucuk hayalet" onClick={ac}>Detay</button>}
        </div>
      </div>
      <SoruGorseli h={h} genislik={560} maxYukseklik={420} />
      <div className="satir small" style={{ margin: "8px 0" }}>
        <span>Senin: <b className="durum-kotu">{h.secilen || "boş"}</b></span>
        <span>Doğru: <b className="durum-iyi">{h.dogru_cevap || "?"}</b></span>
        <span className="muted">· {guzelTarih(h.tarih)} · {h.durum === "kapandi" ? "kapandı ✓" : `sonraki tekrar ${guzelTarih(h.sonraki_tekrar)}`}</span>
      </div>
      <HizliEtiket h={h} guncellendi={guncellendi} kompakt />
    </div>
  );
}

export function HataDetay({ id, kapat }: { id: number; kapat: () => void }) {
  const { veri: h, yenile } = useApi<any>("hata_detay", { id }, [id]);
  const is = useIs();
  const bildir = useBildir();
  const [kart, setKart] = useState<any>(null);
  if (!h) return null;
  const alan = (a: string) => ({
    defaultValue: h[a] ?? "",
    key: h.id + a,
    onBlur: async (e: any) => { if (String(e.target.value) !== String(h[a] ?? "")) { await is(() => api("hata_guncelle", { id, [a]: e.target.value || null })); yenile(); degisti(); } },
  });
  return (
    <Modal baslik={`Hata #${h.id}`} kapat={kapat} genis>
      <div className="iki">
        <div>
          <SoruGorseli h={h} genislik={620} />
          <div className="satir small" style={{ marginTop: 8 }}>
            <span>Senin: <b className="durum-kotu">{h.secilen || "boş"}</b></span>
            <span>Doğru: <b className="durum-iyi">{h.dogru_cevap || "?"}</b></span>
            {h.sure_sn ? <span className="muted">· {h.sure_sn} sn harcadın</span> : null}
          </div>
        </div>
        <div className="yigin">
          <HizliEtiket h={h} guncellendi={() => yenile()} />
          <div className="form-izgara">
            <label className="alan">Ders<input type="text" {...alan("ders")} /></label>
            <label className="alan">Konu<input type="text" {...alan("konu")} /></label>
            <label className="alan">Kaynak<input type="text" {...alan("kaynak")} /></label>
            <label className="alan">Sayfa<input type="number" {...alan("sayfa")} /></label>
            <label className="alan">Soru no<input type="number" {...alan("soru_no")} /></label>
            <label className="alan">Seçtiğim<input type="text" {...alan("secilen")} /></label>
            <label className="alan">Doğru<input type="text" {...alan("dogru_cevap")} /></label>
          </div>
          <label className="alan">Not / çözüm fikri<textarea rows={3} {...alan("notlar")} /></label>
          <div>
            <h3>Tekrar geçmişi</h3>
            {h.tekrarlar.length === 0 ? <div className="small muted">Henüz tekrar yok. Sonraki: {guzelTarih(h.sonraki_tekrar)}</div> : (
              <div className="satir" style={{ gap: 4 }}>
                {h.tekrarlar.map((t: any) => <span key={t.id} className="chip" title={`${t.tarih} (${t.baglam})`}>{t.sonuc ? "✓" : "✗"} {guzelTarih(t.tarih)}</span>)}
              </div>
            )}
            <div className="small muted" style={{ marginTop: 6 }}>Durum: {h.durum} · seviye {h.seviye} · sonraki {guzelTarih(h.sonraki_tekrar)}</div>
          </div>
          <div className="satir">
            <button className={"btn" + (h.yildiz ? " secili" : "")} onClick={async () => { await is(() => api("hata_guncelle", { id, yildiz: h.yildiz ? 0 : 1 })); yenile(); }}>{h.yildiz ? "★ Yıldızlı" : "☆ Yıldızla"}</button>
            <button className="btn" onClick={() => setKart({ on_yuz: `${h.ders || ""} / ${h.konu || ""}: kural?`, arka: "", neden: h.neden || "" })}>🃏 Kural kartı yap</button>
            {h.durum === "kapandi"
              ? <button className="btn" onClick={async () => { await is(() => api("hata_guncelle", { id, durum: "aktif", seviye: 0, sonraki_tekrar: new Date().toISOString().slice(0, 10) })); yenile(); }}>Yeniden aç</button>
              : <button className="btn" onClick={async () => { await is(() => api("hata_guncelle", { id, durum: "kapandi", sonraki_tekrar: null })); yenile(); degisti(); }}>Kapat</button>}
            <button className="btn tehlike" onClick={async () => { if (confirm("Hata silinsin mi?")) { await is(() => api("sil", { tablo: "hata", id })); degisti(); kapat(); } }}>Sil</button>
          </div>
        </div>
      </div>
      {kart && (
        <Modal baslik="Hatadan kural kartı" kapat={() => setKart(null)}>
          <label className="alan">Ön yüz (soru / kural adı)<textarea rows={2} value={kart.on_yuz} onChange={(e) => setKart({ ...kart, on_yuz: e.target.value })} /></label>
          <label className="alan" style={{ marginTop: 8 }}>Arka yüz (kural)<textarea rows={3} value={kart.arka} onChange={(e) => setKart({ ...kart, arka: e.target.value })} autoFocus /></label>
          <label className="alan" style={{ marginTop: 8 }}>Neden böyle<textarea rows={2} value={kart.neden} onChange={(e) => setKart({ ...kart, neden: e.target.value })} /></label>
          <label className="alan" style={{ marginTop: 8 }}>Sık hata<input type="text" value={kart.sik_hata || ""} onChange={(e) => setKart({ ...kart, sik_hata: e.target.value })} /></label>
          <div className="satir" style={{ marginTop: 14, justifyContent: "flex-end" }}>
            <button className="btn ana-btn" onClick={async () => { if (await is(() => api("kart_hatadan", { hata_id: id, ...kart }))) { bildir("Kart eklendi"); setKart(null); } }}>Kaydet</button>
          </div>
        </Modal>
      )}
    </Modal>
  );
}

/** Elle hata kaydi: kitaptan degil, defterden/okuldan/denemeden. Foto opsiyonel. */
export function HataEkleForm({ kapat, baslangic }: { kapat: () => void; baslangic?: any }) {
  const { ayar } = useAyar();
  const is = useIs();
  const bildir = useBildir();
  const [f, setF] = useState<any>(() => {
    let son: any = {};
    try { son = JSON.parse(localStorage.getItem("son_hata") || "{}"); } catch { /* bos */ }
    return { ders: son.ders || "", konu: son.konu || "", kaynak: son.kaynak || "", ...baslangic };
  });
  const [foto, setFoto] = useState<string | null>(null);
  const s = (a: string) => (e: any) => setF({ ...f, [a]: e.target.value });
  const kaydet = async (devam: boolean) => {
    let fotoYol = null;
    if (foto) {
      const r: any = await is(() => api("foto_kaydet", { base64: foto, uzanti: "jpg" }));
      if (!r) return;
      fotoYol = r.yol;
    }
    const veri = { ...f, foto: fotoYol, sayfa: f.sayfa ? Number(f.sayfa) : null, soru_no: f.soru_no ? Number(f.soru_no) : null, secilen: (f.secilen || "").toUpperCase(), dogru_cevap: (f.dogru_cevap || "").toUpperCase() };
    const r = await is(() => api("hata_ekle", veri));
    if (!r) return;
    try { localStorage.setItem("son_hata", JSON.stringify({ ders: f.ders, konu: f.konu, kaynak: f.kaynak })); } catch { /* bos */ }
    bildir("Hata kaydedildi");
    degisti();
    if (devam) { setF({ ders: f.ders, konu: f.konu, kaynak: f.kaynak, sayfa: f.sayfa }); setFoto(null); } else kapat();
  };
  return (
    <Modal baslik="Hata kaydı" kapat={kapat}>
      <div className="form-izgara">
        <label className="alan">Ders<select value={f.ders} onChange={s("ders")}><option value="">-</option>{(ayar?.dersler || []).map((d: string) => <option key={d}>{d}</option>)}</select></label>
        <label className="alan">Konu<input type="text" value={f.konu || ""} onChange={s("konu")} /></label>
        <label className="alan">Kaynak<input type="text" value={f.kaynak || ""} onChange={s("kaynak")} /></label>
        <label className="alan">Sayfa<input type="number" value={f.sayfa || ""} onChange={s("sayfa")} /></label>
        <label className="alan">Soru no<input type="number" value={f.soru_no || ""} onChange={s("soru_no")} autoFocus /></label>
        <label className="alan">Seçtiğim<input type="text" maxLength={1} value={f.secilen || ""} onChange={s("secilen")} /></label>
        <label className="alan">Doğru<input type="text" maxLength={1} value={f.dogru_cevap || ""} onChange={s("dogru_cevap")} /></label>
      </div>
      <div style={{ marginTop: 12 }}><EtiketSecici deger={f.etiket} sec={(e) => setF({ ...f, etiket: e })} /></div>
      <label className="alan" style={{ marginTop: 10 }}>Yanlış şık neden çekici geldi? (opsiyonel)<input type="text" value={f.neden || ""} onChange={s("neden")} /></label>
      <div className="satir" style={{ marginTop: 10 }}>
        <label className="btn">Fotoğraf<input type="file" accept="image/*" capture="environment" hidden onChange={async (e) => { const fl = e.target.files?.[0]; if (fl) setFoto(await fotoKucult(fl)); }} /></label>
        {foto && <img src={foto} style={{ height: 60, borderRadius: 6 }} />}
      </div>
      <div className="satir" style={{ marginTop: 16, justifyContent: "flex-end" }}>
        <button className="btn" onClick={() => kaydet(true)}>Kaydet + yeni</button>
        <button className="btn ana-btn" onClick={() => kaydet(false)}>Kaydet</button>
      </div>
    </Modal>
  );
}
