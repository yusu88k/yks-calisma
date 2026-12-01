"""Kitap isleme araci: PDF -> kitap paketi (paket.json). Claude (ya da sen) her yeni kitap icin bir kez calistirir.

Kurulum:  python -m pip install pymupdf
Kullanim (proje kokunden):
  python araclar/kitap_isle.py bilgi    <pdf>                       sayfa sayisi, metin/tarama, cevap anahtari aday sayfalari
  python araclar/kitap_isle.py goruntu  <pdf> <sayfa> [--dpi 110]   sayfayi PNG yapar (gozle bakmak icin)
  python araclar/kitap_isle.py kutula   <pdf> --test "Turkce:3-14:40" --test "Sosyal:15-20:25" [--sutun 2] -o paket.json
                                                                    soru kutularini otomatik bulur, taslak paket yazar
  python araclar/kitap_isle.py onizle   <paket.json> [-o klasor]    kutulari numarali cizerek sayfa PNG'leri uretir (kontrol)
  python araclar/kitap_isle.py anahtar  <pdf> <sayfa>               metinli cevap anahtari sayfasini cozer ("1. A 2. C ...")
  python araclar/kitap_isle.py anahtar_ekle <paket.json> <test_adi> <ABCDE...>   anahtari pakete yazar

Kutulama mantigi (taranmis sayfalarda da calisir): sayfa gri tona cizilir, sutun ayrimi ortadaki bos seritten bulunur,
her sutunda "buyuk bosluktan sonra sol kenarda murekkep" = yeni soru baslangici sayilir. Sonuc taslaktir:
onizle ile kontrol et, gerekirse uygulamadaki Sayfa editorunden duzelt (kutuya tikla, yeniden ciz).
"""
import argparse
import json
import re
import sys
from pathlib import Path

try:
    import pymupdf
except ImportError:  # eski surum
    import fitz as pymupdf  # type: ignore

sys.stdout.reconfigure(encoding="utf-8")


def sayfa_aralik(s: str):
    a, _, b = s.partition("-")
    return int(a), int(b or a)


def gri(sayfa, dpi=90):
    pix = sayfa.get_pixmap(dpi=dpi, colorspace=pymupdf.csGRAY)
    return pix.width, pix.height, pix.samples


def sayfa_bloklari(sayfa, sutun=2, ust=0.075, alt=0.07, esik=170, bosluk_orani=0.018, dpi=90):
    """Sayfayi sutunlara ve bosluklarla ayrilmis icerik bloklarina boler.
    Donus: [{x0, x1, bloklar: [{y0, y1, bosluk, solda, ust}]}] (hepsi 0-1 normalize)."""
    W, H, px = gri(sayfa, dpi)
    y0, y1 = int(H * ust), int(H * (1 - alt))

    def murekkep(x, y):
        return px[y * W + x] < esik

    sinirlar = [(0, W)]
    if sutun == 2:
        en_iyi, en_az = W // 2, 10**9
        for x in range(int(W * 0.40), int(W * 0.60)):
            s = sum(1 for y in range(y0, y1, 2) if murekkep(x, y))
            if s < en_az:
                en_az, en_iyi = s, x
        sinirlar = [(0, en_iyi), (en_iyi, W)]
    sutunlar = []
    for sx0, sx1 in sinirlar:
        satirlar = [[x for x in range(sx0 + 3, sx1 - 3, 2) if murekkep(x, y)] for y in range(y0, y1)]
        dolu = [len(xs) >= 2 for xs in satirlar]
        if not any(dolu):
            continue
        tum_x = sorted(x for xs in satirlar for x in xs)
        sol = tum_x[max(0, int(len(tum_x) * 0.02))]
        sag = tum_x[min(len(tum_x) - 1, int(len(tum_x) * 0.995))]
        serit = sol + int(W * 0.03)
        min_bosluk = int(H * bosluk_orani)
        ham = []
        bas = None
        bos = 0
        onceki = 10**6
        for i, d in enumerate(dolu):
            if d:
                if bas is None:
                    bas = i
                    onceki = bos if ham else 10**6
                bos = 0
                son = i
            else:
                bos += 1
                if bas is not None and bos >= min_bosluk:
                    ham.append((bas, son, onceki))
                    bas = None
        if bas is not None:
            ham.append((bas, son, onceki))
        bloklar = []
        for b, s, onc in ham:
            if sum(len(xs) for xs in satirlar[b : s + 1]) < max(60, W * 0.08) or (s - b) < H * 0.006:
                continue  # leke, filigran kirintisi
            ilk = satirlar[b : min(s + 1, b + int(H * 0.015))]
            bloklar.append({
                "y0": (y0 + b) / H, "y1": (y0 + s) / H, "bosluk": onc / H if onc < 10**6 else 9.0,
                "solda": any(any(x <= serit for x in xs) for xs in ilk), "ust": not bloklar,
            })
        sutunlar.append({"x0": max(0, sol - W * 0.01) / W, "x1": min(W, sag + W * 0.01) / W, "bloklar": bloklar})
    return sutunlar


