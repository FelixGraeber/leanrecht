//! Rechtsstand 2026: alle Parameter als exakte Ganzzahlen.
//!
//! Spiegel von `rechtsstand2026`/`annahmen2026` in `lean/LeanRecht/Transfer.lean`. Jede Zahl aus der GII-XML trägt
//! einen [`Beleg`]: Gesetz, Einheit und eine Textstelle, die `transfer-export` im
//! normalisierten Normtext wörtlich wiederfinden muss. Größen, die nicht im GII-Korpus stehen,
//! liegen getrennt in [`AnnahmeParameter`].

/// Natürliche Zahl wie in Lean (`Nat`): Subtraktion schneidet bei 0 ab.
pub type N = u128;

/// `a - b` mit Lean-Semantik (`Nat.sub`).
pub fn sub(a: N, b: N) -> N {
    a.saturating_sub(b)
}

/// Kaufmännische Rundung `a / d` (ab ,5 aufrunden) für nichtnegative Werte.
pub fn rdiv(a: N, d: N) -> N {
    (2 * a + d) / (2 * d)
}

/// Gesetzliche Parameter 2026 (Beträge in Cent, Sätze in Basispunkten, sofern nicht anders benannt).
#[derive(Clone, Debug)]
pub struct Gesetz {
    // § 32a Abs. 1 EStG (Euro, ganzzahlig skaliert)
    pub gfb: N,
    pub zone2_bis: N,
    pub zone3_bis: N,
    pub zone4_bis: N,
    /// 914,51 · 100
    pub z2_quad: N,
    /// 1 400 · 10^6
    pub z2_lin: N,
    /// 173,10 · 100
    pub z3_quad: N,
    /// 2 397 · 10^6
    pub z3_lin: N,
    /// 1 034,87 · 10^10
    pub z3_konst: N,
    /// 0,42 · 100
    pub z4_satz: N,
    /// 11 135,63 · 100
    pub z4_abzug: N,
    /// 0,45 · 100
    pub z5_satz: N,
    /// 19 470,38 · 100
    pub z5_abzug: N,
    // EStG, Euro
    pub an_pauschbetrag: N,
    pub sonderausgaben_pausch: N,
    pub vorsorge_hoechst_an: N,
    pub kv_krankengeld_abschlag_prozent: N,
    pub entlastungsbetrag_ae: N,
    pub entlastungsbetrag_weiteres_kind: N,
    pub kinderfreibetrag: N,
    pub bea_freibetrag: N,
    pub kindergeld: N,
    // SolZG
    pub soli_freigrenze_einzel: N,
    pub soli_freigrenze_zusammen: N,
    pub soli_satz_promille: N,
    pub soli_milderung_promille: N,
    // MiLoV5, SGB IV
    pub mindestlohn_cent: N,
    pub uebergang_obergrenze: N,
    // Beitragssätze (Basispunkte = 1/100 Prozent)
    pub rv_satz: N,
    pub av_satz: N,
    pub kv_satz: N,
    pub pv_satz: N,
    pub pv_zuschlag_kinderlos: N,
    pub pv_abschlag_je_kind: N,
    pub minijob_ag_rv_satz: N,
    pub minijob_rv_mindest: N,
    pub bbg_kv_monat: N,
    pub bbg_rv_monat: N,
    // SGB II / SGB XII
    pub regelbedarfsstufe: [N; 6],
    pub mehrbedarf_ae_36: N,
    pub mehrbedarf_ae_je_kind: N,
    pub mehrbedarf_ae_max: N,
    pub grundabsetzbetrag: N,
    pub fb_stufe1_bis: N,
    pub fb_stufe2_bis: N,
    pub fb_stufe3_bis: N,
    pub fb_stufe3_bis_mit_kind: N,
    pub sofortzuschlag: N,
    // BKGG
    pub kiz_mindest_ae: N,
    pub kiz_mindest_paar: N,
    pub kiz_minderung_prozent: N,
    // WoGG
    pub wogg_hoechst: [[N; 7]; 5],
    pub wogg_hoechst_mehr: [N; 7],
    pub wogg_heiz: [N; 5],
    pub wogg_heiz_mehr: N,
    pub wogg_klima: [N; 5],
    pub wogg_klima_mehr: N,
    /// a, b, c · 10^10 für 1 bis 5 Haushaltsmitglieder
    pub wogg_a: [N; 5],
    pub wogg_b: [N; 5],
    pub wogg_c: [N; 5],
    pub wogg_m_min: [N; 5],
    pub wogg_y_min: [N; 5],
    pub wogg_abzug_prozent: N,
    pub wogg_fb_alleinerziehend: N,
    pub wogg_mindestbetrag: N,
}

