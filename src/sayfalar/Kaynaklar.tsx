import { useState } from "react";
import { api, degisti, guzelTarih, useApi } from "../api";
import { useAyar } from "../App";
import { Bar, Bos, git, Modal, useIs, Yukleniyor } from "../ui";

const DURUM: Record<string, [string, string]> = {
  yetisir: ["Yetişir", "durum-iyi"], geride: ["Geride", "durum-kotu"], bitti: ["Bitti", "durum-iyi"], belirsiz: ["Tempo yok", "muted"],
};

export default function Kaynaklar({ p }: { p: any }) {
  const { veri, yenile } = useApi<any[]>("kaynaklar", { hepsi: true });
  const [duzenle, setDuzenle] = useState<any>(null);
  if (p.id) return <KaynakDetay id={Number(p.id)} />;
  if (!veri) return <Yukleniyor />;
  const aktif = veri.filter((k) => k.aktif);
  const pasif = veri.filter((k) => !k.aktif);
  return (
    <div className="ic yigin">
      <div className="ust">
        <div><h1>Kaynaklar</h1><div className="muted small">Bir konu kaynağı + bir soru kaynağı. Aynı anda en fazla 3 ana iş.</div></div>
        <button className="btn ana-btn" onClick={() => setDuzenle({ aktif: 1, tur: "VDK", birim_turu: "sayfa", toplam: 0, konum: 0 })}>+ Kaynak</button>
      </div>
      {aktif.filter((k) => k.rol === "konu").length > 3 && <div className="uyari-kutu small">{aktif.filter((k) => k.rol === "konu").length} aktif konu kaynağı var. Kuralın: aynı anda en fazla 3 ana iş. Fazla kaynak = hiçbirini bitirememe riski.</div>}
      <div className="izgara">{aktif.map((k) => <KaynakKart key={k.id} k={k} yenile={yenile} duzenle={() => setDuzenle(k)} />)}</div>
      {pasif.length > 0 && (
        <>
          <h3 style={{ marginTop: 20 }}>Sırada / pasif</h3>
          <div className="izgara">{pasif.map((k) => <KaynakKart key={k.id} k={k} yenile={yenile} duzenle={() => setDuzenle(k)} />)}</div>
        </>
      )}
      {duzenle && <KaynakForm k={duzenle} kapat={() => setDuzenle(null)} kaydedildi={() => { setDuzenle(null); yenile(); degisti(); }} />}
    </div>
  );
}

function KaynakKart({ k, yenile, duzenle }: { k: any; yenile: () => void; duzenle: () => void }) {
  const is = useIs();
  const [m, setM] = useState("");
  const t = k.tempo;
  const [d, sinif] = DURUM[t.durum] || DURUM.belirsiz;
  const ekle = async () => {
    if (!m) return;
    await is(() => api("ilerleme_ekle", { kaynak_id: k.id, miktar: Number(m) }), `+${m} ${k.birim_turu}`);
    setM(""); yenile(); degisti();
  };
  return (
    <div className="kart" style={{ opacity: k.aktif ? 1 : 0.7 }}>
      <div className="satir ayri">
        <a href={`#/kaynaklar?id=${k.id}`} className="satir" style={{ gap: 8, color: "var(--text)", textDecoration: "none", fontWeight: 600 }}>
          <span className="renk-nokta" style={{ background: k.renk || "var(--accent)" }} />{k.ad}
        </a>
        <button className="btn hayalet kucuk" onClick={duzenle}>✎</button>
      </div>
      <div className="small muted">{k.ders} · {k.tur}{k.rol ? ` · ${k.rol === "konu" ? "konu kaynağı" : "soru kaynağı"}` : ""}</div>
      <div style={{ margin: "10px 0 6px" }}><Bar yuzde={t.yuzde} renk={k.renk} /></div>
      <div className="satir ayri small">
        <span>{k.konum}/{k.toplam || "?"} {k.birim_turu} (%{t.yuzde})</span>
        <span className={sinif}>{d}</span>
      </div>
      <div className="small muted" style={{ marginTop: 4 }}>
        Tempo {t.hiz}/gün · tahmini bitiş {guzelTarih(t.tahmini_bitis)}
        {k.hedef_tarih && <> · hedef {guzelTarih(k.hedef_tarih)}{t.gerekli_gunluk != null && <> (günde {t.gerekli_gunluk} gerek)</>}</>}
      </div>
      {!k.toplam && <div className="small durum-uyari" style={{ marginTop: 4 }}>Toplam birim girilmemiş, tempo hesaplanamaz. ✎ ile düzelt.</div>}
      <div className="satir" style={{ marginTop: 10 }}>
        <input type="number" placeholder={`+ ${k.birim_turu}`} value={m} onChange={(e) => setM(e.target.value)} onKeyDown={(e) => e.key === "Enter" && ekle()} style={{ width: 100 }} />
        <button className="btn kucuk" onClick={ekle}>Ekle</button>
        <button className="btn kucuk hayalet" onClick={() => git("kaynaklar", { id: k.id })}>Detay →</button>
      </div>
    </div>
  );
}