def kutula(sayfalar_bloklari, beklenen=None):
    """Sayfa/sutun bloklarindan soru kutulari. Beklenen soru sayisi verilirse, onundeki boslugu en buyuk
    N aday soru baslangici secilir (sutun ustleri her zaman baslangic)."""
    adaylar = []
    for sn, sutunlar in sayfalar_bloklari:
        for si, sut in enumerate(sutunlar):
            for bi, bl in enumerate(sut["bloklar"]):
                if bl["ust"] or bl["solda"]:
                    adaylar.append((sn, si, bi, bl["bosluk"] if not bl["ust"] else 9.0))
    if beklenen and len(adaylar) > beklenen:
        secili = set(a[:3] for a in sorted(adaylar, key=lambda a: -a[3])[:beklenen])
    else:
        secili = set(a[:3] for a in adaylar)
    kutular = []
    for sn, sutunlar in sayfalar_bloklari:
        for si, sut in enumerate(sutunlar):
            bl = sut["bloklar"]
            baslar = [bi for bi in range(len(bl)) if (sn, si, bi) in secili]
            for j, bi in enumerate(baslar):
                son = bl[(baslar[j + 1] - 1) if j + 1 < len(baslar) else len(bl) - 1]
                y0, y1 = bl[bi]["y0"] - 0.006, son["y1"] + 0.006
                if y1 - y0 < 0.03:
                    continue
                kutular.append({"sayfa": sn, "x": round(sut["x0"], 4), "y": round(max(0, y0), 4), "w": round(sut["x1"] - sut["x0"], 4), "h": round(min(1, y1) - max(0, y0), 4)})
    return kutular


def goreli(pdf: Path, klasor: Path) -> str:
    try:
        return str(pdf.relative_to(klasor)).replace("\\", "/")
    except ValueError:
        return str(pdf)


def komut_bilgi(a):
    d = pymupdf.open(a.pdf)
    print(f"{a.pdf}: {d.page_count} sayfa, boyut {d[0].rect.width:.0f}x{d[0].rect.height:.0f}")
    tarama = 0
    for i, s in enumerate(d):
        t = s.get_text()
        if len(t.strip()) < 30:
            tarama += 1
        if re.search(r"cevap\s+anahtar", t, re.I):
            print(f"  sayfa {i + 1}: 'cevap anahtari' geciyor")
    print(f"  {tarama} sayfa metinsiz (taranmis). Metinsiz sayfalarda anahtari gozle oku (goruntu komutu).")


def komut_goruntu(a):
    d = pymupdf.open(a.pdf)
    cikti = Path(a.cikti or f"sayfa_{a.sayfa}.png")
    d[a.sayfa - 1].get_pixmap(dpi=a.dpi).save(cikti)
    print(cikti)


def komut_kutula(a):
    d = pymupdf.open(a.pdf)
    testler = []
    for spec in a.test:
        ad, aralik, adet = (spec.split(":") + ["", ""])[:3]
        s0, s1 = sayfa_aralik(aralik)
        beklenen = int(adet) if adet else None
        bloklar = [(sn, sayfa_bloklari(d[sn - 1], a.sutun, a.ust, a.alt, bosluk_orani=a.bosluk)) for sn in range(s0, s1 + 1)]
        sorular = [{"no": i + 1, **k} for i, k in enumerate(kutula(bloklar, beklenen))]
        durum = ""
        if beklenen and len(sorular) != beklenen:
            durum = f"  <-- {len(sorular)} kutu bulundu, {beklenen} bekleniyordu: onizle ile kontrol et"
            if len(sorular) > beklenen:
                sorular = sorular[:beklenen]
            else:
                for no in range(len(sorular) + 1, beklenen + 1):
                    sorular.append({"no": no})
        print(f"{ad}: sayfa {s0}-{s1}, {len(sorular)} soru{durum}")
        testler.append({"ad": ad, "ders": a.ders or ad, "sayfa_bas": s0, "sayfa_bit": s1, "sik_sayisi": a.sik, "sorular": sorular})
    paket = {
        "surum": 1,
        "kitap": {"ad": a.ad or Path(a.pdf).stem, "ders": a.kitap_ders, "yayin": a.yayin, "tur": a.tur, "sayfa_sayisi": d.page_count},
        "pdf": goreli(Path(a.pdf).resolve(), Path(a.cikti).resolve().parent),
        "testler": testler,
    }
    Path(a.cikti).write_text(json.dumps(paket, ensure_ascii=False, indent=1), encoding="utf-8")
    print(f"yazildi: {a.cikti}")


