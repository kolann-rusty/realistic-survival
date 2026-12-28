//! L'onglet « Route » du carnet (partie « voyage ») : ce que tient la maison, l'effet des repas, les haltes et le
//! bilan du printemps. Tout vient de l'état envoyé par le serveur (`jeu::voyage::vue_client`).

use mod_api::ClientHost;

use super::textes::{Bloc, Page, majuscule};
use crate::domaine::corps::CONFORT_PLAT_CHAUD;
use crate::domaine::jour::CielDuJour;
use crate::domaine::lieux::{DIRECTIONS, direction, distance};
use crate::domaine::retour::{jours_arrondis, jours_de_marche};
use crate::domaine::saisons::{Date, Saison};
use crate::domaine::voyage::{DUREE_REPAS, MINAGE_DES_QUATRE, Route, minutes_restantes};
use crate::jeu::etat::VueClient;
use crate::jeu::langue::Langue;
use crate::jeu::lieux::cle_du_lieu;

/// Haltes écrites sur la page, les dernières d'abord ; les autres se comptent.
const HALTES_ECRITES: usize = 5;
/// Le bilan ouvre la page tant de jours au printemps ; ensuite, il la ferme si la place reste.
const JOURS_DU_BILAN: u32 = 7;

/// Ce que la page doit savoir en plus de la route.
pub struct Moment {
    pub date: Date,
    /// Tic de jeu du monde.
    pub tic: i64,
    /// Minutes réelles de jour clair aujourd'hui.
    pub minutes_de_jour: f32,
}

pub fn page_du_client(host: &dyn ClientHost, v: &VueClient, day_time: i64, l: &Langue) -> Page {
    let (route, tic) = crate::jeu::voyage::vue_client();
    let date = crate::jeu::client::date_client(v, day_time);
    let minutes_de_jour = CielDuJour::du_jour(date.jour, &v.etat.reglage_jour()).duree() * 50.0 / 60.0;
    page(&route, &Moment { date, tic, minutes_de_jour }, l, &|cle| host.translate(cle))
}

pub fn page(r: &Route, m: &Moment, l: &Langue, lire: &dyn Fn(&str) -> Option<String>) -> Page {
    let mut page = Page::default();
    let entier = |v: f32| l.nombre(v.floor(), 0);
    let bilan: Vec<Bloc> = r
        .bilan
        .iter()
        .flat_map(|b| {
            let n = |v: u32| v.to_string();
            let a = l.remplir("route_bilan", &[&n(b.annee), &n(b.jours), &n(b.conjurees), &n(b.traversees), &n(b.betes)]);
            let v = b.vivres.map(|v| l.remplir("route_bilan_vivres", &[&n(v)]));
            [Some(a), v].into_iter().flatten().map(Bloc::Texte)
        })
        .collect();
    let bilan_neuf = m.date.saison == Saison::Printemps && m.date.jour_saison < JOURS_DU_BILAN;
    if bilan_neuf {
        page.blocs.extend(bilan.iter().cloned());
    }
    // La maison.
    match &r.releve {
        None => page.blocs.push(Bloc::Texte(l.texte("route_maison_inconnue"))),
        Some(releve) => {
            let a_present = releve.au_jour(m.date.jour);
            let bois = entier(a_present.bois);
            page.blocs.push(Bloc::Texte(match a_present.foin {
                Some(f) => l.remplir("route_maison", &[&entier(a_present.vivres), &entier(f), &bois]),
                None => l.remplir("route_maison_sans_betes", &[&entier(a_present.vivres), &bois]),
            }));
            let passes = m.date.jour - releve.jour;
            if passes == 1 {
                page.blocs.push(Bloc::Texte(l.texte("route_releve_hier")));
            } else if passes > 1 {
                page.blocs.push(Bloc::Texte(l.remplir("route_releve_le", &[&passes.to_string()])));
            }
            if passes > 0 && releve.bois >= 1.0 && a_present.bois < 1.0 {
                page.actions.push(l.texte("route_froid"));
            }
        }
    }
    // Les repas.
    let reste = |fin: i64| Some(minutes_restantes(fin, m.tic)).filter(|n| *n > 0).map(|n| n.to_string());
    let gain = l.nombre((MINAGE_DES_QUATRE * 100.0) as f32, 0);
    if let Some(n) = reste(r.repas.chaud_jusqua) {
        page.blocs.push(Bloc::Texte(l.remplir("route_plat_chaud", &[&l.nombre(CONFORT_PLAT_CHAUD, 0), &n])));
    }
    if let Some(n) = reste(r.repas.minage_jusqua) {
        page.blocs.push(Bloc::Texte(l.remplir("route_quatre", &[&gain, &n])));
    }
    // Les haltes, la dernière d'abord.
    if r.haltes.is_empty() {
        page.blocs.push(Bloc::Texte(l.texte("route_aucune_halte")));
    } else {
        page.blocs.push(Bloc::Texte(l.texte("route_haltes")));
        for h in r.haltes.iter().rev().take(HALTES_ECRITES) {
            let nom = lire(&cle_du_lieu(&h.biome, false)).unwrap_or_else(|| h.biome.clone());
            page.blocs.push(Bloc::Texte(match r.maison {
                Some(m0) => {
                    let dir = l.texte(&format!("cap_{}", DIRECTIONS[usize::from(direction(m0, h.pos).min(7))]));
                    let jours = jours_arrondis(jours_de_marche(distance(m0, h.pos), m.minutes_de_jour));
                    let chiffres = if jours == 0.25 { 2 } else { usize::from(jours.fract() != 0.0) };
                    let jours = l.nombre(jours, chiffres);
                    l.remplir("route_halte", &[&majuscule(&nom), &dir, &jours])
                }
                None => majuscule(&nom),
            }));
        }
        let autres = r.haltes.len().saturating_sub(HALTES_ECRITES);
        if autres > 0 {
            page.blocs.push(Bloc::Texte(l.remplir("route_haltes_autres", &[&autres.to_string()])));
        }
    }
    if !bilan_neuf {
        page.blocs.extend(bilan);
    }
    page.regles.push(Bloc::Texte(l.remplir("route_regle_quatre", &[&gain, &(DUREE_REPAS / 1_200).to_string()])));
    page
}

