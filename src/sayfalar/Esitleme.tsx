// Telefon <-> PC esitleme. PC'de hep acik; telefon ayni Wi-Fi'de PC'yi kendisi bulur ve kendiliginden esitler.
// Sadece ilk sefer telefona PC'deki 6 haneli kod girilir.
import { useEffect, useState } from "react";
import { api, cihaz, degisti, useApi } from "../api";
import { useBildir, useIs, Yukleniyor } from "../ui";
import { CheckCircle2, Laptop, RefreshCw, Smartphone } from "lucide-react";

const zamanYazi = (z?: string | null) => {
  if (!z) return "henüz yok";
  const d = new Date(String(z).replace(" ", "T"));
  const dk = Math.round((Date.now() - d.getTime()) / 60000);
  if (dk < 1) return "az önce";
  if (dk < 60) return `${dk} dk önce`;
  if (dk < 60 * 24) return `${Math.round(dk / 60)} saat önce`;
  return String(z).replace("T", " ").slice(0, 16);
};

export default function Esitleme() {
  const [tur, setTur] = useState<string | null>(null);
  useEffect(() => { cihaz().then(setTur); }, []);
  const durum = useApi<any>("esitleme_durum");
  if (!tur || !durum.veri) return <Yukleniyor />;
  return (
    <div className="ic yigin" style={{ maxWidth: 720 }}>
      <div>
        <h1>Eşitleme</h1>
        <div className="muted small">Telefon ve PC aynı Wi-Fi'deyken kendiliğinden eşitlenir. İnternet, hesap ya da onay yok.</div>
      </div>
      {tur === "pc" ? <PcTarafi durum={durum.veri} /> : <TelefonTarafi durum={durum.veri} yenile={durum.yenile} />}
    </div>
  );
}

function PcTarafi({ durum }: { durum: any }) {
  const s = durum.sunucu;
  return (
    <>
      <div className="kart" style={{ textAlign: "center", padding: 32 }}>
        <Laptop size={28} strokeWidth={1.5} color="var(--muted)" />
        {s ? (
          <>
            <div className="stat-etiket" style={{ marginTop: 12 }}>Telefonda sadece ilk sefer bu kodu gir</div>
            <div style={{ fontSize: 60, fontWeight: 700, letterSpacing: "0.12em", fontVariantNumeric: "tabular-nums", marginTop: 6 }}>{s.kod}</div>
            <div className="small muted">Kod sabit, değişmez. Sonrasında telefon PC'yi kendisi bulur.</div>
            <div className="satir" style={{ justifyContent: "center", marginTop: 18, gap: 18 }}>
              <span className="small"><CheckCircle2 size={14} color="var(--ok)" style={{ verticalAlign: -2 }} /> Eşitleme açık</span>
              <span className="small muted">Telefonla son eşitleme: {zamanYazi(durum.son_telefon)}</span>
            </div>
            <div className="small muted mono" style={{ marginTop: 8 }}>{s.adres}</div>
          </>
        ) : (
          <div className="hata-kutu" style={{ marginTop: 14, textAlign: "left" }}>
            Eşitleme başlatılamadı (47800 portu başka bir programda olabilir). Uygulamayı kapatıp aç.
          </div>
        )}
      </div>
      <div className="kart small">
        <h2>Bilmen gerekenler</h2>
        <ul style={{ margin: 0, paddingLeft: 18, lineHeight: 1.8 }}>
          <li>Windows ilk açılışta "ağ erişimine izin ver" diye sorarsa <b>Özel ağlar</b> için izin ver. Bir kez sorar.</li>
          <li>Eşitleme PC'de YKS uygulaması açıkken çalışır.</li>
          <li>İlk eşitlemede kitap PDF'leri de telefona iner, birkaç dakika sürebilir.</li>
        </ul>
      </div>
    </>
  );
}

