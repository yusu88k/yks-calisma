// Claude koprusu: rapor uret -> kopyala -> Claude'a yapistir; Claude'un cevabindaki plan JSON'unu geri al. API anahtari yok.
import { useState } from "react";
import { api, degisti, guzelTarih, kopyala, useApi } from "../api";
import { Bos, Sekmeler, useBildir, useIs } from "../ui";

const RAPORLAR: [string, string, string][] = [
  ["haftalik", "Haftalık rapor", "Son 7 gün: zincir, süre, kaynak temposu, hatalar, denemeler, uyku, günlük özetlerin."],
  ["hatalar_hafta", "Bu haftanın hataları", "Son 7 günün tüm hataları tablo halinde. Kalıp çıkarma ve benzer soru üretme için."],
  ["hatalar_etiketsiz", "Etiketsiz hatalar", "Claude B/D/Ş/Z önersin (son karar senin)."],
  ["hatalar_aktif", "Tüm aktif hatalar", "Büyük resim: hangi konular, hangi kalıplar."],
  ["genel", "Genel durum", "Yeni sohbet açınca yapıştır: Claude seni ve durumunu tek seferde tanısın."],
];

export default function Kopru() {
  const [sekme, setSekme] = useState("rapor");
  return (
    <div className="ic yigin">
      <div><h1>Claude köprüsü</h1><div className="muted small">API anahtarı yok. Raporu kopyala, Claude'a yapıştır. Cevabın sonundaki JSON'u buraya geri yapıştır, plan uygulamaya işlensin.</div></div>
      <Sekmeler sekmeler={[["rapor", "1. Rapor çıkar"], ["plan", "2. Planı içe al"], ["notlar", "Claude notları"], ["ajan", "Yapay zekâ kontrolü"]]} aktif={sekme} sec={setSekme} />
      {sekme === "rapor" && <Rapor />}
      {sekme === "plan" && <PlanAl />}
      {sekme === "notlar" && <Notlar />}
      {sekme === "ajan" && <Ajan />}
    </div>
  );
}

function Rapor() {
  const is = useIs();
  const bildir = useBildir();
  const denemeler = useApi<any[]>("denemeler", {});
  const [md, setMd] = useState<{ ad: string; metin: string } | null>(null);
  const uret = async (k: string, ad: string, ek: any = {}) => {
    const hafta = new Date(); hafta.setDate(hafta.getDate() - 6);
    const map: Record<string, [string, any]> = {
      haftalik: ["rapor_haftalik", {}],
      hatalar_hafta: ["rapor_hatalar", { filtre: { bas: hafta.toISOString().slice(0, 10) } }],
      hatalar_etiketsiz: ["rapor_hatalar", { filtre: { etiket: "yok" } }],
      hatalar_aktif: ["rapor_hatalar", { filtre: { durum: "aktif" } }],
      genel: ["rapor_genel", {}],
      deneme: ["rapor_deneme", ek],
    };
    const [komut, veri] = map[k];
    const r: any = await is(() => api(komut, veri));
    if (!r) return;
    setMd({ ad, metin: r.markdown });
    if (await kopyala(r.markdown)) bildir("Panoya kopyalandı. Claude'a yapıştır.");
  };
  return (
    <div className="yigin">
      <div className="izgara">
        {RAPORLAR.map(([k, ad, acik]) => (
          <button key={k} className="kart" style={{ textAlign: "left", cursor: "pointer" }} onClick={() => uret(k, ad)}>
            <b>{ad}</b><div className="small muted" style={{ marginTop: 4 }}>{acik}</div>
          </button>
        ))}
        <div className="kart">
          <b>Deneme raporu</b>
          <select style={{ marginTop: 8, width: "100%" }} defaultValue="" onChange={(e) => e.target.value && uret("deneme", "Deneme raporu", { id: Number(e.target.value) })}>
            <option value="">Deneme seç…</option>
            {(denemeler.veri || []).map((d) => <option key={d.id} value={d.id}>{d.ad} ({guzelTarih(d.tarih)})</option>)}
          </select>
        </div>
      </div>
      {md && (
        <div className="kart">
          <div className="satir ayri">
            <h2>{md.ad}</h2>
            <div className="satir">
              <button className="btn" onClick={async () => (await kopyala(md.metin)) && bildir("Kopyalandı")}>Kopyala</button>
              <button className="btn" onClick={async () => { const r: any = await is(() => api("rapor_kaydet", { tur: md.ad.startsWith("Genel") ? "genel" : "haftalik" })); if (r) bildir("Kaydedildi: " + r.yol); }}>.md kaydet</button>
            </div>
          </div>
          <div className="md">{md.metin}</div>
          <div className="ipucu" style={{ marginTop: 6 }}>Soru görselleri rapora girmez. Gerekirse hata detayından ekran görüntüsünü ayrıca at.</div>
        </div>
      )}
    </div>
  );
}

