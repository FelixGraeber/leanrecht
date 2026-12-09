//! Haushaltsrechnung 2026 in exakter Ganzzahlarithmetik (Cent).
//!
//! 1:1-Spiegel von `lean/LeanRecht/Transfer.lean` (Abschnitt System2026, `rechne`): gleiche Rechenschritte,
//! gleiche Rundungen, abschneidende Subtraktion wie `Nat.sub`.

use crate::gesetz::{AnnahmeParameter, Gesetz, N, faktor_f, geringfuegigkeitsgrenze, rdiv, sub};

/// Haushaltsannahmen (keine Rechtsparameter).
#[derive(Clone, Debug)]
pub struct HaushaltsAnnahme {
    pub id: &'static str,
    pub name: &'static str,
    /// 1 = alleinstehend/alleinerziehend, 2 = Ehepaar (Alleinverdiener, zusammen veranlagt).
    pub erwachsene: N,
    /// Alter der Kinder in vollendeten Lebensjahren (alle unter 18, kein eigenes Einkommen).
    pub kinder_alter: Vec<N>,
    pub bruttokaltmiete: N,
    pub heizkosten: N,
    /// Mietenstufe 1 bis 7 (§ 12 WoGG).
    pub mietenstufe: N,
    /// Verdoppelte Freibeträge nach § 32 Abs. 6 S. 3 EStG (Alleinerziehende).
    pub freibetraege_verdoppelt: bool,
}

impl HaushaltsAnnahme {
    pub fn kinder(&self) -> N {
        self.kinder_alter.len() as N
    }
    pub fn alleinerziehend(&self) -> bool {
        self.erwachsene == 1 && self.kinder() > 0
    }
    pub fn mitglieder(&self) -> N {
        self.erwachsene + self.kinder()
    }
}

pub fn haushalte() -> Vec<HaushaltsAnnahme> {
    vec![
        HaushaltsAnnahme {
            id: "A",
            name: "Alleinerziehend, 1 Kind (4 Jahre)",
            erwachsene: 1,
            kinder_alter: vec![4],
            bruttokaltmiete: 65_000,
            heizkosten: 9_000,
            mietenstufe: 4,
            freibetraege_verdoppelt: true,
        },
        HaushaltsAnnahme {
            id: "B",
            name: "Ehepaar, Alleinverdiener, 2 Kinder (4 und 8 Jahre)",
            erwachsene: 2,
            kinder_alter: vec![4, 8],
            bruttokaltmiete: 85_000,
            heizkosten: 13_000,
            mietenstufe: 4,
            freibetraege_verdoppelt: false,
        },
        HaushaltsAnnahme {
            id: "C",
            name: "Alleinstehend, kinderlos (30 Jahre)",
            erwachsene: 1,
            kinder_alter: vec![],
            bruttokaltmiete: 48_000,
            heizkosten: 7_000,
            mietenstufe: 4,
            freibetraege_verdoppelt: false,
        },
    ]
}

// ---------------------------------------------------------------------------------------------
// Einkommensteuer (§ 32a EStG), Euro

/// Tarifliche Einkommensteuer 2026 nach § 32a Abs. 1 EStG für ein zvE in vollen Euro.
pub fn est_tarif(g: &Gesetz, x: N) -> N {
    if x <= g.gfb {
        0
    } else if x <= g.zone2_bis {
        let y = x - g.gfb;
        (g.z2_quad * y + g.z2_lin) * y / 10_000_000_000
    } else if x <= g.zone3_bis {
        let z = x - g.zone2_bis;
        ((g.z3_quad * z + g.z3_lin) * z + g.z3_konst) / 10_000_000_000
    } else if x <= g.zone4_bis {
        (g.z4_satz * x - g.z4_abzug) / 100
    } else {
        (g.z5_satz * x - g.z5_abzug) / 100
    }
}

/// § 32a Abs. 5 EStG: Splitting.
pub fn est_splitting(g: &Gesetz, x: N) -> N {
    2 * est_tarif(g, x / 2)
}

// ---------------------------------------------------------------------------------------------
// Sozialversicherung (Arbeitnehmeranteile), Cent

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sv {
    pub kv: N,
    pub pv: N,
    pub rv: N,
    pub av: N,
}