export function KaynakForm({ k, kapat, kaydedildi }: { k: any; kapat: () => void; kaydedildi: () => void }) {
  const { ayar } = useAyar();
  const is = useIs();
  const [f, setF] = useState<any>({ ...k });
  const s = (a: string) => (e: any) => setF({ ...f, [a]: e.target.type === "checkbox" ? (e.target.checked ? 1 : 0) : e.target.value });
  const kaydet = async () => {
    const veri = { ...f, toplam: Number(f.toplam || 0), konum: Number(f.konum || 0), hedef_tarih: f.hedef_tarih || null };
    delete veri.tempo;
    const r = await is(() => api("kaydet", { tablo: "kaynak", veri }), "Kaydedildi");
    if (r) kaydedildi();
  };
  return (
    <Modal baslik={k.id ? "Kaynağı düzenle" : "Yeni kaynak"} kapat={kapat}>
      <div className="form-izgara">
        <label className="alan" style={{ gridColumn: "1/-1" }}>Ad<input type="text" value={f.ad || ""} onChange={s("ad")} autoFocus /></label>
        <label className="alan">Ders<select value={f.ders || ""} onChange={s("ders")}><option value="">-</option>{(ayar?.dersler || []).map((d: string) => <option key={d}>{d}</option>)}</select></label>
        <label className="alan">Tür<select value={f.tur} onChange={s("tur")}>{["VDK", "Soru bankası", "Fasikül", "Deneme", "Kamp", "Diğer"].map((x) => <option key={x}>{x}</option>)}</select></label>
        <label className="alan">Rol<select value={f.rol || ""} onChange={s("rol")}><option value="">-</option><option value="konu">Konu kaynağı</option><option value="soru">Soru kaynağı</option></select></label>
        <label className="alan">Birim<select value={f.birim_turu} onChange={s("birim_turu")}>{["sayfa", "video", "test", "fasikül", "konu", "soru"].map((x) => <option key={x}>{x}</option>)}</select></label>
        <label className="alan">Toplam<input type="number" value={f.toplam} onChange={s("toplam")} /></label>
        <label className="alan">Şu anki konum<input type="number" value={f.konum} onChange={s("konum")} /></label>
        <label className="alan">Hedef bitiş<input type="date" value={f.hedef_tarih || ""} onChange={s("hedef_tarih")} /></label>
        <label className="alan">Renk<input type="color" value={f.renk || "#3b6cf6"} onChange={s("renk")} style={{ height: 36, width: "100%" }} /></label>
        <label className="alan" style={{ flexDirection: "row", alignItems: "center", gap: 8 }}><input type="checkbox" checked={!!f.aktif} onChange={s("aktif")} />Aktif</label>
        <label className="alan" style={{ gridColumn: "1/-1" }}>Not<textarea rows={2} value={f.notlar || ""} onChange={s("notlar")} /></label>
      </div>
      <div className="satir ayri" style={{ marginTop: 16 }}>
        {k.id ? <button className="btn tehlike" onClick={async () => { if (confirm("Kaynak ve ilerleme geçmişi silinsin mi?")) { await is(() => api("sil", { tablo: "kaynak", id: k.id })); kaydedildi(); } }}>Sil</button> : <span />}
        <div className="satir"><button className="btn" onClick={kapat}>Vazgeç</button><button className="btn ana-btn" onClick={kaydet} disabled={!f.ad}>Kaydet</button></div>
      </div>
    </Modal>
  );
}