pub const GESETZ: Gesetz = Gesetz {
    gfb: 12_348,
    zone2_bis: 17_799,
    zone3_bis: 69_878,
    zone4_bis: 277_825,
    z2_quad: 91_451,
    z2_lin: 1_400_000_000,
    z3_quad: 17_310,
    z3_lin: 2_397_000_000,
    z3_konst: 10_348_700_000_000,
    z4_satz: 42,
    z4_abzug: 1_113_563,
    z5_satz: 45,
    z5_abzug: 1_947_038,
    an_pauschbetrag: 1_230,
    sonderausgaben_pausch: 36,
    vorsorge_hoechst_an: 1_900,
    kv_krankengeld_abschlag_prozent: 4,
    entlastungsbetrag_ae: 4_260,
    entlastungsbetrag_weiteres_kind: 240,
    kinderfreibetrag: 3_414,
    bea_freibetrag: 1_464,
    kindergeld: 259,
    soli_freigrenze_einzel: 20_350,
    soli_freigrenze_zusammen: 40_700,
    soli_satz_promille: 55,
    soli_milderung_promille: 119,
    mindestlohn_cent: 1_390,
    uebergang_obergrenze: 200_000,
    rv_satz: 1_860,
    av_satz: 260,
    kv_satz: 1_460,
    pv_satz: 360,
    pv_zuschlag_kinderlos: 60,
    pv_abschlag_je_kind: 25,
    minijob_ag_rv_satz: 1_500,
    minijob_rv_mindest: 17_500,
    bbg_kv_monat: 581_250,
    bbg_rv_monat: 845_000,
    regelbedarfsstufe: [56_300, 50_600, 45_100, 47_100, 39_000, 35_700],
    mehrbedarf_ae_36: 36,
    mehrbedarf_ae_je_kind: 12,
    mehrbedarf_ae_max: 60,
    grundabsetzbetrag: 10_000,
    fb_stufe1_bis: 52_000,
    fb_stufe2_bis: 100_000,
    fb_stufe3_bis: 120_000,
    fb_stufe3_bis_mit_kind: 150_000,
    sofortzuschlag: 2_500,
    kiz_mindest_ae: 60_000,
    kiz_mindest_paar: 90_000,
    kiz_minderung_prozent: 45,
    wogg_hoechst: [
        [36_100, 40_800, 45_600, 51_100, 56_200, 61_500, 67_700],
        [43_700, 49_300, 55_100, 61_900, 68_000, 74_500, 82_000],
        [52_100, 58_700, 65_700, 73_700, 80_900, 88_700, 97_500],
        [60_800, 68_600, 76_600, 85_800, 94_600, 103_500, 113_900],
        [69_400, 78_200, 87_500, 98_200, 108_000, 118_300, 130_200],
    ],
    wogg_hoechst_mehr: [8_200, 9_400, 10_600, 11_900, 12_900, 14_900, 16_300],
    wogg_heiz: [11_040, 14_260, 17_020, 19_780, 22_540],
    wogg_heiz_mehr: 2_760,
    wogg_klima: [1_920, 2_480, 2_960, 3_440, 3_920],
    wogg_klima_mehr: 480,
    wogg_a: [400_000_000, 300_000_000, 200_000_000, 100_000_000, 0],
    wogg_b: [4_797_000, 3_571_000, 2_917_000, 2_163_000, 1_907_000],
    wogg_c: [408_000, 304_000, 245_000, 176_000, 172_000],
    wogg_m_min: [5_400, 6_700, 7_900, 9_200, 10_300],
    wogg_y_min: [39_600, 67_900, 90_600, 113_200, 135_800],
    wogg_abzug_prozent: 10,
    wogg_fb_alleinerziehend: 132_000,
    wogg_mindestbetrag: 1_000,
};

/// Größen, die nicht im GII-Korpus stehen: einzeln ausgewiesen, mit Quelle.
#[derive(Clone, Debug)]
pub struct AnnahmeParameter {
    /// Durchschnittlicher Zusatzbeitragssatz 2026 (Basispunkte).
    pub zusatzbeitrag: N,
    /// Höchstbetrag des Kinderzuschlags 2026 je Kind (Cent).
    pub kiz_hoechstbetrag: N,
    /// Wohnkosten 2020 laut 12. Existenzminimumbericht (Euro/Jahr): Alleinstehende, Ehepaare, Kinder.
    pub emb12_wohnkosten_alleinstehend: N,
    pub emb12_wohnkosten_ehepaar: N,
    pub emb12_wohnkosten_kind: N,
    /// Wohnkostenanteil der Eltern in ganzen Prozent für 1 bis 5 Kinder (Tabelle der Familienkasse,
    /// DA-KiZ zu § 6a Abs. 5 Satz 4 BKGG): Alleinstehende/Alleinerziehende und Elternpaare.
    /// Ab dem fünften Kind gilt der Wert für fünf Kinder.
    pub kiz_wohnanteil_prozent_alleinstehend: [N; 5],
    pub kiz_wohnanteil_prozent_paar: [N; 5],
}

pub const ANNAHMEN: AnnahmeParameter = AnnahmeParameter {
    zusatzbeitrag: 290,
    kiz_hoechstbetrag: 29_700,
    emb12_wohnkosten_alleinstehend: 3_552 + 660,
    emb12_wohnkosten_ehepaar: 5_328 + 852,
    emb12_wohnkosten_kind: 1_068 + 180,
    kiz_wohnanteil_prozent_alleinstehend: [77, 63, 53, 46, 40],
    kiz_wohnanteil_prozent_paar: [83, 71, 62, 55, 50],
};

/// Gesamtsozialversicherungsbeitragssatz (§ 20 Abs. 2a Satz 3 SGB IV), Basispunkte:
/// RV + PV + AV + allgemeiner KV-Satz + durchschnittlicher Zusatzbeitragssatz.
pub fn gesamtsv_satz(g: &Gesetz, a: &AnnahmeParameter) -> N {
    g.rv_satz + g.pv_satz + g.av_satz + g.kv_satz + a.zusatzbeitrag
}

/// Faktor F (§ 20 Abs. 2a Satz 2 SGB IV) in 1/10 000: 28 % geteilt durch den
/// Gesamtsozialversicherungsbeitragssatz, auf vier Nachkommastellen gerundet (bekannt gegeben
/// vom BMAS nach Satz 5; 2026: 28 / 42,3 = 0,6619).
pub fn faktor_f(g: &Gesetz, a: &AnnahmeParameter) -> N {
    rdiv(2_800 * 10_000, gesamtsv_satz(g, a))
}

