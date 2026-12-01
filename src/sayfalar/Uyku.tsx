// Uyku ve rutin: sadece yatis ve kalkis saati (saglik verisi degil).
import { useState } from "react";
import { api, guzelTarih, tarihStr, useApi } from "../api";
import { Bos, useIs, Yukleniyor } from "../ui";

export default function Uyku() {
  const { veri: u, yenile } = useApi<any>("uyku_ozet", { gun: 21 });
  const is = useIs();
  const [f, setF] = useState<any>({ tarih: tarihStr(new Date()), yatis: "23:30", kalkis: "07:00", sekerleme_dk: "" });
  if (!u) return <Yukleniyor />;
  const kaydet = async () => {
    await is(() => api("uyku_kaydet", { ...f, sekerleme_dk: f.sekerleme_dk ? Number(f.sekerleme_dk) : null }), "Kaydedildi");
    yenile();
  };
  const dk = (s?: string) => { if (!s) return null; const [h, m] = s.split(":").map(Number); const d = h * 60 + m; return d < 720 ? d + 1440 : d; };
  return (
    <div className="ic yigin">
      <div><h1>Uyku</h1><div className="muted small">Hedef bant: yatış {u.hedef.yatis_bas}-{u.hedef.yatis_bit}, kalkış {u.hedef.kalkis}, şekerleme en fazla {u.hedef.sekerleme_max} dk. Gece 00:00'dan sonra yeni iş açılmaz.</div></div>
      <div className="kart">
        <h2>Bu sabah</h2>
        <div className="satir">
          <label className="alan">Kalkış günü<input type="date" value={f.tarih} onChange={(e) => setF({ ...f, tarih: e.target.value })} /></label>
          <label className="alan">Dün gece yattım<input type="time" value={f.yatis} onChange={(e) => setF({ ...f, yatis: e.target.value })} /></label>
          <label className="alan">Kalktım<input type="time" value={f.kalkis} onChange={(e) => setF({ ...f, kalkis: e.target.value })} /></label>
          <label className="alan">Şekerleme (dk)<input type="number" value={f.sekerleme_dk} onChange={(e) => setF({ ...f, sekerleme_dk: e.target.value })} style={{ width: 90 }} /></label>
          <button className="btn ana-btn" style={{ alignSelf: "flex-end" }} onClick={kaydet}>Kaydet</button>
        </div>
      </div>
      <div className="uc">
        <div className="kart"><div className="small muted">Ortalama yatış</div><div className="big">{u.ort_yatis || "-"}</div></div>
        <div className="kart"><div className="small muted">Ortalama kalkış</div><div className="big">{u.ort_kalkis || "-"}</div></div>
        <div className="kart"><div className="small muted">Ortalama süre</div><div className="big">{u.ort_sure_saat ?? "-"} sa</div><div className="small muted">{u.bant_disi.length} gün bant dışı</div></div>
      </div>
      <div className="kart">
        <h2>Son 3 hafta</h2>
        {u.kayitlar.length === 0 ? <Bos>Kayıt yok.</Bos> : (
          <div style={{ display: "grid", gap: 4 }}>
            {u.kayitlar.slice().reverse().map((k: any) => {
              const y = dk(k.yatis), c = dk(k.kalkis);
              const bas = 21 * 60, son = 36 * 60; // 21:00 -> 12:00
              const x1 = y != null ? ((y - bas) / (son - bas)) * 100 : 0;
              const x2 = c != null ? ((c - bas) / (son - bas)) * 100 : 0;
              return (
                <div key={k.tarih} className="satir" style={{ flexWrap: "nowrap" }}>
                  <span className="small" style={{ width: 90 }}>{guzelTarih(k.tarih)}</span>
                  <div style={{ position: "relative", flex: 1, height: 16, background: "var(--panel2)", borderRadius: 4 }}>
                    <div style={{ position: "absolute", left: `${((23 * 60 - bas) / (son - bas)) * 100}%`, width: `${(60 / (son - bas)) * 100}%`, top: 0, bottom: 0, background: "var(--ok-soft)" }} />
                    <div style={{ position: "absolute", left: `${x1}%`, width: `${Math.max(1, x2 - x1)}%`, top: 3, bottom: 3, background: k.bant_disi ? "var(--warn)" : "var(--accent)", borderRadius: 3 }} />
                  </div>
                  <span className="small muted" style={{ width: 110, textAlign: "right" }}>{k.yatis}→{k.kalkis}{k.sekerleme_dk ? ` +${k.sekerleme_dk}dk` : ""}</span>
                </div>
              );
            })}
            <div className="satir small muted" style={{ justifyContent: "space-between", paddingLeft: 98, paddingRight: 118 }}><span>21:00</span><span>00:00</span><span>03:00</span><span>06:00</span><span>09:00</span><span>12:00</span></div>
          </div>
        )}
      </div>
      {u.bant_disi.length > 0 && (
        <div className="kart"><h2>Bant dışı günler</h2><div className="liste">{u.bant_disi.map((b: any) => <div key={b.tarih} className="satir ayri small"><span>{guzelTarih(b.tarih)}</span><span className="durum-uyari">{b.neden}</span></div>)}</div></div>
      )}
    </div>
  );
}