def komut_onizle(a):
    paket = json.loads(Path(a.paket).read_text(encoding="utf-8"))
    pdf = Path(paket["pdf"])
    if not pdf.is_absolute():
        pdf = Path(a.paket).parent / pdf
    d = pymupdf.open(pdf)
    klasor = Path(a.cikti or Path(a.paket).parent / "onizleme")
    klasor.mkdir(parents=True, exist_ok=True)
    sayfalar = {}
    for t in paket["testler"]:
        for s in t.get("sorular", []):
            if s.get("w") is not None:
                sayfalar.setdefault(s["sayfa"], []).append((t["ad"], s))
    for sn, liste in sorted(sayfalar.items()):
        sayfa = d[sn - 1]
        r = sayfa.rect
        for ad, s in liste:
            kutu = pymupdf.Rect(s["x"] * r.width, s["y"] * r.height, (s["x"] + s["w"]) * r.width, (s["y"] + s["h"]) * r.height)
            sayfa.draw_rect(kutu, color=(1, 0, 0), width=1.5)
            sayfa.insert_text((kutu.x0 + 2, kutu.y0 + 12), f"{s['no']}{' ' + s['cevap'] if s.get('cevap') else ''}", fontsize=13, color=(1, 0, 0))
        yol = klasor / f"s{sn:03d}.png"
        sayfa.get_pixmap(dpi=a.dpi).save(yol)
    print(f"{len(sayfalar)} sayfa -> {klasor}")


def komut_anahtar(a):
    d = pymupdf.open(a.pdf)
    t = d[a.sayfa - 1].get_text()
    ciftler = re.findall(r"(\d{1,3})\s*[.)\-]\s*([A-E])\b", t)
    if not ciftler:
        print("Metinden anahtar cikmadi (taranmis olabilir). goruntu komutuyla sayfaya bak.")
        return
    for no, h in ciftler:
        print(f"{no}-{h}", end=" ")
    print()


def komut_anahtar_ekle(a):
    yol = Path(a.paket)
    paket = json.loads(yol.read_text(encoding="utf-8"))
    t = next((t for t in paket["testler"] if t["ad"] == a.test), None)
    if not t:
        sys.exit(f"test yok: {a.test}")
    harfler = [c for c in a.anahtar.upper() if c in "ABCDE_?"]
    var = {s["no"]: s for s in t.setdefault("sorular", [])}
    for i, h in enumerate(harfler, start=1):
        s = var.setdefault(i, {"no": i})
        if s not in t["sorular"]:
            t["sorular"].append(s)
        if h not in "_?":
            s["cevap"] = h
    t["sorular"].sort(key=lambda s: s["no"])
    yol.write_text(json.dumps(paket, ensure_ascii=False, indent=1), encoding="utf-8")
    print(f"{a.test}: {len(harfler)} cevap yazildi")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    alt = p.add_subparsers(dest="komut", required=True)
    b = alt.add_parser("bilgi"); b.add_argument("pdf"); b.set_defaults(f=komut_bilgi)
    g = alt.add_parser("goruntu"); g.add_argument("pdf"); g.add_argument("sayfa", type=int); g.add_argument("--dpi", type=int, default=110); g.add_argument("-o", "--cikti"); g.set_defaults(f=komut_goruntu)
    k = alt.add_parser("kutula"); k.add_argument("pdf"); k.add_argument("--test", action="append", required=True, help="Ad:sayfa-sayfa:soru_sayisi")
    k.add_argument("--sutun", type=int, default=2); k.add_argument("--ust", type=float, default=0.075); k.add_argument("--alt", type=float, default=0.07)
    k.add_argument("--bosluk", type=float, default=0.018, help="soru ayiran min bosluk (sayfa yuksekligi orani)")
    k.add_argument("--sik", type=int, default=5); k.add_argument("--ad"); k.add_argument("--ders"); k.add_argument("--kitap-ders", dest="kitap_ders")
    k.add_argument("--yayin"); k.add_argument("--tur", default="soru bankası"); k.add_argument("-o", "--cikti", default="paket.json"); k.set_defaults(f=komut_kutula)
    o = alt.add_parser("onizle"); o.add_argument("paket"); o.add_argument("-o", "--cikti"); o.add_argument("--dpi", type=int, default=70); o.set_defaults(f=komut_onizle)
    n = alt.add_parser("anahtar"); n.add_argument("pdf"); n.add_argument("sayfa", type=int); n.set_defaults(f=komut_anahtar)
    e = alt.add_parser("anahtar_ekle"); e.add_argument("paket"); e.add_argument("test"); e.add_argument("anahtar"); e.set_defaults(f=komut_anahtar_ekle)
    a = p.parse_args()
    a.f(a)


if __name__ == "__main__":
    main()
