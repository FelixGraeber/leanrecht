"""Unabhängige Gegenrechnung des Fristenkerns (nur Python-Standardbibliothek).

Eigene Implementierung ohne Code aus Lean oder Rust: Ostern nach Gauß mit Lichtenbergs
Korrektur, Kalender über ``datetime``, Monatslängen über ``calendar``. Prüft

* die Sollwerte der Falltabelle (``fristen-verify --faelle-tsv``) und
* die vier Flächenprüfsummen aus ``lean/LeanRecht/Fristen/Differential.lean``.

Aufruf aus dem Repo-Wurzelverzeichnis::

    cargo run --manifest-path crates/leanrecht-fristen/Cargo.toml --release -- --faelle-tsv > /tmp/faelle.tsv
    python3 crates/leanrecht-fristen/orakel/orakel.py /tmp/faelle.tsv lean/LeanRecht/Fristen/Differential.lean
"""

import calendar
import datetime as dt
import functools
import re
import sys

TAG = dt.timedelta(days=1)
LAENDER = ["BW", "BY", "BE", "BB", "HB", "HH", "HE", "MV", "NI", "NW", "RP", "SL", "SN", "ST", "SH", "TH"]


def ostern(x: int) -> dt.date:
    """Ostersonntag nach Gauß/Lichtenberg."""
    k = x // 100
    m = 15 + (3 * k + 3) // 4 - (8 * k + 13) // 25
    s = 2 - (3 * k + 3) // 4
    a = x % 19
    d = (19 * a + m) % 30
    r = (d + a // 11) // 29
    og = 21 + d - r
    sz = 7 - (x + x // 4 + s) % 7
    oe = 7 - (og - sz) % 7
    return dt.date(x, 3, 1) + (og + oe - 1) * TAG


@functools.lru_cache(maxsize=None)
def feiertage(land: str, y: int, mh: bool = False, ff: bool = False, fl: bool = False) -> frozenset:
    e = ostern(y)
    D = dt.date
    h = {D(y, 1, 1), e - 2 * TAG, e + TAG, D(y, 5, 1), e + 39 * TAG, e + 50 * TAG, D(y, 12, 25), D(y, 12, 26)}
    if y >= 1990:
        h.add(D(y, 10, 3))
    if land in ("BW", "BY", "ST"):
        h.add(D(y, 1, 6))
    if (land == "BE" and y >= 2019) or (land == "MV" and y >= 2023):
        h.add(D(y, 3, 8))
    if land == "BE" and y in (2020, 2025):
        h.add(D(y, 5, 8))
    if land == "BE" and y == 2028:  # 75. Jahrestag des 17. Juni 1953
        h.add(D(y, 6, 17))
    if land == "BB":  # § 2 FTG BB: Ostersonntag und Pfingstsonntag
        h.update({e, e + 49 * TAG})
    if land in ("BW", "BY", "HE", "NW", "RP", "SL") or (fl and land in ("SN", "TH")):
        h.add(e + 60 * TAG)
    if land == "BY" and ff:
        h.add(D(y, 8, 8))
    if land == "SL" or (land == "BY" and mh):
        h.add(D(y, 8, 15))
    if land == "TH" and y >= 2019:
        h.add(D(y, 9, 20))
    if land in ("BB", "MV", "SN", "ST", "TH") or (land in ("HB", "HH", "NI", "SH") and y >= 2018) or y == 2017:
        h.add(D(y, 10, 31))
    if land in ("BW", "BY", "NW", "RP", "SL"):
        h.add(D(y, 11, 1))
    bbt = D(y, 11, 22)  # Mittwoch vor dem 23. November
    while bbt.weekday() != 2:
        bbt -= TAG
    if land == "SN" or y <= 1994:
        h.add(bbt)
    return frozenset(h)


def werktag(d: dt.date, ort: tuple) -> bool:
    return d.weekday() < 5 and d not in feiertage(ort[0], d.year, *ort[1:])


def naechster(d: dt.date, ort: tuple) -> dt.date:
    while not werktag(d, ort):
        d += TAG
    return d


def plus_monate(d: dt.date, n: int, art: str) -> dt.date:
    idx = d.month - 1 + n
    y, m = d.year + idx // 12, idx % 12 + 1
    letzter = calendar.monthrange(y, m)[1]
    if art == "ereignis":
        return dt.date(y, m, min(d.day, letzter))
    return dt.date(y, m, d.day) - TAG if d.day <= letzter else dt.date(y, m, letzter)


def roh(art: str, anker: dt.date, dauer: str) -> dt.date:
    typ, n = dauer.split(":")
    n = int(n)
    if typ in ("tage", "wochen"):
        tage = n * (7 if typ == "wochen" else 1)
        return anker + (tage - (1 if art == "beginn" else 0)) * TAG
    return plus_monate(anker, n * (12 if typ == "jahre" else 1), art)


def werktagsregel(gebiet: str, erkl: bool, hinweis: bool, leistung: bool) -> bool:
    return {"BGB": erkl, "AO": not leistung, "ZPO": True, "VwVfG": not leistung and not hinweis}[gebiet]


def pruefe_faelle(tsv: str) -> int:
    fehler = 0
    zeilen = open(tsv, encoding="utf-8").read().splitlines()[1:]
    for z in zeilen:
        (fid, art, geb, fa, anker, dauer, land, mh, ff, fl, erkl, hin, lei, s1, s2) = z.split("\t")
        ort = (land, mh == "1", ff == "1", fl == "1")
        anker = dt.date.fromisoformat(anker)
        if art == "frist":
            r = roh(fa, anker, dauer)
            e = naechster(r, ort) if werktagsregel(geb, erkl == "1", hin == "1", lei == "1") else r
        else:
            # § 122 Abs. 2 Nr. 1 AO: dritter Tag bis 31.12.2024, vierter Tag ab 01.01.2025 (PostModG)
            tage = 3 if anker < dt.date(2025, 1, 1) else 4
            r = naechster(anker + tage * TAG, ort)
            e = naechster(plus_monate(r, 1, "ereignis"), ort)
        if (r.isoformat(), e.isoformat()) != (s1, s2):
            fehler += 1
            print(f"ABWEICHUNG {fid}: soll {s1}/{s2}, Orakel {r}/{e}")
    print(f"{len(zeilen)} Fälle, {fehler} Abweichungen")
    return fehler


P = 2305843009213693951


def mische(h: int, v: int) -> int:
    return (h * 1000003 + v) % P


def zt(d: dt.date) -> int:
    """Tageszahl mit Tag 0 = 1. März 0000 (proleptisch gregorianisch)."""
    return d.toordinal() + 305


def vt(z: int) -> dt.date:
    return dt.date.fromordinal(z - 305)


def bereich(von: dt.date, bis: dt.date):
    return range(zt(von), zt(bis) + 1)


def pruefsummen() -> dict:
    orte = [(l, False, False, False) for l in LAENDER] + [
        ("BY", True, False, False),
        ("BY", True, True, False),
        ("SN", False, False, True),
        ("TH", False, False, True),
    ]
    aus = {}
    h = 0
    for z in bereich(dt.date(1990, 1, 1), dt.date(2040, 12, 31)):
        d = vt(z)
        h = mische(mische(mische(mische(h, d.year), d.month), d.day), d.weekday())
    aus["kalenderPruefsumme"] = h
    h = 0
    for y in range(1583, 4100):
        h = mische(h, zt(ostern(y)))
    aus["osterPruefsumme"] = h
    h = 0
    for o in orte:
        for z in bereich(dt.date(2024, 1, 1), dt.date(2030, 12, 31)):
            d = vt(z)
            ist = 1 if d in feiertage(o[0], d.year, *o[1:]) else 0
            h = mische(mische(h, ist), zt(naechster(d, o)) - z)
    aus["feiertagPruefsumme"] = h
    h = 0
    for o in orte:
        for z in bereich(dt.date(2026, 1, 1), dt.date(2026, 12, 31)):
            d = vt(z)
            for art in ("ereignis", "beginn"):
                for du in ("tage:1", "tage:14", "wochen:2", "monate:1", "monate:3", "jahre:1"):
                    r = roh(art, d, du)
                    h = mische(mische(h, zt(r)), zt(naechster(r, o)))
    aus["fristPruefsumme"] = h
    return aus


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    fehler = pruefe_faelle(sys.argv[1])
    lean = dict(
        (n, int(v)) for n, v in re.findall(r"^#guard (\w+) = (\d+)$", open(sys.argv[2], encoding="utf-8").read(), re.M)
    )
    for name, wert in pruefsummen().items():
        gleich = lean.get(name) == wert
        fehler += not gleich
        print(f"{name}: Orakel {wert}, Lean {lean.get(name)} {'gleich' if gleich else 'ABWEICHUNG'}")
    return 1 if fehler else 0


if __name__ == "__main__":
    sys.exit(main())
