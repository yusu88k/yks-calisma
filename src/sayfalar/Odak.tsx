// Odak zamanlayici: blok + mola, kaynaga bagli oturum, "telefon cekmecede mi?"
import { useEffect, useRef, useState } from "react";
import { api, degisti, guzelTarih, useApi } from "../api";
import { useAyar } from "../App";
import { Modal, useIs, Yukleniyor } from "../ui";

const fmt = (sn: number) => `${String(Math.floor(Math.abs(sn) / 60)).padStart(2, "0")}:${String(Math.abs(sn) % 60).padStart(2, "0")}`;

export default function Odak() {
  const { ayar } = useAyar();
  const o = ayar?.odak || { blok_dk: 45, mola_dk: 10 };
  const { veri: oz, yenile } = useApi<any>("odak_ozet");
  const kaynaklar = useApi<any[]>("kaynaklar");
  const is = useIs();
  const [kaynak, setKaynak] = useState<string>("");
  const [isAdi, setIsAdi] = useState("");
  const [blok, setBlok] = useState<number>(o.blok_dk);
  const [soru, setSoru] = useState(false);
  const [bitir, setBitir] = useState(false);
  const [miktar, setMiktar] = useState("");
  const [mola, setMola] = useState<number | null>(null);
  const [simdi, setSimdi] = useState(Date.now());
  const [duraklama, setDuraklama] = useState<{ bas: number | null; toplam: number }>({ bas: null, toplam: 0 });
  const bildirildi = useRef(false);
  useEffect(() => { const t = setInterval(() => setSimdi(Date.now()), 1000); return () => clearInterval(t); }, []);
  if (!oz) return <Yukleniyor />;
  const aktif = oz.aktif;
  const gecen = aktif ? Math.floor((simdi - new Date(aktif.bas).getTime()) / 1000) - duraklama.toplam - (duraklama.bas ? Math.floor((simdi - duraklama.bas) / 1000) : 0) : 0;
  const hedef = (aktif?.plan_dk || blok) * 60;
  const kalan = hedef - gecen;
  if (aktif && kalan <= 0 && !bildirildi.current) {
    bildirildi.current = true;
    try {
      const ac = new AudioContext();
      [0, 0.35, 0.7].forEach((t) => {
        const os = ac.createOscillator(); const g = ac.createGain();
        os.frequency.value = 880; g.gain.value = 0.15;
        os.connect(g); g.connect(ac.destination);
        os.start(ac.currentTime + t); os.stop(ac.currentTime + t + 0.2);
      });
    } catch { /* ses yok */ }
  }
  const molaKalan = mola != null ? mola - simdi : 0;
  const basla = async (telefon: boolean) => {
    setSoru(false);
    bildirildi.current = false;
    setDuraklama({ bas: null, toplam: 0 });
    const k = (kaynaklar.veri || []).find((x) => String(x.id) === kaynak);
    await is(() => api("oturum_bas", { kaynak_id: k?.id || null, ders: k?.ders || null, is_adi: isAdi || null, telefon, plan_dk: blok }));
    setMola(null);
    yenile(); degisti();
  };
  const sonlandir = async () => {
    const dk = gecen / 60;
    await is(() => api("oturum_bitir", { id: aktif.id, sure_dk: Math.max(0, Math.round(dk * 10) / 10), miktar: miktar ? Number(miktar) : undefined }), "Oturum kaydedildi");
    setBitir(false); setMiktar("");
    setMola(Date.now() + o.mola_dk * 60000);
    yenile(); degisti();
  };
  const maks = Math.max(1, ...oz.gunluk.map((g: any) => g.dk));
  return (
    <div className="ic yigin">
      <div><h1>Odak</h1><div className="muted small">Masada geçen değil, oturumda geçen süre sayılır. Telefon çekmecede, PC'de tam ekran ders.</div></div>
      <div className="kart" style={{ textAlign: "center", padding: 28 }}>
        {aktif ? (
          <>
            <div className="small muted">{aktif.is_adi || (kaynaklar.veri || []).find((k) => k.id === aktif.kaynak_id)?.ad || aktif.ders || "Serbest çalışma"} {aktif.telefon ? "· telefon çekmecede" : "· telefon yanında"}</div>
            <div className="saat" style={{ color: kalan < 0 ? "var(--ok)" : undefined }}>{kalan < 0 ? "+" : ""}{fmt(kalan)}</div>
            <div className="small muted">{kalan < 0 ? `Blok bitti, ${o.mola_dk} dk mola hak ettin.` : `${Math.round(gecen / 60)} dk geçti`}</div>
            <div className="satir" style={{ justifyContent: "center", marginTop: 16 }}>
              {duraklama.bas ? (
                <button className="btn buyuk" onClick={() => setDuraklama({ bas: null, toplam: duraklama.toplam + Math.floor((Date.now() - duraklama.bas!) / 1000) })}>Devam</button>
              ) : <button className="btn buyuk" onClick={() => setDuraklama({ ...duraklama, bas: Date.now() })}>Duraklat</button>}
              <button className="btn ana-btn buyuk" onClick={() => setBitir(true)}>Bitir</button>
            </div>
          </>
        ) : mola != null && molaKalan > 0 ? (
          <>
            <div className="small muted">Mola</div>
            <div className="saat" style={{ color: "var(--ok)" }}>{fmt(Math.ceil(molaKalan / 1000))}</div>
            <div className="small muted">Kalk, su iç, ekrana bakma. Telefon hâlâ çekmecede.</div>
            <button className="btn" style={{ marginTop: 14 }} onClick={() => setMola(null)}>Molayı geç</button>
          </>
        ) : (
          <>
            <div className="saat">{fmt(blok * 60)}</div>
            <div className="form-izgara" style={{ maxWidth: 640, margin: "18px auto 0", textAlign: "left" }}>
              <label className="alan">Kaynak<select value={kaynak} onChange={(e) => setKaynak(e.target.value)}><option value="">-</option>{(kaynaklar.veri || []).map((k) => <option key={k.id} value={k.id}>{k.ad}</option>)}</select></label>
              <label className="alan">İş (opsiyonel)<input type="text" value={isAdi} onChange={(e) => setIsAdi(e.target.value)} placeholder="Fonksiyonlar 3 video" /></label>
              <label className="alan">Blok (dk)<input type="number" value={blok} onChange={(e) => setBlok(Number(e.target.value) || 25)} /></label>
            </div>
            <div className="satir" style={{ justifyContent: "center", marginTop: 16 }}>
              {[25, 45, 60].map((d) => <button key={d} className={"btn kucuk" + (blok === d ? " secili" : "")} onClick={() => setBlok(d)}>{d} dk</button>)}
              <button className="btn ana-btn buyuk" onClick={() => (o.telefon_sorusu === false ? basla(true) : setSoru(true))}>Başlat</button>
            </div>
          </>
        )}
      </div>
      <div className="uc">
        <div className="kart"><div className="small muted">Bugün</div><div className="big">{Math.round(oz.bugun_dk)} dk</div></div>
        <div className="kart"><div className="small muted">Bu hafta</div><div className="big">{(oz.hafta_dk / 60).toFixed(1)} sa</div></div>
        <div className="kart"><div className="small muted">Telefon çekmecede (30 gün)</div><div className="big">%{Math.round((oz.telefon_cekmecede_orani || 0) * 100)}</div></div>
      </div>
      <div className="iki">
        <div className="kart">
          <h2>Son 14 gün</h2>
          <div style={{ display: "flex", alignItems: "flex-end", gap: 4, height: 120 }}>
            {oz.gunluk.map((g: any) => (
              <div key={g.tarih} style={{ flex: 1, display: "flex", flexDirection: "column", alignItems: "center", gap: 3, height: "100%", justifyContent: "flex-end" }} title={`${g.tarih}: ${g.dk} dk`}>
                <div style={{ width: "100%", height: `${(g.dk / maks) * 100}%`, minHeight: 2, background: g.dk ? "var(--accent)" : "var(--panel2)", borderRadius: 3 }} />
                <span style={{ fontSize: 9 }} className="muted">{g.tarih.slice(8)}</span>
              </div>
            ))}
          </div>
        </div>
        <div className="kart">
          <h2>Bu hafta derslere göre</h2>
          {oz.ders_dagilimi.map((d: any) => <div key={d.ders} className="satir ayri small"><span>{d.ders}</span><b>{d.dk} dk</b></div>)}
          <hr />
          <h3>Son oturumlar</h3>
          <div className="liste">{oz.son.slice(0, 8).map((s: any) => <div key={s.id} className="satir ayri small"><span>{guzelTarih(s.tarih)} · {s.kaynak_ad || s.is_adi || s.ders || "serbest"}</span><span>{s.sure_dk != null ? `${Math.round(s.sure_dk)} dk` : "açık"}{s.telefon ? " · telefon çekmecede" : ""}</span></div>)}</div>
        </div>
      </div>
      {soru && (
        <Modal baslik="Başlamadan önce" kapat={() => setSoru(false)}>
          <div className="kart-yuz" style={{ minHeight: 90 }}>Telefon çekmecede mi?</div>
          <div className="satir" style={{ justifyContent: "center" }}>
            <button className="btn ana-btn buyuk" onClick={() => basla(true)}>Evet, çekmecede</button>
            <button className="btn buyuk" onClick={() => basla(false)}>Hayır (yine de başla)</button>
          </div>
        </Modal>
      )}
      {bitir && aktif && (
        <Modal baslik="Oturumu bitir" kapat={() => setBitir(false)}>
          <div className="small muted">{Math.round(gecen / 60)} dk çalıştın.</div>
          {aktif.kaynak_id && (
            <label className="alan" style={{ marginTop: 10 }}>Kaynakta ne kadar ilerledin? (opsiyonel)
              <input type="number" value={miktar} onChange={(e) => setMiktar(e.target.value)} autoFocus placeholder={(kaynaklar.veri || []).find((k) => k.id === aktif.kaynak_id)?.birim_turu} />
            </label>
          )}
          <div className="satir" style={{ marginTop: 14, justifyContent: "flex-end" }}><button className="btn ana-btn" onClick={sonlandir}>Kaydet</button></div>
        </Modal>
      )}
    </div>
  );
}
