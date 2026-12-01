// Uygulamayi yapay zeka (ya da sen) icin uzaktan kontrol: ekran goruntusu, JS calistirma, tiklama, gezinme.
// WebView2'nin Chrome DevTools Protocol'unu kullanir. Ek paket gerektirmez (Node 22+).
//
//   node araclar/ui-kontrol.mjs baslat [--veri <klasor>]      uygulamayi hata ayiklama portuyla acar (9339)
//   node araclar/ui-kontrol.mjs ekran [dosya.png] [#/sayfa] [--mobil]   ekran goruntusu (--mobil: telefon boyutu)
//   node araclar/ui-kontrol.mjs git "#/hatalar"                sayfaya git
//   node araclar/ui-kontrol.mjs js "document.title"            sayfada JS calistir, sonucu yaz
//   node araclar/ui-kontrol.mjs tikla "Bitir ve puanla"        metni iceren butona/baglantiya tikla
//   node araclar/ui-kontrol.mjs yaz "input[placeholder^='Görev']" "10 paragraf"   alana yaz
//   node araclar/ui-kontrol.mjs api bugun '{}'                 uygulama icinden cekirdek komutu calistir
//   node araclar/ui-kontrol.mjs boyut 420 900                  pencereyi telefon boyutuna getir (mobil test)
//   node araclar/ui-kontrol.mjs kapat
import { spawn } from "node:child_process";
import { existsSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const PORT = Number(process.env.YKS_CDP_PORT || 9339);
const kok = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const [, , komut, ...arg] = process.argv;

async function hedef() {
  const r = await fetch(`http://127.0.0.1:${PORT}/json`).catch(() => null);
  if (!r) throw new Error(`Uygulama ${PORT} portunda yok. Önce: node araclar/ui-kontrol.mjs baslat`);
  const liste = await r.json();
  const s = liste.find((t) => t.type === "page" && String(t.url).startsWith("http://tauri.localhost")) || liste.find((t) => t.type === "page");
  if (!s) throw new Error("sayfa bulunamadi");
  return s.webSocketDebuggerUrl;
}

async function baglan() {
  const ws = new WebSocket(await hedef());
  await new Promise((ok, red) => { ws.onopen = ok; ws.onerror = red; });
  let id = 0;
  const bekleyen = new Map();
  ws.onmessage = (m) => {
    const v = JSON.parse(m.data);
    if (v.id && bekleyen.has(v.id)) {
      const [ok, red] = bekleyen.get(v.id);
      bekleyen.delete(v.id);
      v.error ? red(new Error(v.error.message)) : ok(v.result);
    }
  };
  const gonder = (method, params = {}) => new Promise((ok, red) => { const i = ++id; bekleyen.set(i, [ok, red]); ws.send(JSON.stringify({ id: i, method, params })); });
  const js = async (ifade) => {
    const r = await gonder("Runtime.evaluate", { expression: ifade, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text);
    return r.result.value;
  };
  return { gonder, js, kapat: () => ws.close() };
}

const bekle = (ms) => new Promise((r) => setTimeout(r, ms));

async function main() {
  if (komut === "baslat") {
    const exe = [join(kok, "target", "release", "yks-app.exe"), join(kok, "target", "debug", "yks-app.exe")].find(existsSync);
    if (!exe) throw new Error("yks-app.exe yok. Önce: npm run tauri build");
    const env = { ...process.env, YKS_CDP_PORT: String(PORT) };
    const vi = arg.indexOf("--veri");
    if (vi >= 0) env.YKS_VERI = resolve(arg[vi + 1]);
    const p = spawn(exe, [], { env, detached: true, stdio: "ignore" });
    p.unref();
    for (let i = 0; i < 40; i++) {
      await bekle(500);
      try { await hedef(); console.log(`açıldı (pid ${p.pid}, port ${PORT})${env.YKS_VERI ? " veri: " + env.YKS_VERI : ""}`); return; } catch { /* bekle */ }
    }
    throw new Error("uygulama açıldı ama hata ayıklama portu cevap vermedi");
  }
  const c = await baglan();
  try {
    if (komut === "ekran") {
      // --mobil: telefon boyutunda (390x844) cek. Boyut ayari CDP oturumuna bagli, ayni oturumda yapilmali.
      const mobil = arg.includes("--mobil");
      const a = arg.filter((x) => x !== "--mobil");
      const dosya = resolve(a[0] || join(kok, "ekran", `ekran_${Date.now()}.png`));
      if (mobil) { await c.gonder("Emulation.setDeviceMetricsOverride", { width: 390, height: 844, deviceScaleFactor: 2, mobile: true }); await bekle(400); }
      if (a[1]) { await c.js(`location.hash = ${JSON.stringify(a[1])}`); await bekle(1500); }
      mkdirSync(dirname(dosya), { recursive: true });
      const r = await c.gonder("Page.captureScreenshot", { format: "png" });
      writeFileSync(dosya, Buffer.from(r.data, "base64"));
      console.log(dosya);
    } else if (komut === "git") {
      await c.js(`location.hash = ${JSON.stringify(arg[0])}`);
      await bekle(800);
      console.log("ok");
    } else if (komut === "js") {
      console.log(JSON.stringify(await c.js(arg[0]), null, 2));
    } else if (komut === "tikla") {
      const r = await c.js(`(() => {
        const m = ${JSON.stringify(arg[0])};
        const el = [...document.querySelectorAll("button, a, [role=button], .chip, label")].find((e) => e.offsetParent !== null && (e.innerText || "").trim().includes(m));
        if (!el) return "bulunamadi: " + m;
        el.click(); return "tiklandi: " + (el.innerText || "").trim().slice(0, 60);
      })()`);
      await bekle(600);
      console.log(r);
    } else if (komut === "yaz") {
      console.log(await c.js(`(() => {
        const el = document.querySelector(${JSON.stringify(arg[0])});
        if (!el) return "bulunamadi";
        const set = Object.getOwnPropertyDescriptor(el.tagName === "TEXTAREA" ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype, "value").set;
        set.call(el, ${JSON.stringify(arg[1] ?? "")});
        el.dispatchEvent(new Event("input", { bubbles: true }));
        return "yazildi";
      })()`));
    } else if (komut === "api") {
      const v = arg[1] ? JSON.parse(arg[1]) : {};
      console.log(JSON.stringify(await c.js(`window.__TAURI_INTERNALS__.invoke("api", { komut: ${JSON.stringify(arg[0])}, veri: ${JSON.stringify(v)} })`), null, 2));
    } else if (komut === "boyut") {
      const w = Number(arg[0] || 420), h = Number(arg[1] || 900);
      await c.gonder("Emulation.setDeviceMetricsOverride", { width: w, height: h, deviceScaleFactor: 1, mobile: w < 700 });
      console.log(`görünüm ${w}x${h} (sıfırlamak için: boyut 0 0)`);
      if (!w) await c.gonder("Emulation.clearDeviceMetricsOverride");
    } else if (komut === "yenile") {
      // JS hatalarini kalici olarak yakalayan kanca kur ve sayfayi yenile
      await c.gonder("Page.enable");
      await c.gonder("Page.addScriptToEvaluateOnNewDocument", { source: `(() => {
        const yaz = (m) => { try { const l = JSON.parse(sessionStorage.getItem("yks_hatalar") || "[]"); l.push(String(m).slice(0, 800)); sessionStorage.setItem("yks_hatalar", JSON.stringify(l.slice(-30))); } catch {} };
        addEventListener("error", (e) => yaz(e.error?.stack || e.message));
        addEventListener("unhandledrejection", (e) => yaz("promise: " + (e.reason?.stack || e.reason)));
        const o = console.error; console.error = (...a) => { yaz(a.map(String).join(" ")); o(...a); };
      })()` });
      await c.js(`sessionStorage.removeItem("yks_hatalar"); ${arg[0] ? `location.hash = ${JSON.stringify(arg[0])};` : ""} location.reload(); "ok"`).catch(() => {});
      await bekle(2500);
      console.log("yenilendi");
    } else if (komut === "hatalar") {
      console.log(JSON.stringify(await c.js(`JSON.parse(sessionStorage.getItem("yks_hatalar") || "[]")`), null, 2));
    } else if (komut === "kapat") {
      await c.js("window.__TAURI_INTERNALS__.invoke('plugin:window|close', { label: 'main' }).catch(() => window.close())").catch(() => {});
      console.log("kapatıldı");
    } else {
      console.log("Komutlar: baslat, ekran, git, js, tikla, yaz, api, boyut, kapat");
    }
  } finally {
    c.kapat();
  }
}

main().catch((e) => { console.error("hata:", e.message); process.exit(1); });