function PlanAl() {
  const is = useIs();
  const bildir = useBildir();
  const [metin, setMetin] = useState("");
  const [on, setOn] = useState<any>(null);
  const sema = useApi<any>("plan_sema");
  const ADLAR: Record<string, string> = { notlar: "not", gorevler: "görev", takvim: "takvim etkinliği", kartlar: "kural kartı", hata_guncelle: "hata güncellemesi", benzer_sorular: "benzer soru (kart olarak)", kaynak_hedefleri: "kaynak hedefi" };
  return (
    <div className="yigin">
      <div className="kart">
        <label className="alan">Claude'un cevabını olduğu gibi yapıştır (içindeki ```json bloğunu kendim bulurum)
          <textarea rows={10} className="mono" value={metin} onChange={(e) => { setMetin(e.target.value); setOn(null); }} placeholder={'... analiz ...\n```json\n{ "yks_plan": 1, "gorevler": [...] }\n```'} />
        </label>
        <div className="satir" style={{ marginTop: 10 }}>
          <button className="btn" disabled={!metin.trim()} onClick={async () => setOn(await is(() => api("plan_ice_al", { metin, onizleme: true })))}>Önizle</button>
          <button className="btn ana-btn" disabled={!on} onClick={async () => { const r = await is(() => api("plan_ice_al", { metin })); if (r) { bildir("Plan uygulandı"); degisti(); setMetin(""); setOn(null); } }}>Uygula</button>
        </div>
        {on && (
          <div className="bilgi-kutu small" style={{ marginTop: 10 }}>
            <b>Uygulanacak:</b> {Object.entries(on.ozet).map(([k, v]) => `${v} ${ADLAR[k] || k}`).join(", ") || "hiçbir şey (JSON boş mu?)"}
            {on.uyarilar.length > 0 && <div className="durum-uyari" style={{ marginTop: 4 }}>Uyarılar: {on.uyarilar.join("; ")}</div>}
          </div>
        )}
      </div>
      <details className="kart">
        <summary style={{ cursor: "pointer" }}><b>Claude hangi formatta cevap vermeli?</b> <span className="small muted">(raporların sonunda zaten var)</span></summary>
        <div className="md" style={{ marginTop: 10 }}>{sema.veri?.metin}</div>
      </details>
    </div>
  );
}

function Notlar() {
  const { veri, yenile } = useApi<any[]>("liste", { tablo: "ai_not", sirala: "id DESC" });
  const is = useIs();
  if (!veri) return null;
  if (!veri.length) return <Bos>Henüz Claude notu yok. Plan içe alınca buraya düşer.</Bos>;
  return (
    <div className="yigin">
      {veri.map((n) => (
        <div key={n.id} className="kart">
          <div className="satir ayri"><b>{n.baslik || "Not"}</b><span className="small muted">{guzelTarih(n.tarih)} <button className="btn hayalet kucuk" onClick={async () => { await is(() => api("sil", { tablo: "ai_not", id: n.id })); yenile(); }}>✕</button></span></div>
          <div style={{ whiteSpace: "pre-wrap", marginTop: 6 }}>{n.metin}</div>
        </div>
      ))}
    </div>
  );
}

function Ajan() {
  const d = useApi<any>("veri_dizini");
  return (
    <div className="yigin">
      <div className="kart">
        <h2>Claude Code / diğer yapay zekâlar uygulamayı nasıl kontrol eder?</h2>
        <p className="small">Uygulamanın yaptığı her şey <span className="mono">yks</span> komut satırı aracıyla da yapılabilir. Aynı veritabanını kullanır. Proje klasöründeki <span className="mono">CLAUDE.md</span> ve <span className="mono">AGENTS.md</span> bunu anlatır, yeni sohbette tekrar anlatmana gerek yok.</p>
        <div className="md">{`yks komutlar                         # tüm komutlar ve örnekler
yks bugun                            # bugünün durumu (JSON)
yks rapor haftalik                   # haftalık rapor (markdown)
yks hatalar "{\\"filtre\\":{\\"etiket\\":\\"yok\\"}}"
yks hata_guncelle id=12 etiket=D
yks sql_oku "{\\"sql\\":\\"SELECT ders, COUNT(*) n FROM hata GROUP BY ders\\"}"
yks kitap_paketi_ice_al yol=kitap-paketleri/rehber/paket.json
node araclar/ui-kontrol.mjs ekran      # açık uygulamanın ekran görüntüsü`}</div>
      </div>
      <div className="kart">
        <h2>Veri klasörü</h2>
        <div className="small mono">{d.veri?.dizin}</div>
        <div className="small muted" style={{ marginTop: 6 }}>yks.db (SQLite), kitaplar/ (PDF'ler), fotolar/, yedekler/, raporlar/. Tam yedek = bu klasörü kopyala.</div>
      </div>
    </div>
  );
}
