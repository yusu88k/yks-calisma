// PDF isleme: pdf.js ile sayfa cizme ve soru kirpma. PDF baytlari dosya_bayt IPC'sinden gelir.
import * as pdfjs from "pdfjs-dist";
import workerUrl from "pdfjs-dist/build/pdf.worker.min.mjs?url";
import type { PDFDocumentProxy } from "pdfjs-dist";
import { dosyaBayt } from "./api";

pdfjs.GlobalWorkerOptions.workerSrc = workerUrl;

const belgeler = new Map<string, Promise<PDFDocumentProxy>>();

export function pdfAc(yol: string): Promise<PDFDocumentProxy> {
  if (!belgeler.has(yol)) {
    const p = dosyaBayt(yol).then((b) => pdfjs.getDocument({ data: b.slice() }).promise);
    p.catch(() => belgeler.delete(yol));
    belgeler.set(yol, p);
  }
  return belgeler.get(yol)!;
}

// Cizilmis sayfa onbellegi (LRU, ~24 sayfa)
const sayfalar = new Map<string, Promise<HTMLCanvasElement>>();
function sayfaKoy(k: string, p: Promise<HTMLCanvasElement>) {
  sayfalar.set(k, p);
  while (sayfalar.size > 24) {
    const ilk = sayfalar.keys().next().value as string;
    sayfalar.delete(ilk);
  }
}

/** Sayfayi verilen piksel genisliginde cizer (1 tabanli sayfa no). */
export function sayfaCiz(yol: string, sayfa: number, genislik: number): Promise<HTMLCanvasElement> {
  const g = Math.round(genislik / 50) * 50 || 50;
  const k = `${yol}|${sayfa}|${g}`;
  const var_ = sayfalar.get(k);
  if (var_) {
    sayfalar.delete(k);
    sayfalar.set(k, var_);
    return var_;
  }
  const p = (async () => {
    const doc = await pdfAc(yol);
    const pg = await doc.getPage(Math.min(Math.max(1, sayfa), doc.numPages));
    const v1 = pg.getViewport({ scale: 1 });
    const vp = pg.getViewport({ scale: g / v1.width });
    const c = document.createElement("canvas");
    c.width = Math.ceil(vp.width);
    c.height = Math.ceil(vp.height);
    const ctx = c.getContext("2d")!;
    await pg.render({ canvasContext: ctx, canvas: c, viewport: vp }).promise;
    return c;
  })();
  p.catch(() => sayfalar.delete(k));
  sayfaKoy(k, p);
  return p;
}

export type Kutu = { sayfa: number; x: number; y: number; w: number; h: number };

/** Soru kirpintisi: ana kutu + ekler (iki sutuna/sayfaya tasan soru) alt alta birlestirilir. */
export async function kirp(yol: string, kutular: Kutu[], hedefGenislik: number): Promise<HTMLCanvasElement> {
  const dpr = window.devicePixelRatio || 1;
  const parcalar: HTMLCanvasElement[] = [];
  for (const k of kutular) {
    const sayfaG = Math.min(2600, (hedefGenislik * dpr) / Math.max(0.05, k.w));
    const s = await sayfaCiz(yol, k.sayfa, sayfaG);
    const sx = Math.max(0, k.x * s.width);
    const sy = Math.max(0, k.y * s.height);
    const sw = Math.min(s.width - sx, k.w * s.width);
    const sh = Math.min(s.height - sy, k.h * s.height);
    const c = document.createElement("canvas");
    c.width = Math.max(1, Math.round(sw));
    c.height = Math.max(1, Math.round(sh));
    c.getContext("2d")!.drawImage(s, sx, sy, sw, sh, 0, 0, c.width, c.height);
    parcalar.push(c);
  }
  if (parcalar.length === 1) return parcalar[0];
  const w = Math.max(...parcalar.map((p) => p.width));
  const h = parcalar.reduce((a, p) => a + p.height + 8, 0);
  const c = document.createElement("canvas");
  c.width = w;
  c.height = h;
  const ctx = c.getContext("2d")!;
  ctx.fillStyle = "#fff";
  ctx.fillRect(0, 0, w, h);
  let y = 0;
  for (const p of parcalar) {
    ctx.drawImage(p, 0, y);
    y += p.height + 8;
  }
  return c;
}

export async function sayfaSayisi(yol: string) {
  return (await pdfAc(yol)).numPages;
}