function TelefonTarafi({ durum, yenile }: { durum: any; yenile: () => void }) {
  const is = useIs();
  const bildir = useBildir();
  const [kod, setKod] = useState("");
  const [adres, setAdres] = useState("");
  const [gelismis, setGelismis] = useState(false);
  const [calisiyor, setCalisiyor] = useState(false);
  const [sonuc, setSonuc] = useState<any>(null);

  const eslestir = async () => {
    setCalisiyor(true);
    const r: any = await is(() => api("eslestir", { kod: kod.trim(), adres: adres.trim() || undefined }));
    setCalisiyor(false);
    if (r) { setSonuc(r); bildir("Eşleşti, veriler geldi"); degisti(); yenile(); }
  };
  const simdi = async () => {
    setCalisiyor(true);
    const r: any = await is(() => api("otomatik_esitle"));
    setCalisiyor(false);
    if (!r) return;
    if (r.durum === "pc_yok") bildir("PC bulunamadı. Aynı Wi-Fi'de misin, PC'de uygulama açık mı?", true);
    else { setSonuc(r); bildir("Eşitlendi"); degisti(); yenile(); }
  };

  if (!durum.eslesti) {
    return (
      <div className="kart">
        <div className="satir" style={{ marginBottom: 12 }}><Smartphone size={22} strokeWidth={1.5} color="var(--muted)" /><b>PC ile eşleştir (sadece bir kez)</b></div>
        <div className="small muted" style={{ marginBottom: 14 }}>PC'de YKS uygulamasını aç, Eşitleme ekranındaki 6 haneli kodu buraya yaz. PC ağda kendiliğinden bulunur.</div>
        <input type="text" inputMode="numeric" maxLength={6} value={kod} onChange={(e) => setKod(e.target.value.replace(/\D/g, ""))} placeholder="123456"
          style={{ width: "100%", fontSize: 34, fontWeight: 700, letterSpacing: "0.2em", textAlign: "center" }} />
        {gelismis && <label className="alan" style={{ marginTop: 12 }}>PC adresi (bulunamazsa)<input type="text" inputMode="decimal" value={adres} onChange={(e) => setAdres(e.target.value)} placeholder="192.168.1.20:47800" /></label>}
        <button className="btn ana-btn buyuk" style={{ width: "100%", justifyContent: "center", marginTop: 16 }} disabled={kod.length !== 6 || calisiyor} onClick={eslestir}>
          <RefreshCw size={18} className={calisiyor ? "doner" : ""} />{calisiyor ? "PC aranıyor…" : "Eşleştir"}
        </button>
        {!gelismis && <button className="btn hayalet kucuk" style={{ marginTop: 10 }} onClick={() => setGelismis(true)}>PC bulunamıyorsa adresi elle gir</button>}
      </div>
    );
  }
  return (
    <>
      <div className="kart" style={{ textAlign: "center", padding: 28 }}>
        <CheckCircle2 size={30} strokeWidth={1.5} color="var(--ok)" />
        <div style={{ fontWeight: 650, fontSize: 19, marginTop: 8 }}>PC ile eşleşti</div>
        <div className="small muted" style={{ marginTop: 4 }}>Aynı Wi-Fi'deyken kendiliğinden eşitlenir. Son eşitleme: {zamanYazi(durum.son?.zaman)}</div>
        <button className="btn buyuk" style={{ marginTop: 18 }} disabled={calisiyor} onClick={simdi}>
          <RefreshCw size={18} className={calisiyor ? "doner" : ""} />{calisiyor ? "Eşitleniyor…" : "Şimdi eşitle"}
        </button>
      </div>
      {sonuc && sonuc.durum !== "pc_yok" && (
        <div className="kart small">
          Gönderilen kayıt: <b>{sonuc.gonderilen_kayit}</b> · Dosya: {sonuc.alinan_dosya} indirildi, {sonuc.gonderilen_dosya} gönderildi
          {sonuc.dosya_hatalari?.length > 0 && <div className="durum-kotu" style={{ marginTop: 6 }}>{sonuc.dosya_hatalari.join("; ")}</div>}
        </div>
      )}
    </>
  );
}
