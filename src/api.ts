// Cekirdekle tek kopru: api(komut, veri). Komut listesi: core/src/api.rs (KOMUTLAR) ya da `yks komutlar`.
import { invoke } from "@tauri-apps/api/core";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { useCallback, useEffect, useRef, useState } from "react";

export async function api<T = any>(komut: string, veri: any = {}): Promise<T> {
  try {
    return await invoke<T>("api", { komut, veri });
  } catch (e: any) {
    throw new Error(typeof e === "string" ? e : e?.message ?? String(e));
  }
}

let cihazOnbellek: Promise<string> | null = null;
/** "pc" ya da "telefon" */
export function cihaz(): Promise<string> {
  if (!cihazOnbellek) cihazOnbellek = invoke<string>("cihaz").catch(() => "pc");
  return cihazOnbellek;
}

const baytOnbellek = new Map<string, Promise<Uint8Array>>();
/** Veri klasorundeki dosyayi (kitaplar/1/kitap.pdf, fotolar/x.jpg) ham bayt olarak getirir. */
export function dosyaBayt(yol: string): Promise<Uint8Array> {
  if (!baytOnbellek.has(yol)) {
    baytOnbellek.set(
      yol,
      invoke<ArrayBuffer>("dosya_bayt", { yol }).then((b) => new Uint8Array(b)).catch((e) => {
        baytOnbellek.delete(yol);
        throw new Error(String(e));
      }),
    );
  }
  return baytOnbellek.get(yol)!;
}

const urlOnbellek = new Map<string, Promise<string>>();
export function dosyaUrl(yol: string): Promise<string> {
  if (!urlOnbellek.has(yol)) {
    urlOnbellek.set(
      yol,
      dosyaBayt(yol).then((b) => {
        const uz = yol.split(".").pop()?.toLowerCase();
        const tip = uz === "png" ? "image/png" : uz === "webp" ? "image/webp" : "image/jpeg";
        return URL.createObjectURL(new Blob([b as BlobPart], { type: tip }));
      }),
    );
  }
  return urlOnbellek.get(yol)!;
}

/** Sayfa verisi icin kucuk hook: { veri, yukleniyor, hata, yenile } */
export function useApi<T = any>(komut: string | null, veri: any = {}, bagimlilik: any[] = []) {
  const [durum, setDurum] = useState<{ veri: T | null; yukleniyor: boolean; hata: string | null }>({ veri: null, yukleniyor: true, hata: null });
  const veriRef = useRef(veri);
  veriRef.current = veri;
  const yenile = useCallback(async () => {
    if (!komut) return;
    try {
      const v = await api<T>(komut, veriRef.current);
      setDurum({ veri: v, yukleniyor: false, hata: null });
    } catch (e: any) {
      setDurum((d) => ({ ...d, yukleniyor: false, hata: e.message }));
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [komut, ...bagimlilik]);
  useEffect(() => {
    setDurum((d) => ({ ...d, yukleniyor: true }));
    yenile();
  }, [yenile]);
  // baska ekranda veri degisince yenile
  useEffect(() => {
    const f = () => yenile();
    window.addEventListener("yks-degisti", f);
    return () => window.removeEventListener("yks-degisti", f);
  }, [yenile]);
  return { ...durum, yenile, setVeri: (v: T) => setDurum((d) => ({ ...d, veri: v })) };
}

export function degisti() {
  window.dispatchEvent(new Event("yks-degisti"));
}

export function dosyaBase64(f: File): Promise<string> {
  return new Promise((ok, red) => {
    const r = new FileReader();
    r.onload = () => ok(String(r.result));
    r.onerror = () => red(r.error);
    r.readAsDataURL(f);
  });
}

/** Fotografi kucultup (max 1600px) jpeg base64'e cevirir. */
export async function fotoKucult(f: File, maks = 1600): Promise<string> {
  const url = URL.createObjectURL(f);
  try {
    const img = await new Promise<HTMLImageElement>((ok, red) => {
      const i = new Image();
      i.onload = () => ok(i);
      i.onerror = red;
      i.src = url;
    });
    const o = Math.min(1, maks / Math.max(img.width, img.height));
    const c = document.createElement("canvas");
    c.width = Math.round(img.width * o);
    c.height = Math.round(img.height * o);
    c.getContext("2d")!.drawImage(img, 0, 0, c.width, c.height);
    return c.toDataURL("image/jpeg", 0.85);
  } finally {
    URL.revokeObjectURL(url);
  }
}

/** Yerel pano (Tauri eklentisi): WebView2 izin penceresi cikmaz. */
export async function kopyala(metin: string): Promise<boolean> {
  try {
    await writeText(metin);
    return true;
  } catch {
    const t = document.createElement("textarea");
    t.value = metin;
    document.body.appendChild(t);
    t.select();
    const ok = document.execCommand("copy");
    t.remove();
    return ok;
  }
}

export const bugunStr = () => {
  const d = new Date();
  if (d.getHours() < 4) d.setDate(d.getDate() - 1);
  return tarihStr(d);
};
export const tarihStr = (d: Date) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
export const AYLAR = ["Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim", "Kasım", "Aralık"];
export const GUNLER = ["Pzt", "Sal", "Çar", "Per", "Cum", "Cmt", "Paz"];
export function guzelTarih(s?: string | null) {
  if (!s) return "-";
  const [y, m, d] = s.slice(0, 10).split("-").map(Number);
  if (!y) return s;
  return `${d} ${AYLAR[m - 1]}${y !== new Date().getFullYear() ? " " + y : ""}`;
}
export function gunFarki(a: string, b: string) {
  return Math.round((new Date(b.slice(0, 10)).getTime() - new Date(a.slice(0, 10)).getTime()) / 86400000);
}
export const sure = (sn?: number | null) => {
  if (sn == null) return "-";
  const m = Math.floor(sn / 60);
  const s = Math.round(sn % 60);
  return m >= 60 ? `${Math.floor(m / 60)} sa ${m % 60} dk` : `${m}:${String(s).padStart(2, "0")}`;
};
export const yuvarla = (x: any, b = 2) => (x == null || x === "" ? "-" : Number(Number(x).toFixed(b)).toString());
