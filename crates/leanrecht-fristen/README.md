# leanrecht-fristen

Fristberechnung nach §§ 187–193 BGB, § 108 AO, § 222 ZPO und § 31 VwVfG mit den gesetzlichen
Feiertagen aller 16 Länder. Das Crate ist der abhängigkeitsfreie Rust-Spiegel des Lean-4-Kerns
`lean/LeanRecht/Fristen*`; jede Funktion nennt ihr Lean-Gegenstück.

```sh
cargo test -p leanrecht-fristen --release
cargo run  -p leanrecht-fristen --release --bin fristen-verify -- \
  --data-dir data/gii --out results/fristen_verify.json
cargo run  -p leanrecht-fristen --release --bin fristen-verify -- --emit-lean   # Faelle.lean neu
```

Das Crate gehört zum Wurzel-Workspace und teilt dessen `Cargo.lock`. Der MCP-Server
(`leanrecht mcp`, Werkzeug `berechne_frist`) und die Website rechnen mit genau diesem Kern.

## Wie Lean und Rust zusammenhängen

| Ebene | Lean | Rust | Unabhängig |
|---|---|---|---|
| Allgemeine Sätze | 80 Sätze (Bijektion Datum ↔ Tageszahl, Ostern ist Sonntag, Werktag binnen 9 Tagen, Fristende nie Wochenende/Feiertag, …) | Nachprüfung auf großen Bereichen (`tests/differential.rs`) | – |
| Grenzfälle | `Faelle.lean`: 95 Sätze, je `decide +kernel` | gleiche Sollwerte | `orakel/orakel.py` |
| Flächen | 4 Prüfsummen (`#guard`), davon 2 auch als Kernel-Satz | `sweep.rs` | `orakel/orakel.py` |

`Faelle.lean` wird aus `src/faelle.rs` erzeugt; ein Test prüft, dass die eingecheckte Datei
aktuell ist. Die Sollwerte stammen aus der Normanwendung, nicht aus der Implementierung.
`LeanRecht/Fristen.lean` bricht ab, sobald ein Satz der Fristen-Module eine Achse außer
`propext`, `Classical.choice`, `Quot.sound` benutzt.

## Modellierungsentscheidungen

* **Tageszahl:** Tag 0 = 1. März 0000, proleptisch gregorianisch; Wochentag `(z + 2) % 7`
  mit 0 = Montag. Das Märzjahr macht den Schalttag zum letzten Tag des Jahres.
* **Ereignis- vs. Beginnfrist** (§ 187 Abs. 1/2 BGB) ist ein Feld der Anfrage. Behördenfristen
  nach § 108 Abs. 2 AO, § 31 Abs. 2 VwVfG sind Ereignisfristen ab Bekanntgabe.
* **§ 188 Abs. 3 BGB** kappt auf den Monatsletzten. Bei der Beginnfrist ab dem 31.01. endet
  ein Monat deshalb wie ab dem 01.02. am 28.02. (Fall B04).
* **Werktagsregel je Rechtsgebiet:** § 193 BGB nur bei Willenserklärung oder Leistung;
  § 108 Abs. 3 AO und § 222 Abs. 2 ZPO unbedingt; § 31 Abs. 3 VwVfG nicht bei Hinweis auf
  einen bestimmten Tag (Satz 2). § 108 Abs. 3 AO hat **keinen** Satz 2; die Quellenprüfung hält
  das als Negativ-Anker fest. Behördliche Leistungszeiträume (§ 108 Abs. 4 AO, § 31 Abs. 4
  VwVfG) verschieben nicht.
* **Bekanntgabefiktion** § 122 Abs. 2 Nr. 1 AO: vierter Tag nach Aufgabe zur Post bei Aufgabe ab
  dem 01.01.2025 (Postrechtsmodernisierungsgesetz), dritter Tag bei Aufgabe bis zum 31.12.2024;
  bei Sonnabend, Sonntag oder Feiertag auf den nächsten Werktag (§ 108 Abs. 3 AO,
  BFH-Rechtsprechung). Maßgeblich ist der Feiertagskalender des angegebenen Orts. Stichtagsfall:
  Aufgabe 31.12.2024 in Berlin ⇒ Freitag 03.01.2025, Aufgabe 02.01.2025 ⇒ Montag 06.01.2025
  (`bekanntgabe_postmodg_stichtag`, Fälle F08–F10).
* **Kommunale Feiertage** sind Flags des Orts: Mariä Himmelfahrt in bayerischen Gemeinden mit
  überwiegend katholischer Bevölkerung, Augsburger Hohes Friedensfest (Stadtgebiet Augsburg),
  Fronleichnam in den durch Landesrecht bestimmten Gemeinden in Sachsen und Thüringen. Ohne
  Flag gilt nur das Landesrecht. Das Saarland feiert Mariä Himmelfahrt landesweit.
* **Feiertage auf Sonntagen:** Ostersonntag und Pfingstsonntag sind in Brandenburg gesetzliche
  Feiertage (§ 2 FTG BB) und im Modell enthalten (Brandenburg 2026: 12 Feiertage). Für das
  Fristende ändern sie nichts, weil Sonntage ohnehin verschieben. Für Hessen ist die
  entsprechende Nennung nicht geprüft und nicht modelliert.
* **Historische Stände:** Buß- und Bettag bis 1994 bundesweit, danach nur Sachsen;
  Reformationstag 2017 bundesweit, in HB, HH, NI, SH seit 2018; Frauentag in Berlin seit 2019,
  in Mecklenburg-Vorpommern seit 2023; Weltkindertag in Thüringen seit 2019; Tag der Befreiung
  in Berlin 2020 und 2025; 75. Jahrestag des Volksaufstands vom 17. Juni 1953 in Berlin
  einmalig am 17.06.2028; Tag der Deutschen Einheit seit 1990. Frühere Stände (etwa der
  17. Juni vor 1990) sind nicht modelliert.

## Nicht modelliert

§ 189 Abs. 2 BGB (Monate plus halber Monat), § 190 BGB (Verlängerung), §§ 191, 192 BGB,
Termine (§ 108 Abs. 5 AO, § 31 Abs. 5 VwVfG), Stundenfristen, Fristverlängerung nach § 31
Abs. 7 VwVfG und Auslandsbekanntgabe (§ 122 Abs. 2 Nr. 2 AO). Die Quellenprüfung zitiert diese
Stellen mit dem Vermerk „nicht modelliert“. Der Wortlaut der Dreitagesfiktion (Fassung bis
31.12.2024) liegt nicht als XML vor; die Quellenprüfung belegt nur die geltende Fassung.