impl Sv {
    pub fn summe(&self) -> N {
        self.kv + self.pv + self.rv + self.av
    }
}

/// Beitragszuschlag für Kinderlose (Basispunkte), § 55 Abs. 3 Satz 1 SGB XI.
pub fn pv_zuschlag(g: &Gesetz, h: &HaushaltsAnnahme) -> N {
    if h.kinder() == 0 {
        g.pv_zuschlag_kinderlos
    } else {
        0
    }
}

/// Beitragsabschläge ab dem zweiten bis zum fünften Kind (Basispunkte), § 55 Abs. 3 Satz 4 SGB XI.
pub fn pv_abschlag(g: &Gesetz, h: &HaushaltsAnnahme) -> N {
    g.pv_abschlag_je_kind * sub(h.kinder().min(5), 1)
}

/// PV-Arbeitnehmersatz in Basispunkten nach § 55 Abs. 3 SGB XI und § 58 Abs. 1 SGB XI.
pub fn pv_satz_an(g: &Gesetz, h: &HaushaltsAnnahme) -> N {
    g.pv_satz / 2 + pv_zuschlag(g, h) - pv_abschlag(g, h)
}

/// KV-Arbeitnehmersatz: halber allgemeiner Satz + halber Zusatzbeitrag (Basispunkte).
pub fn kv_satz_an(g: &Gesetz, a: &AnnahmeParameter) -> N {
    (g.kv_satz + a.zusatzbeitrag) / 2
}

pub fn beitrag(basis: N, satz: N) -> N {
    rdiv(basis * satz, 10_000)
}

/// § 20 Abs. 2a Satz 6 SGB IV: BE = 2000/(2000 − G) · (AE − G), Cent (§ 123 SGB VI: zwei Stellen).
pub fn be_satz6(g: &Gesetz, ae: N) -> N {
    let gg = geringfuegigkeitsgrenze(g);
    let o = g.uebergang_obergrenze;
    rdiv(o * sub(ae, gg), o - gg)
}

/// § 20 Abs. 2a Satz 1 SGB IV: BE = F·G + (2000/(2000 − G) − G/(2000 − G)·F)·(AE − G), Cent;
/// F in 1/10 000, exakt als ein Bruch gerechnet und erst am Ende auf Cent gerundet.
pub fn be_satz1(g: &Gesetz, a: &AnnahmeParameter, ae: N) -> N {
    let gg = geringfuegigkeitsgrenze(g);
    let o = g.uebergang_obergrenze;
    let f = faktor_f(g, a);
    rdiv(
        f * gg * (o - gg) + (o * 10_000 - gg * f) * sub(ae, gg),
        10_000 * (o - gg),
    )
}