function KaynakDetay({ id }: { id: number }) {
  const { veri: k, yenile } = useApi<any>("kaynak_detay", { id }, [id]);
  const is = useIs();
  const [toplu, setToplu] = useState("");
  const [duzenle, setDuzenle] = useState(false);
  if (!k) return <Yukleniyor />;
  const t = k.tempo;
  const maks = Math.max(1, ...k.seri.map((s: any) => s.miktar));
  const kutu = async (konu: any, alan: string) => { await is(() => api("konu_durum", { id: konu.id, alan })); yenile(); };
  let tema = "";
  return (
    <div className="ic yigin">
      <div className="ust">
        <div>
          <a href="#/kaynaklar" className="small">← Kaynaklar</a>
          <h1 className="satir"><span className="renk-nokta" style={{ background: k.renk, width: 14, height: 14 }} />{k.ad}</h1>
          <div className="muted small">{k.ders} · {k.tur} · {k.hatalar} hata kaydı</div>
        </div>
        <button className="btn" onClick={() => setDuzenle(true)}>Düzenle</button>
      </div>
      <div className="dort">
        <div className="kart"><div className="small muted">İlerleme</div><div className="big">%{t.yuzde}</div><div className="small muted">{k.konum}/{k.toplam || "?"} {k.birim_turu}</div></div>
        <div className="kart"><div className="small muted">Tempo (7 gün)</div><div className="big">{t.hiz}</div><div className="small muted">{k.birim_turu}/gün</div></div>
        <div className="kart"><div className="small muted">Tahmini bitiş</div><div className="big" style={{ fontSize: 20 }}>{guzelTarih(t.tahmini_bitis)}</div><div className="small muted">geçen hafta: {guzelTarih(t.onceki_tahmin)}</div></div>
        <div className="kart"><div className="small muted">Hedef</div><div className="big" style={{ fontSize: 20 }}>{guzelTarih(k.hedef_tarih)}</div>
          <div className={"small " + (t.durum === "geride" ? "durum-kotu" : "muted")}>{t.gerekli_gunluk != null ? `günde ${t.gerekli_gunluk} ${k.birim_turu} gerek` : "hedef yok"}</div></div>
      </div>
      <div className="kart">
        <h2>Son 30 gün</h2>
        <div style={{ display: "flex", alignItems: "flex-end", gap: 3, height: 90 }}>
          {k.seri.map((s: any) => (
            <div key={s.tarih} title={`${s.tarih}: ${s.miktar}`} style={{ flex: 1, height: `${(s.miktar / maks) * 100}%`, minHeight: 2, background: s.miktar ? k.renk || "var(--accent)" : "var(--panel2)", borderRadius: 3 }} />
          ))}
        </div>
      </div>
      <div className="iki">
        <div className="kart">
          <div className="satir ayri"><h2>Konular (yol haritası)</h2><span className="ipucu">VDK → Soru → Tekrar</span></div>
          {k.konular.length === 0 && <Bos>Konu yok. Aşağıdan toplu ekle.</Bos>}
          <table className="tablo">
            <tbody>
              {k.konular.map((c: any) => {
                const temaSatir = c.tema && c.tema !== tema ? ((tema = c.tema), <tr key={"t" + c.id}><td colSpan={4} className="small muted" style={{ fontWeight: 700 }}>{c.tema}</td></tr>) : null;
                return [temaSatir, (
                  <tr key={c.id}>
                    <td>{c.ad}</td>
                    {["vdk", "soru", "tekrar"].map((a) => (
                      <td key={a} style={{ width: 70 }}>
                        <label className="satir small" style={{ gap: 4 }}><input type="checkbox" checked={!!c[a]} onChange={() => kutu(c, a)} />{a === "vdk" ? "VDK" : a === "soru" ? "Soru" : "Tekrar"}</label>
                      </td>
                    ))}
                  </tr>
                )];
              })}
            </tbody>
          </table>
          <hr />
          <label className="alan">Toplu konu ekle (her satır bir konu, "# Tema 3" satırı temayı değiştirir)
            <textarea rows={4} value={toplu} onChange={(e) => setToplu(e.target.value)} placeholder={"# Tema 3\nAlgoritma\nİstatistiksel araştırma süreci"} />
          </label>
          <button className="btn" style={{ marginTop: 8 }} disabled={!toplu.trim()} onClick={async () => { await is(() => api("konu_toplu_ekle", { kaynak_id: id, satirlar: toplu }), "Eklendi"); setToplu(""); yenile(); }}>Ekle</button>
        </div>
        <div className="kart">
          <h2>İlerleme geçmişi</h2>
          {k.ilerlemeler.length === 0 && <Bos>Kayıt yok.</Bos>}
          <div className="liste">
            {k.ilerlemeler.map((i: any) => (
              <div key={i.id} className="satir ayri small">
                <span>{guzelTarih(i.tarih)} <span className="muted">{i.notlar || ""}</span></span>
                <span className="satir"><b>{i.miktar > 0 ? "+" : ""}{i.miktar}</b><span className="muted">→ {i.konum_sonra}</span></span>
              </div>
            ))}
          </div>
        </div>
      </div>
      {duzenle && <KaynakForm k={k} kapat={() => setDuzenle(false)} kaydedildi={() => { setDuzenle(false); yenile(); }} />}
    </div>
  );
}