/// § 8 Abs. 1a SGB IV: Mindestlohn · 130 / 3, auf volle Euro aufgerundet (Cent).
pub fn geringfuegigkeitsgrenze(g: &Gesetz) -> N {
    // Lean: `(mindestlohnCent * 130 + 299) / 300 * 100` (gleichwertig).
    (g.mindestlohn_cent * 130).div_ceil(300) * 100
}

/// Beleg einer Zahl im GII-Korpus: die Textstelle muss im normalisierten Text der Einheit stehen.
#[derive(Debug)]
pub struct Beleg {
    pub parameter: &'static str,
    pub wert: &'static str,
    pub gesetz: &'static str,
    pub einheit: &'static str,
    pub textstelle: &'static str,
}

pub const BELEGE: &[Beleg] = &[
    Beleg {
        parameter: "Grundfreibetrag / Zone 1",
        wert: "12348",
        gesetz: "estg",
        einheit: "§ 32a",
        textstelle: "1. bis 12 348 Euro (Grundfreibetrag): 0;",
    },
    Beleg {
        parameter: "Zone 2",
        wert: "(914,51·y + 1400)·y",
        gesetz: "estg",
        einheit: "§ 32a",
        textstelle: "2. von 12 349 Euro bis 17 799 Euro: (914,51 • y + 1 400) • y;",
    },
    Beleg {
        parameter: "Zone 3",
        wert: "(173,10·z + 2397)·z + 1034,87",
        gesetz: "estg",
        einheit: "§ 32a",
        textstelle: "3. von 17 800 Euro bis 69 878 Euro: (173,10 • z + 2 397) • z + 1 034,87;",
    },
    Beleg {
        parameter: "Zone 4",
        wert: "0,42·x − 11135,63",
        gesetz: "estg",
        einheit: "§ 32a",
        textstelle: "4. von 69 879 Euro bis 277 825 Euro: 0,42 • x – 11 135,63;",
    },
    Beleg {
        parameter: "Zone 5",
        wert: "0,45·x − 19470,38",
        gesetz: "estg",
        einheit: "§ 32a",
        textstelle: "5. von 277 826 Euro an: 0,45 • x – 19 470,38.",
    },
    Beleg {
        parameter: "Rundung Tarif",
        wert: "abrunden",
        gesetz: "estg",
        einheit: "§ 32a",
        textstelle: "Der sich ergebende Steuerbetrag ist auf den nächsten vollen Euro-Betrag abzurunden.",
    },
    Beleg {
        parameter: "Splitting",
        wert: "2·T(zvE/2)",
        gesetz: "estg",
        einheit: "§ 32a",
        textstelle: "das Zweifache des Steuerbetrags, der sich für die Hälfte ihres gemeinsam zu versteuernden Einkommens nach Absatz 1 ergibt (Splitting-Verfahren)",
    },
    Beleg {
        parameter: "Arbeitnehmer-Pauschbetrag",
        wert: "1230",
        gesetz: "estg",
        einheit: "§ 9a",
        textstelle: "ein Arbeitnehmer-Pauschbetrag von 1 230 Euro;",
    },
    Beleg {
        parameter: "Rentenbeiträge 100 %",
        wert: "100",
        gesetz: "estg",
        einheit: "§ 10",
        textstelle: "ab dem Kalenderjahr 2023 beträgt er 100 Prozent.",
    },
    Beleg {
        parameter: "KV-Abschlag Krankengeld",
        wert: "4",
        gesetz: "estg",
        einheit: "§ 10",
        textstelle: "ist der jeweilige Beitrag um 4 Prozent zu vermindern;",
    },
    Beleg {
        parameter: "Höchstbetrag sonstige Vorsorge (AN)",
        wert: "1900",
        gesetz: "estg",
        einheit: "§ 10",
        textstelle: "Der Höchstbetrag beträgt 1 900 Euro bei Steuerpflichtigen",
    },
    Beleg {
        parameter: "Basisvorsorge geht vor",
        wert: "Nr. 3 > Höchstbetrag",
        gesetz: "estg",
        einheit: "§ 10",
        textstelle: "sind diese abzuziehen und ein Abzug von Vorsorgeaufwendungen im Sinne des Absatzes 1 Nummer 3a scheidet aus.",
    },
    Beleg {
        parameter: "Sonderausgaben-Pauschbetrag",
        wert: "36",
        gesetz: "estg",
        einheit: "§ 10c",
        textstelle: "wird ein Pauschbetrag von 36 Euro abgezogen",
    },
    Beleg {
        parameter: "Entlastungsbetrag Alleinerziehende",
        wert: "4260",
        gesetz: "estg",
        einheit: "§ 24b",
        textstelle: "beträgt der Entlastungsbetrag im Kalenderjahr 4 260 Euro.",
    },
    Beleg {
        parameter: "Kinderfreibetrag / BEA",
        wert: "3414 / 1464",
        gesetz: "estg",
        einheit: "§ 32",
        textstelle: "ein Freibetrag von 3 414 Euro für das sächliche Existenzminimum des Kindes (Kinderfreibetrag) sowie ein Freibetrag von 1 464 Euro",
    },
    Beleg {
        parameter: "Günstigerprüfung",
        wert: "Hinzurechnung Kindergeld",
        gesetz: "estg",
        einheit: "§ 31",
        textstelle: "erhöht sich die unter Abzug dieser Freibeträge ermittelte tarifliche Einkommensteuer um den Anspruch auf Kindergeld",
    },
    Beleg {
        parameter: "Kindergeld",
        wert: "259",
        gesetz: "estg",
        einheit: "§ 66",
        textstelle: "Das Kindergeld beträgt monatlich für jedes Kind 259 Euro.",
    },
    Beleg {
        parameter: "Kindergeld (BKGG)",
        wert: "259",
        gesetz: "bkgg_1996",
        einheit: "§ 6",
        textstelle: "Das Kindergeld beträgt monatlich für jedes Kind 259 Euro.",
    },
    Beleg {
        parameter: "Soli-Freigrenzen",
        wert: "40700 / 20350",
        gesetz: "solzg_1995",
        einheit: "§ 3",
        textstelle: "1. in den Fällen des § 32a Absatz 5 und 6 des Einkommensteuergesetzes 40 700 Euro, 2. in anderen Fällen 20 350 Euro übersteigt.",
    },
    Beleg {
        parameter: "Soli-Satz / Milderung",
        wert: "5,5 % / 11,9 %",
        gesetz: "solzg_1995",
        einheit: "§ 4",
        textstelle: "Der Solidaritätszuschlag beträgt 5,5 Prozent der Bemessungsgrundlage. Er beträgt nicht mehr als 11,9 Prozent des Unterschiedsbetrages",
    },
    Beleg {
        parameter: "Mindestlohn 2026",
        wert: "13,90",
        gesetz: "milov5",
        einheit: "§ 1",
        textstelle: "1. ab 1. Januar 2026 13,90 Euro brutto je Zeitstunde,",
    },
    Beleg {
        parameter: "Geringfügigkeitsgrenze",
        wert: "Mindestlohn·130/3 aufgerundet",
        gesetz: "sgb_4",
        einheit: "§ 8",
        textstelle: "indem der Mindestlohn mit 130 vervielfacht, durch drei geteilt und auf volle Euro aufgerundet wird.",
    },
    Beleg {
        parameter: "Übergangsbereich",
        wert: "2000",
        gesetz: "sgb_4",
        einheit: "§ 20",
        textstelle: "die regelmäßig 2 000 Euro im Monat nicht übersteigen;",
    },
    Beleg {
        parameter: "Faktor F",
        wert: "28 % / Gesamtsozialversicherungsbeitragssatz",
        gesetz: "sgb_4",
        einheit: "§ 20",
        textstelle: "F der Faktor, der sich berechnet, indem der Wert 28 Prozent geteilt wird durch den Gesamtsozialversicherungsbeitragssatz des Kalenderjahres",
    },
    Beleg {
        parameter: "Gesamtsozialversicherungsbeitragssatz",
        wert: "RV + PV + AV + KV + Ø-Zusatzbeitrag",
        gesetz: "sgb_4",
        einheit: "§ 20",
        textstelle: "Der Gesamtsozialversicherungsbeitragssatz eines Kalenderjahres ist die Summe der zum 1. Januar desselben Kalenderjahres geltenden Beitragssätze in der allgemeinen Rentenversicherung, in der sozialen Pflegeversicherung sowie zur Arbeitsförderung und des um den durchschnittlichen Zusatzbeitragssatz erhöhten allgemeinen Beitragssatzes in der gesetzlichen Krankenversicherung.",
    },
    Beleg {
        parameter: "Übergangsbereich AN-Anteil (BVV)",
        wert: "halbe Sätze auf BE nach § 20 Abs. 2a Satz 6 SGB IV",
        gesetz: "beitrvv",
        einheit: "§ 2",
        textstelle: "Der vom Beschäftigten zu tragende Beitragsanteil wird durch Anwendung des jeweiligen halben Beitragssatzes zur gesetzlichen Rentenversicherung, der sozialen Pflegeversicherung nach § 55 Absatz 1 Satz 1 des Elften Buches Sozialgesetzbuch, zur Arbeitsförderung und der gesetzlichen Krankenversicherung sowie des halben kassenindividuellen Zusatzbeitragssatzes auf die nach § 20 Absatz 2a Satz 6 des Vierten Buches Sozialgesetzbuch ermittelte beitragspflichtige Einnahme berechnet und gerundet.",
    },
    Beleg {
        parameter: "Übergangsbereich PV-Kinderlosenzuschlag (BVV)",
        wert: "0,6 % auf BE nach § 20 Abs. 2a Satz 1 SGB IV",
        gesetz: "beitrvv",
        einheit: "§ 2",
        textstelle: "Vom Beschäftigten allein zu tragende Beitragsanteile werden durch Anwendung des maßgebenden Beitragssatzes oder Beitragszuschlags auf die beitragspflichtige Einnahme nach § 20 Absatz 2a Satz 1 des Vierten Buches Sozialgesetzbuch berechnet und auf zwei Dezimalstellen gerundet.",
    },
    Beleg {
        parameter: "Übergangsbereich PV-Abschläge (BVV)",
        wert: "0,25 % je Kind auf BE nach § 20 Abs. 2a Satz 6 SGB IV",
        gesetz: "beitrvv",
        einheit: "§ 2",
        textstelle: "Die den Beitragsanteil des Beschäftigten reduzierenden Beträge werden durch Anwendung des maßgebenden Beitragsabschlags auf die beitragspflichtige Einnahme nach § 20 Absatz 2a Satz 6 des Vierten Buches Sozialgesetzbuch berechnet und auf zwei Dezimalstellen gerundet.",
    },
    Beleg {
        parameter: "Rundung SGB VI",
        wert: "ab 5 aufrunden",
        gesetz: "sgb_6",
        einheit: "§ 121",
        textstelle: "wird die letzte Dezimalstelle um 1 erhöht, wenn sich in der folgenden Dezimalstelle eine der Zahlen 5 bis 9 ergeben würde.",
    },
    Beleg {
        parameter: "Geldbeträge zwei Dezimalstellen",
        wert: "2",
        gesetz: "sgb_6",
        einheit: "§ 123",
        textstelle: "Berechnungen von Geldbeträgen werden auf zwei Dezimalstellen durchgeführt.",
    },
    Beleg {
        parameter: "Minijob RV-Mindestbemessung",
        wert: "175",
        gesetz: "sgb_6",
        einheit: "§ 163",
        textstelle: "mindestens jedoch der Betrag in Höhe von 175 Euro.",
    },
    Beleg {
        parameter: "Minijob RV-Befreiung auf Antrag",
        wert: "§ 6 Abs. 1b SGB VI",
        gesetz: "sgb_6",
        einheit: "§ 6",
        textstelle: "(1b) Personen, die eine geringfügige Beschäftigung nach § 8 Absatz 1 Nummer 1 oder § 8a in Verbindung mit § 8 Absatz 1 Nummer 1 des Vierten Buches ausüben, werden auf Antrag von der Versicherungspflicht befreit.",
    },
    Beleg {
        parameter: "Minijob AG-Anteil RV",
        wert: "15",
        gesetz: "sgb_6",
        einheit: "§ 168",
        textstelle: "von den Arbeitgebern in Höhe des Betrages, der 15 vom Hundert des der Beschäftigung zugrunde liegenden Arbeitsentgelts entspricht, im Übrigen vom Versicherten,",
    },
    Beleg {
        parameter: "RV-Beitragssatz 2026",
        wert: "18,6",
        gesetz: "rvbeitrsbek_2026",
        einheit: "(XXXX)",
        textstelle: "Der Beitragssatz für das Jahr 2026 beträgt weiterhin in der allgemeinen Rentenversicherung 18,6 Prozent",
    },
    Beleg {
        parameter: "AV-Beitragssatz",
        wert: "2,6",
        gesetz: "sgb_3",
        einheit: "§ 341",
        textstelle: "Der Beitragssatz beträgt 2,6 Prozent.",
    },
    Beleg {
        parameter: "KV allgemeiner Beitragssatz",
        wert: "14,6",
        gesetz: "sgb_5",
        einheit: "§ 241",
        textstelle: "Der allgemeine Beitragssatz beträgt 14,6 Prozent der beitragspflichtigen Einnahmen der Mitglieder.",
    },
    Beleg {
        parameter: "PV-Beitragssatz",
        wert: "3,6",
        gesetz: "pbav_2025",
        einheit: "§ 1",
        textstelle: "wird zum 1. Januar 2025 auf 3,6 Prozent der beitragspflichtigen Einnahmen der Mitglieder festgesetzt.",
    },
    Beleg {
        parameter: "PV-Zuschlag / Abschlag",
        wert: "0,6 / 0,25",
        gesetz: "sgb_11",
        einheit: "§ 55",
        textstelle: "um einen Beitragszuschlag in Höhe von 0,6 Beitragssatzpunkten (Beitragszuschlag für Kinderlose)",
    },
    Beleg {
        parameter: "PV-Abschlag je Kind",
        wert: "0,25",
        gesetz: "sgb_11",
        einheit: "§ 55",
        textstelle: "für jedes Kind ab dem zweiten Kind bis zum fünften Kind um jeweils einen Abschlag in Höhe von 0,25 Beitragssatzpunkten",
    },
    Beleg {
        parameter: "BBG KV/PV (JAEG § 6 Abs. 7 SGB V)",
        wert: "5812,50",
        gesetz: "svbezgrv_2026",
        einheit: "§ 2",
        textstelle: "auf 69 750 Euro festgesetzt. Umgerechnet auf den Monat ergeben sich 5 812,50 Euro.",
    },
    Beleg {
        parameter: "BBG RV/AV",
        wert: "8450",
        gesetz: "svbezgrv_2026",
        einheit: "§ 4",
        textstelle: "in der allgemeinen Rentenversicherung auf 101 400 Euro jährlich; umgerechnet auf den Monat ergeben sich 8 450 Euro,",
    },
    Beleg {
        parameter: "Regelbedarfsstufen 2026",
        wert: "563/506/451/471/390/357",
        gesetz: "rbsfv_2026",
        einheit: "§ 2",
        textstelle: "1. Januar 2026 563 506 451 471 390 357",
    },
    Beleg {
        parameter: "Mehrbedarf Alleinerziehende",
        wert: "36 % / 12 % / 60 %",
        gesetz: "sgb_2",
        einheit: "§ 21",
        textstelle: "1. in Höhe von 36 Prozent des nach § 20 Absatz 2 maßgebenden Bedarfs, wenn sie mit einem Kind unter sieben Jahren",
    },
    Beleg {
        parameter: "Grundabsetzbetrag",
        wert: "100",
        gesetz: "sgb_2",
        einheit: "§ 11b",
        textstelle: "ein Betrag von insgesamt 100 Euro monatlich von dem Einkommen aus Erwerbstätigkeit abzusetzen.",
    },
    Beleg {
        parameter: "Erwerbstätigenfreibetrag 20 %",
        wert: "100–520",
        gesetz: "sgb_2",
        einheit: "§ 11b",
        textstelle: "der 100 Euro übersteigt und nicht mehr als 520 Euro beträgt, auf 20 Prozent,",
    },
    Beleg {
        parameter: "Erwerbstätigenfreibetrag 30 %",
        wert: "520–1000",
        gesetz: "sgb_2",
        einheit: "§ 11b",
        textstelle: "der 520 Euro übersteigt und nicht mehr als 1 000 Euro beträgt, auf 30 Prozent und",
    },
    Beleg {
        parameter: "Erwerbstätigenfreibetrag 10 %",
        wert: "1000–1200",
        gesetz: "sgb_2",
        einheit: "§ 11b",
        textstelle: "der 1 000 Euro übersteigt und nicht mehr als 1 200 Euro beträgt, auf 10 Prozent.",
    },
    Beleg {
        parameter: "Obergrenze mit Kind",
        wert: "1500",
        gesetz: "sgb_2",
        einheit: "§ 11b",
        textstelle: "die mindestens ein minderjähriges Kind haben, ein Betrag von 1 500 Euro.",
    },
    Beleg {
        parameter: "Vorrang Wohngeld/Kinderzuschlag",
        wert: "3 Monate",
        gesetz: "sgb_2",
        einheit: "§ 12a",
        textstelle: "wenn dadurch nicht die Hilfebedürftigkeit aller Mitglieder der Bedarfsgemeinschaft für einen zusammenhängenden Zeitraum von mindestens drei Monaten beseitigt würde.",
    },
    Beleg {
        parameter: "Deckungsreihenfolge",
        wert: "§§ 20, 21, 23 vor § 22",
        gesetz: "sgb_2",
        einheit: "§ 19",
        textstelle: "Die Leistungen zur Sicherung des Lebensunterhalts werden in Höhe der Bedarfe nach den Absätzen 1 und 2 erbracht, soweit diese nicht durch das zu berücksichtigende Einkommen und Vermögen gedeckt sind.",
    },
    Beleg {
        parameter: "Kinderzuschlag/Kindergeld als Einkommen des Kindes",
        wert: "§ 11 Abs. 1 S. 4",
        gesetz: "sgb_2",
        einheit: "§ 11",
        textstelle: "Der Kinderzuschlag nach § 6a des Bundeskindergeldgesetzes ist als Einkommen dem jeweiligen Kind zuzurechnen.",
    },
    Beleg {
        parameter: "Sofortzuschlag Kinder",
        wert: "Regelbedarfsstufen 3–6",
        gesetz: "sgb_2",
        einheit: "§ 72",
        textstelle: "Kinder, Jugendliche und junge Erwachsene, die Anspruch auf Grundsicherungsgeld haben, dem ein Regelbedarf nach den Regelbedarfsstufen 3, 4, 5 oder 6 zu Grunde liegt,",
    },
    Beleg {
        parameter: "Sofortzuschlag",
        wert: "25",
        gesetz: "sgb_2",
        einheit: "§ 72",
        textstelle: "haben zusätzlich Anspruch auf einen monatlichen Sofortzuschlag in Höhe von 25 Euro.",
    },
    Beleg {
        parameter: "KiZ-Mindesteinkommen",
        wert: "900 / 600",
        gesetz: "bkgg_1996",
        einheit: "§ 6a",
        textstelle: "in Höhe von mindestens 900 Euro oder, wenn sie alleinerziehend sind, in Höhe von mindestens 600 Euro verfügen, wobei Beträge nach § 11b des Zweiten Buches Sozialgesetzbuch nicht abzusetzen sind,",
    },
    Beleg {
        parameter: "KiZ ohne Hilfebedürftigkeit",
        wert: "§ 6a Abs. 1 Nr. 3",
        gesetz: "bkgg_1996",
        einheit: "§ 6a",
        textstelle: "bei Bezug des Kinderzuschlags keine Hilfebedürftigkeit im Sinne des § 9 des Zweiten Buches Sozialgesetzbuch besteht",
    },
    Beleg {
        parameter: "KiZ-Minderung Elterneinkommen",
        wert: "45",
        gesetz: "bkgg_1996",
        einheit: "§ 6a",
        textstelle: "Der Gesamtkinderzuschlag wird um 45 Prozent des Betrags, um den die monatlichen Erwerbseinkünfte den maßgebenden Betrag übersteigen, monatlich gemindert.",
    },
    Beleg {
        parameter: "KiZ Wohnkostenaufteilung",
        wert: "12. Existenzminimumbericht",
        gesetz: "bkgg_1996",
        einheit: "§ 6a",
        textstelle: "in dem Verhältnis aufzuteilen, das sich aus den im 12. Bericht der Bundesregierung über die Höhe des Existenzminimums von Erwachsenen und Kindern festgestellten entsprechenden Bedarfen",
    },
    Beleg {
        parameter: "KiZ erweiterter Zugang",
        wert: "§ 6a Abs. 1a (höchstens 100 € Lücke)",
        gesetz: "bkgg_1996",
        einheit: "§ 6a",
        textstelle: "der Bedarfsgemeinschaft zur Vermeidung von Hilfebedürftigkeit aber mit ihrem Einkommen, dem Kinderzuschlag und dem Wohngeld höchstens 100 Euro fehlen,",
    },
    Beleg {
        parameter: "KiZ Einkommen des Kindes",
        wert: "§ 6a Abs. 3",
        gesetz: "bkgg_1996",
        einheit: "§ 6a",
        textstelle: "Der Kinderzuschlag wird um 45 Prozent des zu berücksichtigenden Einkommens des Kindes monatlich gemindert.",
    },
    Beleg {
        parameter: "KiZ Bewilligungszeitraum",
        wert: "6 Monate",
        gesetz: "bkgg_1996",
        einheit: "§ 6a",
        textstelle: "Über den Gesamtkinderzuschlag ist jeweils für sechs Monate zu entscheiden (Bewilligungszeitraum).",
    },
    Beleg {
        parameter: "KiZ keine Änderung im Bewilligungszeitraum",
        wert: "§ 6a Abs. 7 S. 3",
        gesetz: "bkgg_1996",
        einheit: "§ 6a",
        textstelle: "Änderungen in den tatsächlichen oder rechtlichen Verhältnissen während des laufenden Bewilligungszeitraums sind abweichend von § 48 des Zehnten Buches Sozialgesetzbuch nicht zu berücksichtigen,",
    },
    Beleg {
        parameter: "KiZ Einkommensdurchschnitt",
        wert: "6 Monate vor Bewilligungszeitraum",
        gesetz: "bkgg_1996",
        einheit: "§ 6a",
        textstelle: "Für die Ermittlung des monatlich zu berücksichtigenden Einkommens ist der Durchschnitt des Einkommens aus den sechs Monaten vor Beginn des Bewilligungszeitraums maßgeblich.",
    },
    Beleg {
        parameter: "KiZ-Rundung Auszahlung",
        wert: "volle Euro, ab 50 Cent aufrunden",
        gesetz: "bkgg_1996",
        einheit: "§ 11",
        textstelle: "(2) Auszuzahlende Beträge sind auf Euro abzurunden, und zwar unter 50 Cent nach unten, sonst nach oben.",
    },
    Beleg {
        parameter: "KiZ-Sofortzuschlag im Höchstbetrag",
        wert: "25",
        gesetz: "bkgg_1996",
        einheit: "§ 6a",
        textstelle: "Der Betrag nach Satz 3 erhöht sich um einen Sofortzuschlag in Höhe von 25 Euro.",
    },
    Beleg {
        parameter: "Ausschluss Wohngeld bei Grundsicherungsgeld",
        wert: "§ 7 Abs. 1 Nr. 1",
        gesetz: "wogg",
        einheit: "§ 7",
        textstelle: "Vom Wohngeld ausgeschlossen sind Empfänger und Empfängerinnen von 1. Grundsicherungsgeld nach dem Zweiten Buch Sozialgesetzbuch",
    },
    Beleg {
        parameter: "Höchstbeträge Mietenstufe IV",
        wert: "511/619/737/858",
        gesetz: "wogg",
        einheit: "Anlage 1",
        textstelle: "1 I 361 II 408 III 456 IV 511 V 562 VI 615 VII 677 2 I 437 II 493 III 551 IV 619 V 680 VI 745 VII 820 3 I 521 II 587 III 657 IV 737 V 809 VI 887 VII 975 4 I 608 II 686 III 766 IV 858 V 946 VI 1 035 VII 1 139",
    },
    Beleg {
        parameter: "Heizkostenentlastung",
        wert: "110,40/142,60/170,20/197,80",
        gesetz: "wogg",
        einheit: "§ 12",
        textstelle: "1 14,40 96 110,40 2 18,60 124 142,60 3 22,20 148 170,20 4 25,80 172 197,80 5 29,40 196 225,40",
    },
    Beleg {
        parameter: "Klimakomponente",
        wert: "19,20/24,80/29,60/34,40",
        gesetz: "wogg",
        einheit: "§ 12",
        textstelle: "1 19,20 2 24,80 3 29,60 4 34,40 5 39,20",
    },
    Beleg {
        parameter: "Pauschaler Abzug",
        wert: "je 10 %",
        gesetz: "wogg",
        einheit: "§ 16",
        textstelle: "jeweils 10 Prozent abzuziehen, wenn zu erwarten ist, dass im Bewilligungszeitraum die folgenden Steuern und Pflichtbeiträge zu leisten sind: 1. Steuern vom Einkommen, 2. Pflichtbeiträge zur gesetzlichen Kranken- und Pflegeversicherung, 3. Pflichtbeiträge zur gesetzlichen Rentenversicherung.",
    },
    Beleg {
        parameter: "Freibetrag Alleinerziehende",
        wert: "1320",
        gesetz: "wogg",
        einheit: "§ 17",
        textstelle: "3. 1 320 Euro, wenn a) ein zu berücksichtigendes Haushaltsmitglied ausschließlich mit einem Kind oder mehreren Kindern Wohnraum gemeinsam bewohnt",
    },
    Beleg {
        parameter: "Wohngeldformel",
        wert: "1,15·(M − (a + b·M + c·Y)·Y)",
        gesetz: "wogg",
        einheit: "§ 19",
        textstelle: "beträgt 1,15 · (M – (a + b · M + c · Y) · Y) Euro.",
    },
    Beleg {
        parameter: "Werte a, b, c",
        wert: "Anlage 2",
        gesetz: "wogg",
        einheit: "Anlage 2",
        textstelle: "a 4,000E-2 3,000E-2 2,000E-2 1,000E-2 0 – 1,000E-2 b 4,797E-4 3,571E-4 2,917E-4 2,163E-4 1,907E-4 1,722E-4 c 4,080E-5 3,040E-5 2,450E-5 1,760E-5 1,720E-5 1,660E-5",
    },
    Beleg {
        parameter: "Mindestwerte M, Y",
        wert: "Anlage 3 Nr. 1",
        gesetz: "wogg",
        einheit: "Anlage 3",
        textstelle: "M 54 67 79 92 103 103 Y 396 679 906 1 132 1 358 1 585",
    },
    Beleg {
        parameter: "Festkomma 10 Stellen",
        wert: "10",
        gesetz: "wogg",
        einheit: "Anlage 3",
        textstelle: "Hierbei sind die Dezimalzahlen als Festkommazahlen mit zehn Nachkommastellen zu berechnen.",
    },
    Beleg {
        parameter: "Rundung Wohngeld",
        wert: "kaufmännisch auf Euro",
        gesetz: "wogg",
        einheit: "Anlage 3",
        textstelle: "ist bis unter 0,50 Euro auf den nächsten vollen Euro-Betrag abzurunden sowie von 0,50 Euro an auf den nächsten vollen Euro-Betrag aufzurunden.",
    },
    Beleg {
        parameter: "Wohngeld-Neuentscheidung bei Einkommensanstieg",
        wert: "> 15 %",
        gesetz: "wogg",
        einheit: "§ 27",
        textstelle: "3. das Gesamteinkommen um mehr als 15 Prozent erhöht und dadurch das Wohngeld wegfällt oder sich verringert.",
    },
    Beleg {
        parameter: "Wohngeld-Mindestbetrag",
        wert: "10",
        gesetz: "wogg",
        einheit: "§ 21",
        textstelle: "1. wenn das Wohngeld weniger als 10 Euro monatlich betragen würde,",
    },
];

