import { useEffect, useState } from "react";
import { api, cihaz, degisti, guzelTarih, useApi } from "../api";
import { Bos, git, IsiHaritasi, Modal, useBildir, useIs, Yukleniyor } from "../ui";
import { Play, Square } from "lucide-react";

export default function Bugun() {
  const { veri: b, yenile } = useApi<any>("bugun");
  const gecmis = useApi<any[]>("gun_gecmisi", { gun: 112 });
  const is = useIs();
  const [yeni, setYeni] = useState("");
  const [ozet, setOzet] = useState<string>("");
  const [tur, setTur] = useState("pc");
  useEffect(() => { cihaz().then(setTur); }, []);
  useEffect(() => setOzet(b?.ozet || ""), [b?.ozet]);
  if (!b) return <Yukleniyor />;
  const telefonBos = tur === "telefon" && b.gorevler.length === 0 && !b.zincir.en_uzun;

  const tik = async (g: any, miktar?: number) => {
    await is(() => api("gorev_tik", { id: g.id, ...(miktar != null ? { miktar, tamam: true } : {}) }));
    yenile(); gecmis.yenile(); degisti();
  };
  const ekle = async () => {
    if (!yeni.trim()) return;
    await is(() => api("gorev_ekle", { baslik: yeni.trim(), tarih: b.tarih }));
    setYeni(""); yenile();
  };
  const mod = async (m: string | null) => { await is(() => api("gun_mod", { tarih: b.tarih, mod: m })); yenile(); };
  const z = b.zincir;
  const tamam = b.gorevler.filter((g: any) => g.tamam).length;

  return (
    <div className="ic yigin">
      {telefonBos && <a className="bilgi-kutu" href="#/esitleme" style={{ display: "block", color: "var(--text)" }}><b>Telefonda ilk açılış.</b> Kaynakların, kitapların ve hataların PC'de. Eşitleme'den PC'ye bağlan, hepsi gelsin.</a>}
      {b.gece_uyarisi && <div className="gece">{b.gece_uyarisi}</div>}
      <div className="ust">
        <div>
          <h1>{b.tarih_yazi}</h1>
          <div className="muted small">{b.asama ? `Aşama: ${b.asama.baslik}` : "Bugün"}</div>
        </div>
        <div className="satir">
          {b.modlar.map((m: any) => (
            <button key={m.kod} className={"btn kucuk" + (b.mod === m.kod ? " secili" : "")} onClick={() => mod(b.mod === m.kod && b.mod_elle ? null : m.kod)}>{m.ad}</button>
          ))}
        </div>
      </div>

      {z.uyari && <div className="uyari-kutu">{z.uyari}</div>}
      {b.mod === "sinav" && <div className="bilgi-kutu">Sınav haftası: zinciri koruma modu. Minimum gün yeterli, kendini zorlama.</div>}
      {b.mod === "hasta" && <div className="bilgi-kutu">Hasta modu: bugün zinciri kırmaz. Geçmiş olsun, dinlen.</div>}

      <div className="dort">
        <div className="kart" style={{ padding: 14 }}>
          <div className="small muted">Zincir</div>
          <div className="big" style={{ color: z.bugun_dolu ? "var(--ok)" : undefined }}>{z.zincir} gün</div>
          <div className="small muted">en uzun {z.en_uzun}</div>
        </div>
        <a className="kart" href="#/tekrar" style={{ padding: 14, textDecoration: "none", color: "inherit" }}>
          <div className="small muted">Bugünün hata tekrarı</div>
          <div className="big" style={{ color: b.hata_tekrar ? "var(--bad)" : undefined }}>{b.hata_tekrar}</div>
          <div className="small muted">{b.etiketsiz_hata ? `${b.etiketsiz_hata} etiketsiz hata` : "soru"}</div>
        </a>
        <a className="kart" href="#/kartlar" style={{ padding: 14, textDecoration: "none", color: "inherit" }}>
          <div className="small muted">Kural kartı</div>
          <div className="big">{b.kart_tekrar}</div>
          <div className="small muted">günü gelen</div>
        </a>
        <a className="kart" href="#/odak" style={{ padding: 14, textDecoration: "none", color: "inherit" }}>
          <div className="small muted">Odak</div>
          <div className="big">{Math.round(b.odak_dk)} dk</div>
          <div className="small muted">{b.aktif_oturum ? "oturum açık" : "bugün"}</div>
        </a>
      </div>

      <div className="iki">
        <div className="kart">
          <div className="satir ayri"><h2>Kontrol listesi</h2><span className="muted small">{tamam}/{b.gorevler.length}</span></div>
          {b.gorevler.length === 0 && <Bos>Bugün için görev yok. Ayarlar → Günlük şablon'dan rutin ekleyebilirsin.</Bos>}
          {b.gorevler.map((g: any) => <GorevSatir key={g.id} g={g} tik={tik} oturum={b.aktif_oturum} yenile={() => { yenile(); gecmis.yenile(); }} sil={async () => { await is(() => api("sil", { tablo: "gorev", id: g.id })); yenile(); }} />)}
          <div className="satir" style={{ marginTop: 10 }}>
            <input type="text" className="esnek" placeholder="Görev ekle (Enter)" value={yeni} onChange={(e) => setYeni(e.target.value)} onKeyDown={(e) => e.key === "Enter" && ekle()} />
            <button className="btn" onClick={ekle}>Ekle</button>
          </div>
          <hr />
          <div className="satir ayri">
            <div className="small muted">Kötü gün mü? 1 ders ya da 10 soru yap, zinciri koru.</div>
            <button className={"btn" + (b.minimum ? " secili" : "")} onClick={async () => { await is(() => api("minimum_gun", { tarih: b.tarih })); yenile(); gecmis.yenile(); }}>
              {b.minimum ? "✓ Minimum gün" : "Minimum gün"}
            </button>
          </div>
        </div>

        <div className="yigin">
          <div className="kart">
            <h2>Öneriler</h2>
            {b.oneriler.length === 0 && <div className="muted small">Her şey yolunda görünüyor.</div>}
            <div className="yigin" style={{ display: "grid", gap: 8 }}>
              {b.oneriler.map((o: any, i: number) => (
                <div key={i} className={o.tur === "uyari" ? "uyari-kutu small" : "bilgi-kutu small"}>{o.metin}</div>
              ))}
            </div>
          </div>
          <div className="kart">
            <h2>Hızlı işler</h2>
            <div className="satir">
              <button className="btn" onClick={() => git("sorular")}>Soru girişi</button>
              <button className="btn" onClick={() => git("hatalar", { yeni: 1 })}>Hata kaydı</button>
              <button className="btn" onClick={() => git("tekrar")}>Tekrar seansı</button>
              <button className="btn" onClick={() => git("odak")}>Odak başlat</button>
              <button className="btn" onClick={() => git("kitaplar")}>Test çöz</button>
              <button className="btn" onClick={() => git("kopru")}>Rapor çıkar</button>
            </div>
          </div>
          <div className="kart">
            <h2>Yaklaşan (7 gün)</h2>
            {b.yaklasan.length === 0 ? <div className="muted small">Takvim boş.</div> : (
              <div className="liste">
                {b.yaklasan.map((e: any) => (
                  <div key={e.id} className="satir ayri small"><span>{e.baslik}</span><span className="muted">{guzelTarih(e.bas)}</span></div>
                ))}
              </div>
            )}
          </div>
        </div>
      </div>

      <div className="kart">
        <div className="satir ayri"><h2>Günün özeti</h2><span className="ipucu">Ne çalıştın, neye takıldın? Haftalık rapora girer.</span></div>
        <textarea rows={3} value={ozet} placeholder="Fonksiyonlar 3 video. Bileşkede ters fonksiyonla karıştırdım…" onChange={(e) => setOzet(e.target.value)}
          onBlur={() => ozet !== (b.ozet || "") && is(() => api("gun_ozet", { tarih: b.tarih, ozet }), "Özet kaydedildi")} />
      </div>

      <div className="kart">
        <div className="satir ayri"><h2>Son 16 hafta</h2><span className="ipucu">yeşil = açık gün, açık yeşil = minimum gün, gri = hasta</span></div>
        <div style={{ overflowX: "auto" }}>{gecmis.veri && <IsiHaritasi gunler={gecmis.veri} />}</div>
      </div>
    </div>
  );
}

const saatYaz = (sn: number) => {
  const h = Math.floor(sn / 3600), m = Math.floor((sn % 3600) / 60), x = sn % 60;
  return `${h ? h + ":" : ""}${String(m).padStart(h ? 2 : 1, "0")}:${String(x).padStart(2, "0")}`;
};

function GorevSatir({ g, tik, sil, oturum, yenile }: { g: any; tik: (g: any, m?: number) => void; sil: () => void; oturum: any; yenile: () => void }) {
  const is = useIs();
  const [m, setM] = useState<string>(g.miktar ?? g.hedef_miktar ?? "");
  const [simdi, setSimdi] = useState(Date.now());
  const [bitir, setBitir] = useState(false);
  useEffect(() => setM(g.miktar ?? g.hedef_miktar ?? ""), [g.miktar, g.hedef_miktar]);
  const birim = g.birim_turu || "birim";
  const calisiyor = !!(oturum && g.kaynak_id && oturum.kaynak_id === g.kaynak_id);
  useEffect(() => {
    if (!calisiyor) return;
    const t = setInterval(() => setSimdi(Date.now()), 1000);
    return () => clearInterval(t);
  }, [calisiyor]);
  const gecen = calisiyor ? Math.max(0, Math.floor((simdi - new Date(oturum.bas).getTime()) / 1000)) : 0;
  const basla = async () => {
    await is(() => api("oturum_bas", { kaynak_id: g.kaynak_id, ders: g.kaynak_ders, is_adi: g.baslik, telefon: true }));
    degisti(); yenile();
  };
  return (
    <div className={"gorev" + (g.tamam ? " tamam" : "")}>
      <button className={"tikbtn" + (g.tamam ? " tamam" : "")} onClick={() => tik(g, !g.tamam && g.kaynak_id && m !== "" ? Number(m) : undefined)} aria-label="Tikle">✓</button>
      <div className="esnek">
        <div className="baslik satir" style={{ gap: 6 }}>{g.renk && <span className="renk-nokta" style={{ background: g.renk }} />}{g.baslik}</div>
        {g.kaynak_id && (
          <div className="small muted">
            {calisiyor ? <span style={{ color: "var(--accent-text)", fontWeight: 600, fontVariantNumeric: "tabular-nums" }}>Çalışıyorsun · {saatYaz(gecen)}</span>
              : <>{g.kaynak_ad} · {g.konum}/{g.toplam || "?"} {birim}{g.koken === "plan" ? " · Claude planı" : ""}</>}
          </div>
        )}
      </div>
      {g.kaynak_id && (
        <div className="satir gorev-miktar" style={{ gap: 4 }}>
          {calisiyor ? (
            <button className="btn kucuk ana-btn" onClick={() => setBitir(true)} title="Bitir ve kaydet"><Square size={13} fill="currentColor" />Bitir</button>
          ) : (
            <>
              {!g.tamam && <button className="btn kucuk" onClick={basla} title="Kronometreyi başlat"><Play size={13} fill="currentColor" /></button>}
              <button className="btn kucuk" onClick={() => setM(String(Math.max(0, Number(m || 0) - 1)))}>−</button>
              <input type="number" value={m} onChange={(e) => setM(e.target.value)} style={{ width: 54, textAlign: "center" }} title={`kaç ${birim}`}
                onBlur={() => g.tamam && String(g.miktar ?? "") !== m && tik(g, Number(m || 0))} />
              <button className="btn kucuk" onClick={() => setM(String(Number(m || 0) + 1))}>+</button>
            </>
          )}
        </div>
      )}
      {!calisiyor && <button className="btn hayalet kucuk muted" onClick={sil} title="Sil">✕</button>}
      {bitir && <BitirPenceresi g={g} gecen={gecen} kapat={() => setBitir(false)} bitti={() => { setBitir(false); degisti(); yenile(); }} />}
    </div>
  );
}

/** Kronometre bitince: sure kendiliginden; paragraf/soru kaynaginda dogru-yanlis; ilerleme; hepsi tek tusla. */
function BitirPenceresi({ g, gecen, kapat, bitti }: { g: any; gecen: number; kapat: () => void; bitti: () => void }) {
  const is = useIs();
  const bildir = useBildir();
  const soruMu = g.kaynak_rol === "soru" || g.kaynak_ders === "Paragraf" || ["fasikül", "test", "soru"].includes(g.birim_turu);
  const birimBir = ["fasikül", "test"].includes(g.birim_turu);
  const [dk, setDk] = useState(String(Math.max(1, Math.round(gecen / 60))));
  const [miktar, setMiktar] = useState<string>(String(birimBir ? 1 : g.hedef_miktar ?? ""));
  const [soru, setSoru] = useState<string>(g.kaynak_ders === "Paragraf" ? "30" : "");
  const [dogru, setDogru] = useState("");
  const [yanlis, setYanlis] = useState("");
  const kaydet = async (sadeceSure = false) => {
    const veri: any = { sure_dk: Number(dk) || 0 };
    if (!sadeceSure) {
      if (miktar !== "") veri.miktar = Number(miktar);
      if (soruMu && (dogru !== "" || yanlis !== "")) { veri.dogru = Number(dogru || 0); veri.yanlis = Number(yanlis || 0); if (soru !== "") veri.soru = Number(soru); veri.ders = g.kaynak_ders; }
    }
    const r: any = await is(() => api("oturum_tamamla", veri));
    if (!r) return;
    const parca = [`${veri.sure_dk} dk`];
    if (veri.dogru != null) parca.push(`${veri.dogru}D ${veri.yanlis}Y`);
    if (veri.miktar) parca.push(`+${veri.miktar} ${g.birim_turu || ""}`.trim());
    bildir(`${g.baslik}: ${parca.join(" · ")} kaydedildi`);
    bitti();
  };
  const alan = (deger: string, set: (x: string) => void, etiket: string, odak = false) => (
    <label className="alan">{etiket}<input type="number" inputMode="numeric" value={deger} autoFocus={odak} onChange={(e) => set(e.target.value)}
      onKeyDown={(e) => e.key === "Enter" && kaydet()} style={{ fontSize: 20, fontWeight: 600, textAlign: "center" }} /></label>
  );
  return (
    <Modal baslik={g.baslik} kapat={kapat}>
      <div className="form-izgara" style={{ gridTemplateColumns: soruMu ? "repeat(auto-fill, minmax(90px, 1fr))" : "1fr 1fr" }}>
        {alan(dk, setDk, "Süre (dk)")}
        {alan(miktar, setMiktar, `İlerleme (${g.birim_turu || "birim"})`)}
        {soruMu && alan(soru, setSoru, "Soru")}
        {soruMu && alan(dogru, setDogru, "Doğru", true)}
        {soruMu && alan(yanlis, setYanlis, "Yanlış")}
      </div>
      <div className="ipucu" style={{ marginTop: 10 }}>Kaydedince: süre odak istatistiğine, {soruMu ? "doğru/yanlış soru takibine, " : ""}ilerleme kaynağa yazılır, listede tiklenir.</div>
      <div className="satir ayri" style={{ marginTop: 16 }}>
        <button className="btn" onClick={() => kaydet(true)}>Sadece süreyi kaydet</button>
        <button className="btn ana-btn" onClick={() => kaydet()}>Kaydet</button>
      </div>
    </Modal>
  );
}