#[cfg(test)]
mod tests {
    use super::super::carnet::{LIGNE_L, disposer};
    use super::super::dessin::police;
    use super::super::places;
    use super::*;
    use crate::domaine::saisons::date;
    use crate::domaine::voyage::{BilanVu, Halte, Releve, Repas};
    use crate::jeu::langue::essais;

    fn textes(p: &Page) -> String {
        p.tous()
            .filter_map(|b| match b {
                Bloc::Texte(t) | Bloc::Action(t) => Some(t),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
            .replace('\u{a0}', " ")
    }

    fn route() -> Route {
        Route {
            maison: Some([0, 64, 0]),
            haltes: (1..=7).map(|k| Halte { pos: [k * 600, 64, k * -600], biome: "minecraft:taiga".into(), vue: 60 }).collect(),
            releve: Some(Releve { jour: 60, vivres: 14.9, foin: Some(9.2), bois: 6.0 }),
            repas: Repas { chaud_jusqua: 6_000, minage_jusqua: 0, jour: 60, groupes: 1 },
            bilan: Some(BilanVu { annee: 1, jours: 63, conjurees: 2, traversees: 3, betes: 1, vivres: Some(14) }),
            almanach: false,
        }
    }

    fn lire(cle: &str) -> Option<String> {
        (cle == "biome.minecraft.taiga").then(|| "Taïga".to_string())
    }

    #[test]
    fn la_page_dit_la_maison_les_haltes_et_le_bilan() {
        let l = essais::francais();
        let ce_jour = |j: i64| Moment { date: date(j, 0.5, 28), tic: 1_000, minutes_de_jour: 10.0 };
        let t = textes(&page(&route(), &ce_jour(60), &l, &lire));
        assert!(t.contains("vivres 14 jours, foin 9, bois 6"), "{t}");
        assert!(t.contains("+3 °C") && t.contains("5 min") && !t.contains("Relevé"), "{t}");
        assert!(t.contains("Taïga, nord-est : 2,5 j") && t.contains("2 autres"), "{t}");
        assert!(t.contains("63 jours") && t.find("63 jours") > t.find("Taïga"), "hors du printemps, le bilan ferme la page : {t}");
        // Quatre jours plus tard, au loin : le foin et le bois ont baissé, pas les vivres.
        let t = textes(&page(&route(), &ce_jour(64), &l, &lire));
        assert!(t.contains("vivres 14 jours, foin 5, bois 2") && t.contains("il y a 4 jours"), "{t}");
        let p = page(&route(), &ce_jour(70), &l, &lire);
        assert_eq!(p.actions.len(), 1, "plus de bois : la maison sera froide");
        // Au printemps, le bilan ouvre la page.
        let t = textes(&page(&route(), &ce_jour(112), &l, &lire));
        assert!(t.find("63 jours") < t.find("vivres"), "{t}");
        // Rien encore : la page dit quoi faire.
        let t = textes(&page(&Route::default(), &ce_jour(50), &l, &lire));
        assert!(t.contains("chez vous") && t.contains("tente"), "{t}");
    }

    #[test]
    fn la_page_tient_dans_le_carnet_dans_les_deux_langues() {
        for l in [essais::francais(), essais::anglais()] {
            for j in [70, 112] {
                let m = Moment { date: date(j, 0.5, 28), tic: 1_000, minutes_de_jour: 7.0 };
                let p = page(&route(), &m, &l, &lire);
                assert!(!textes(&p).contains("route"), "une clé brute : {}", textes(&p));
                let mesure = |t: &str, gras: bool| t.chars().count() as f32 * if gras { 6.5 } else { 5.5 };
                let traces = disposer(&p, 18.0, 140.0, &mesure);
                assert!(traces.iter().all(|t| t.bas() <= 141.0));
            }
            // Les nombres les plus longs, dans la police du jeu.
            let mut r = route();
            r.haltes.iter_mut().for_each(|h| h.pos = [-88_888, 64, 88_888]);
            r.releve = Some(Releve { jour: 1, vivres: 888.0, foin: Some(8_888.0), bois: 8_888.0 });
            r.bilan = Some(BilanVu { annee: 888, jours: 888, conjurees: 88, traversees: 88, betes: 888, vivres: Some(888) });
            let p = page(&r, &Moment { date: date(888, 0.5, 28), tic: 1_000, minutes_de_jour: 7.0 }, &l, &lire);
            for t in textes(&p).lines() {
                for ligne in places::couper(t, LIGNE_L, |s| police(s, false)) {
                    assert!(police(&ligne, false) <= LIGNE_L, "{ligne}");
                }
            }
        }
    }
}