/// Statutarisch zitierte Quellen außerhalb des GII-Korpus.
pub struct ExterneQuelle {
    pub parameter: &'static str,
    pub wert: &'static str,
    pub rechtsgrundlage: &'static str,
    pub quelle: &'static str,
    pub sha256: Option<&'static str>,
}

pub const EXTERNE_QUELLEN: &[ExterneQuelle] = &[
    ExterneQuelle {
        parameter: "Durchschnittlicher Zusatzbeitragssatz 2026",
        wert: "2,9 % (Arbeitnehmeranteil 1,45 %)",
        rechtsgrundlage: "§ 242a Abs. 2 SGB V (Festlegung durch das BMG im Bundesanzeiger)",
        quelle: "BAnz AT 10.11.2025 B7; Annahme: Kasse erhebt genau den Durchschnittssatz",
        sha256: None,
    },
    ExterneQuelle {
        parameter: "Höchstbetrag Kinderzuschlag 2026",
        wert: "297 Euro je Kind (einschließlich Sofortzuschlag 25 Euro)",
        rechtsgrundlage: "§ 6a Abs. 2 BKGG (Existenzminimum laut Existenzminimumbericht, mindestens Vorjahresbetrag)",
        quelle: "Familienkasse/BMBFSFJ, Bekanntgabe Höchstbetrag 2026 (unverändert gegenüber 2025)",
        sha256: None,
    },
    ExterneQuelle {
        parameter: "Faktor F 2026",
        wert: "0,6619 (28 % / 42,3 %; Gesamtsozialversicherungsbeitragssatz 18,6 + 3,6 + 2,6 + 14,6 + 2,9)",
        rechtsgrundlage: "§ 20 Abs. 2a Satz 2 bis 5 SGB IV (Bekanntgabe durch das BMAS im Bundesanzeiger)",
        quelle: "BMAS-Bekanntmachung des Gesamtsozialversicherungsbeitragssatzes und des Faktors F für 2026 im Bundesanzeiger; Rust/Lean rechnen F aus den Sätzen nach und prüfen 0,6619",
        sha256: None,
    },
    ExterneQuelle {
        parameter: "Wohnkostenanteil der Eltern beim Kinderzuschlag (Tabelle)",
        wert: "Alleinstehende 77/63/53/46/40 %, Elternpaare 83/71/62/55/50 % bei 1 bis 5 Kindern",
        rechtsgrundlage: "DA-KiZ / § 6a Abs. 5 Satz 4 BKGG (Verhältnis des 12. Existenzminimumberichts, auf ganze Prozent gerundet; Haushalt A: 77 % von 740 € = 569,80 €)",
        quelle: "Familienkasse der BA, Durchführungsanweisung Kinderzuschlag (DA-KiZ) und Übersicht Wohnkostenanteil; Rust/Lean zeigen, dass die Tabelle das gerundete Verhältnis des 12. Berichts ist",
        sha256: None,
    },
    ExterneQuelle {
        parameter: "Wohnkosten laut 12. Existenzminimumbericht (2020)",
        wert: "Alleinstehende 3 552 + 660, Ehepaare 5 328 + 852, Kinder 1 068 + 180 Euro/Jahr",
        rechtsgrundlage: "§ 6a Abs. 5 Satz 4 BKGG (Aufteilung der Wohnkosten im Verhältnis des 12. Berichts; Herleitung der DA-KiZ-Tabelle)",
        quelle: "BT-Drs. 19/5400, Übersicht 4, https://dserver.bundestag.de/btd/19/054/1905400.pdf",
        sha256: Some("75147c0e288e45c84228f13243c3ae98e090041db3d3f75b7b8d0fba4fd4db39"),
    },
];

/// Formeln, die die GII-XML nur als Bild enthält: Datei neben der XML, SHA-256 prüft der Export.
#[derive(Debug)]
pub struct Formelbild {
    pub parameter: &'static str,
    pub gesetz: &'static str,
    pub einheit: &'static str,
    pub datei: &'static str,
    pub formel: &'static str,
}

pub const FORMELBILDER: &[Formelbild] = &[
    Formelbild {
        parameter: "BE Gesamtsozialversicherungsbeitrag (§ 20 Abs. 2a Satz 1 SGB IV)",
        gesetz: "sgb_4",
        einheit: "§ 20",
        datei: "bgbl1_2022_j1988_0010.jpg",
        formel: "BE = F × G + (2000/(2000 − G) − G/(2000 − G) × F) × (AE − G)",
    },
    Formelbild {
        parameter: "BE Arbeitnehmeranteil (§ 20 Abs. 2a Satz 6 SGB IV)",
        gesetz: "sgb_4",
        einheit: "§ 20",
        datei: "bgbl1_2022_j1988_0020.jpg",
        formel: "BE = 2000/(2000 − G) × (AE − G)",
    },
];