/// Arbeitnehmeranteile für ein monatliches Arbeitsentgelt `ae` (Cent).
pub fn sv_beitraege(g: &Gesetz, a: &AnnahmeParameter, h: &HaushaltsAnnahme, ae: N) -> Sv {
    let gg = geringfuegigkeitsgrenze(g);
    if ae == 0 {
        Sv::default()
    } else if ae <= gg {
        // Minijob: § 163 Abs. 8, § 168 Abs. 1 Nr. 1b SGB VI; keine KV/PV/AV-Arbeitnehmerbeiträge.
        let gesamt = beitrag(ae.max(g.minijob_rv_mindest), g.rv_satz);
        let ag = beitrag(ae, g.minijob_ag_rv_satz);
        Sv {
            rv: sub(gesamt, ag),
            ..Sv::default()
        }
    } else if ae <= g.uebergang_obergrenze {
        // Übergangsbereich, § 2 Abs. 2 BVV: halbe Sätze auf die BE nach § 20 Abs. 2a Satz 6 SGB IV
        // (Satz 3), der Kinderlosenzuschlag allein auf die höhere BE nach Satz 1 (Satz 6), die
        // Kinderabschläge auf die BE nach Satz 6 (Satz 7); jeder Anteil einzeln gerundet.
        let be6 = be_satz6(g, ae);
        let be1 = be_satz1(g, a, ae);
        Sv {
            kv: beitrag(be6, kv_satz_an(g, a)),
            pv: beitrag(be6, g.pv_satz / 2) + beitrag(be1, pv_zuschlag(g, h))
                - beitrag(be6, pv_abschlag(g, h)),
            rv: beitrag(be6, g.rv_satz / 2),
            av: beitrag(be6, g.av_satz / 2),
        }
    } else {
        let kvb = ae.min(g.bbg_kv_monat);
        let rvb = ae.min(g.bbg_rv_monat);
        Sv {
            kv: beitrag(kvb, kv_satz_an(g, a)),
            pv: beitrag(kvb, pv_satz_an(g, h)),
            rv: beitrag(rvb, g.rv_satz / 2),
            av: beitrag(rvb, g.av_satz / 2),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Steuern (Jahresbetrachtung), Ergebnis monatlich in Cent

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Steuer {
    pub zve_ohne_kfb: N,
    pub est_ohne_kfb: N,
    pub est_mit_kfb: N,
    pub freibetraege_guenstiger: bool,
    /// Festzusetzende Einkommensteuer (Euro/Jahr).
    pub est: N,
    /// Solidaritätszuschlag (Cent/Jahr).
    pub soli: N,
    /// Monatliche Steuerlast (Cent), ein Zwölftel abgerundet.
    pub monat: N,
}

pub fn steuer(g: &Gesetz, h: &HaushaltsAnnahme, ae: N, sv: &Sv) -> Steuer {
    let zus = h.erwachsene == 2;
    // Einheit: 1/10 000 Euro
    let einnahmen = 12 * ae * 100;
    let einkuenfte = sub(einnahmen, (g.an_pauschbetrag * 10_000).min(einnahmen));
    let vorsorge_rv = 12 * sv.rv * 100;
    let basis = 12 * (sv.kv * (100 - g.kv_krankengeld_abschlag_prozent) + sv.pv * 100);
    let sonstige = 12 * sv.av * 100;
    let hoechst = g.vorsorge_hoechst_an * 10_000 * h.erwachsene;
    let vorsorge_kvpv = if basis >= hoechst {
        basis
    } else {
        (basis + sonstige).min(hoechst)
    };
    let pausch = g.sonderausgaben_pausch * 10_000 * h.erwachsene;
    let entlastung = if h.alleinerziehend() {
        (g.entlastungsbetrag_ae + g.entlastungsbetrag_weiteres_kind * sub(h.kinder(), 1)) * 10_000
    } else {
        0
    };
    let zve_ohne = sub(
        sub(sub(sub(einkuenfte, vorsorge_rv), vorsorge_kvpv), pausch),
        entlastung,
    ) / 10_000;
    let fb_je_kind = if zus || h.freibetraege_verdoppelt {
        2 * (g.kinderfreibetrag + g.bea_freibetrag)
    } else {
        g.kinderfreibetrag + g.bea_freibetrag
    };
    let zve_mit = sub(zve_ohne, fb_je_kind * h.kinder());
    let tarif = |x: N| {
        if zus {
            est_splitting(g, x)
        } else {
            est_tarif(g, x)
        }
    };
    let est_ohne = tarif(zve_ohne);
    let est_mit = tarif(zve_mit);
    let kg_jahr = 12 * g.kindergeld * h.kinder();
    let guenstiger = sub(est_ohne, est_mit) > kg_jahr;
    let est = if guenstiger {
        est_mit + kg_jahr
    } else {
        est_ohne
    };
    let freigrenze = if zus {
        g.soli_freigrenze_zusammen
    } else {
        g.soli_freigrenze_einzel
    };
    let soli = if est_mit <= freigrenze {
        0
    } else {
        (est_mit * g.soli_satz_promille * 100 / 1_000)
            .min((est_mit - freigrenze) * g.soli_milderung_promille * 100 / 1_000)
    };
    let monat = (est * 100 + soli) / 12;
    Steuer {
        zve_ohne_kfb: zve_ohne,
        est_ohne_kfb: est_ohne,
        est_mit_kfb: est_mit,
        freibetraege_guenstiger: guenstiger,
        est,
        soli,
        monat,
    }
}

// ---------------------------------------------------------------------------------------------
// SGB II (Grundsicherungsgeld)

/// Regelbedarf eines Kindes nach § 23 Nr. 1 SGB II.
pub fn regelbedarf_kind(g: &Gesetz, alter: N) -> N {
    let r = &g.regelbedarfsstufe;
    if alter < 6 {
        r[5]
    } else if alter < 14 {
        r[4]
    } else {
        r[3]
    }
}

/// Mehrbedarf für Alleinerziehende in Prozent der Regelbedarfsstufe 1 (§ 21 Abs. 3 SGB II).
pub fn mehrbedarf_prozent(g: &Gesetz, h: &HaushaltsAnnahme) -> N {
    if !h.alleinerziehend() {
        return 0;
    }
    let unter7 = h.kinder_alter.iter().filter(|a| **a < 7).count() as N;
    let unter16 = h.kinder_alter.iter().filter(|a| **a < 16).count() as N;
    let nr1 = if unter7 >= 1 || unter16 == 2 || unter16 == 3 {
        g.mehrbedarf_ae_36
    } else {
        0
    };
    let nr2 = (g.mehrbedarf_ae_je_kind * h.kinder()).min(g.mehrbedarf_ae_max);
    nr1.max(nr2)
}

pub fn regelbedarf_eltern(g: &Gesetz, h: &HaushaltsAnnahme) -> N {
    let r = &g.regelbedarfsstufe;
    if h.erwachsene == 2 { 2 * r[1] } else { r[0] }
}

pub fn mehrbedarf(g: &Gesetz, h: &HaushaltsAnnahme) -> N {
    g.regelbedarfsstufe[0] * mehrbedarf_prozent(g, h) / 100
}

pub fn kdu(h: &HaushaltsAnnahme) -> N {
    h.bruttokaltmiete + h.heizkosten
}

pub fn bedarf(g: &Gesetz, h: &HaushaltsAnnahme) -> N {
    regelbedarf_eltern(g, h)
        + mehrbedarf(g, h)
        + h.kinder_alter
            .iter()
            .map(|a| regelbedarf_kind(g, *a))
            .sum::<N>()
        + kdu(h)
}

/// § 11b Abs. 2 und 3 SGB II: Grundabsetzbetrag plus Erwerbstätigenfreibetrag (Cent).
pub fn absetzbetraege(g: &Gesetz, h: &HaushaltsAnnahme, ae: N) -> N {
    let obergrenze = if h.kinder() > 0 {
        g.fb_stufe3_bis_mit_kind
    } else {
        g.fb_stufe3_bis
    };
    let abs2 = ae.min(g.grundabsetzbetrag);
    let s1 = sub(ae.min(g.fb_stufe1_bis), g.grundabsetzbetrag);
    let s2 = sub(ae.min(g.fb_stufe2_bis), g.fb_stufe1_bis);
    let s3 = sub(ae.min(obergrenze), g.fb_stufe2_bis);
    abs2 + rdiv(20 * s1 + 30 * s2 + 10 * s3, 100)
}

// ---------------------------------------------------------------------------------------------
// Wohngeld (WoGG)

pub fn wogg_tabelle(tab: &[N; 5], mehr: N, n: N) -> N {
    if n <= 5 {
        tab[(n - 1) as usize]
    } else {
        tab[4] + mehr * (n - 5)
    }
}

/// Zu berücksichtigende Miete M (§ 11, § 12 WoGG), Cent.
pub fn wogg_miete(g: &Gesetz, h: &HaushaltsAnnahme) -> N {
    let n = h.mitglieder();
    let s = (h.mietenstufe - 1) as usize;
    let hoechst = if n <= 5 {
        g.wogg_hoechst[(n - 1) as usize][s]
    } else {
        g.wogg_hoechst[4][s] + g.wogg_hoechst_mehr[s] * (n - 5)
    };
    let klima = wogg_tabelle(&g.wogg_klima, g.wogg_klima_mehr, n);
    let heiz = wogg_tabelle(&g.wogg_heiz, g.wogg_heiz_mehr, n);
    h.bruttokaltmiete.min(hoechst + klima) + heiz
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wohngeld {
    pub abzug_prozent: N,
    /// Monatliches Gesamteinkommen Y · 10^10 (Euro).
    pub y: N,
    /// Ungerundetes Wohngeld z4 · 10^10 (Euro).
    pub z4: N,
    /// Gerundetes Wohngeld in Euro, vor § 21 Nr. 1 WoGG.
    pub gerundet: N,
    /// Auszuzahlendes Wohngeld (Cent).
    pub betrag: N,
}

pub fn wohngeld(g: &Gesetz, h: &HaushaltsAnnahme, ae: N, sv: &Sv, st: &Steuer) -> Wohngeld {
    let n = h.mitglieder();
    let i = (n.min(5) - 1) as usize;
    let jahr = sub(12 * ae, g.an_pauschbetrag * 100);
    let abzug =
        g.wogg_abzug_prozent * ((st.est > 0) as N + (sv.kv + sv.pv > 0) as N + (sv.rv > 0) as N);
    let fb = if h.alleinerziehend() {
        g.wogg_fb_alleinerziehend
    } else {
        0
    };
    let netto = sub(jahr * (100 - abzug), 100 * fb);
    let y = rdiv(netto * 1_000_000, 12).max(g.wogg_y_min[i] * 100_000_000);
    let m = (wogg_miete(g, h) * 100_000_000).max(g.wogg_m_min[i] * 100_000_000);
    let e10: N = 10_000_000_000;
    let z1 = rdiv(g.wogg_a[i] * e10 + g.wogg_b[i] * m + g.wogg_c[i] * y, e10);
    let z2 = rdiv(z1 * y, e10);
    let z3 = sub(m, z2);
    let z4 = rdiv(115 * z3, 100);
    let gerundet = rdiv(z4, e10);
    let betrag = if gerundet < g.wogg_mindestbetrag / 100 {
        0
    } else {
        gerundet * 100
    };
    Wohngeld {
        abzug_prozent: abzug,
        y,
        z4,
        gerundet,
        betrag,
    }
}

// ---------------------------------------------------------------------------------------------
// Kinderzuschlag (§ 6a BKGG)

/// Wohnkostenanteil der Eltern in Prozent (DA-KiZ-Tabelle zu § 6a Abs. 5 Satz 4 BKGG).
pub fn kiz_wohnanteil_prozent(a: &AnnahmeParameter, h: &HaushaltsAnnahme) -> N {
    let tab = if h.erwachsene == 2 {
        &a.kiz_wohnanteil_prozent_paar
    } else {
        &a.kiz_wohnanteil_prozent_alleinstehend
    };
    if h.kinder() == 0 {
        100
    } else {
        tab[(h.kinder().min(5) - 1) as usize]
    }
}

/// Wohnkostenanteil der Eltern (Cent) nach § 6a Abs. 5 Satz 4 BKGG mit dem Prozentsatz der DA-KiZ.
pub fn kiz_wohnanteil_eltern(a: &AnnahmeParameter, h: &HaushaltsAnnahme) -> N {
    rdiv(kdu(h) * kiz_wohnanteil_prozent(a, h), 100)
}

/// Verhältnis des 12. Existenzminimumberichts in ganzen Prozent (Herleitung der DA-KiZ-Tabelle).
pub fn emb12_wohnanteil_prozent(a: &AnnahmeParameter, erwachsene: N, kinder: N) -> N {
    let e = if erwachsene == 2 {
        a.emb12_wohnkosten_ehepaar
    } else {
        a.emb12_wohnkosten_alleinstehend
    };
    rdiv(100 * e, e + a.emb12_wohnkosten_kind * kinder)
}

pub fn kiz_elternbedarf(g: &Gesetz, a: &AnnahmeParameter, h: &HaushaltsAnnahme) -> N {
    regelbedarf_eltern(g, h) + mehrbedarf(g, h) + kiz_wohnanteil_eltern(a, h)
}

pub fn kinderzuschlag(
    g: &Gesetz,
    a: &AnnahmeParameter,
    h: &HaushaltsAnnahme,
    ae: N,
    elterneinkommen: N,
) -> N {
    let n = h.kinder();
    let mindest = if h.alleinerziehend() {
        g.kiz_mindest_ae
    } else {
        g.kiz_mindest_paar
    };
    if n == 0 || ae < mindest {
        return 0;
    }
    let ueber = sub(elterneinkommen, kiz_elternbedarf(g, a, h));
    let roh = sub(
        n * a.kiz_hoechstbetrag,
        rdiv(g.kiz_minderung_prozent * ueber, 100),
    );
    // § 11 Abs. 2 BKGG: auszuzahlender Betrag auf volle Euro, unter 50 Cent ab-, sonst aufrunden.
    rdiv(roh, 100) * 100
}

// ---------------------------------------------------------------------------------------------
// Gesamtrechnung

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Regime {
    /// Grundsicherungsgeld nach SGB II (Wohngeld und Kinderzuschlag ausgeschlossen).
    Grundsicherung,
    /// Vorrangige Leistungen (§ 12a SGB II): Wohngeld und/oder Kinderzuschlag oder gar nichts.
    Vorrang,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ergebnis {
    pub brutto: N,
    pub sv: Sv,
    pub steuer: Steuer,
    pub absetzbetraege: N,
    /// Bereinigtes Einkommen der Bedarfsgemeinschaft nach §§ 11–11b SGB II (inkl. Kindergeld).
    pub einkommen_sgb2: N,
    pub bedarf: N,
    pub kindergeld: N,
    pub wohngeld_berechnet: Wohngeld,
    pub kiz_berechnet: N,
    pub regime: Regime,
    pub grundsicherungsgeld: N,
    pub sofortzuschlag: N,
    pub wohngeld: N,
    pub kinderzuschlag: N,
    pub netto: N,
}

pub fn rechne(g: &Gesetz, a: &AnnahmeParameter, h: &HaushaltsAnnahme, ae: N) -> Ergebnis {
    let sv = sv_beitraege(g, a, h, ae);
    let st = steuer(g, h, ae, &sv);
    let erwerbsnetto = sub(sub(ae, sv.summe()), st.monat);
    let abs = absetzbetraege(g, h, ae);
    let elterneinkommen = sub(erwerbsnetto, abs);
    let kg = g.kindergeld * 100 * h.kinder();
    let ek = elterneinkommen + kg;
    let bedarf = bedarf(g, h);
    let wg = wohngeld(g, h, ae, &sv, &st);
    let kiz = kinderzuschlag(g, a, h, ae, elterneinkommen);
    let (regime, gsg, sofort, wg_b, kiz_b) = if ek + kiz + wg.betrag >= bedarf {
        (Regime::Vorrang, 0, 0, wg.betrag, kiz)
    } else {
        let sofort = g.sofortzuschlag * h.kinder();
        (Regime::Grundsicherung, bedarf - ek, sofort, 0, 0)
    };
    // Netto ohne Zwischenabschneiden: Beim Minijob unter 28,30 € übersteigt der RV-Mindestbeitrag
    // (§ 163 Abs. 8 SGB VI) das Entgelt; das negative Erwerbsnetto mindert das Haushaltsnetto,
    // während das SGB-II-Einkommen bei 0 endet.
    let netto = sub(
        sub(ae + kg + gsg + sofort + wg_b + kiz_b, sv.summe()),
        st.monat,
    );
    Ergebnis {
        brutto: ae,
        sv,
        steuer: st,
        absetzbetraege: abs,
        einkommen_sgb2: ek,
        bedarf,
        kindergeld: kg,
        wohngeld_berechnet: wg,
        kiz_berechnet: kiz,
        regime,
        grundsicherungsgeld: gsg,
        sofortzuschlag: sofort,
        wohngeld: wg_b,
        kinderzuschlag: kiz_b,
        netto,
    }
}

pub fn netto(g: &Gesetz, a: &AnnahmeParameter, h: &HaushaltsAnnahme, ae: N) -> N {
    rechne(g, a, h, ae).netto
}

/// Gegenprobe: § 21 Nr. 1 WoGG abgeschaltet (Mindestbetrag 0).
pub fn ohne_wogg_mindestbetrag(g: &Gesetz) -> Gesetz {
    Gesetz {
        wogg_mindestbetrag: 0,
        ..g.clone()
    }
}

/// Gegenprobe: § 72 SGB II abgeschaltet (Sofortzuschlag 0).
pub fn ohne_sofortzuschlag(g: &Gesetz) -> Gesetz {
    Gesetz {
        sofortzuschlag: 0,
        ..g.clone()
    }
}
