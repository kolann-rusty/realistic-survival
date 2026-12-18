# Compte rendu : corrections du HUD et du carnet de survie (trois revues adverses)

Copie de travail : `atelier\rs-hud2\` (départ : `atelier\src-hud2-origine\`, non touché). Rien n'a été
écrit dans `mod\`. Ni jeu lancé, ni installation, ni Git, ni `cargo fmt` sur la caisse.

Diff complet de `src` : `atelier\rs-hud2\hud2.diff` (`diff -ru atelier\src-hud2-origine atelier\rs-hud2\src`).
Aucun fichier nouveau. Les fins de ligne de chaque fichier sont celles de l'origine (LF ou CRLF selon le
fichier).

## Résultats

- `cargo test --lib --target-dir target` : **229 réussis**, 0 échec, 4 ignorés (210 réussis au départ :
  19 tests ajoutés).
- `cargo clippy --all-targets --target-dir target` : aucun avertissement.
- Le chemin du SDK dans `Cargo.toml` a fonctionné tel quel (`.horizon/sdk/api/crates/horizon-mod-api`).

## Constats

| N° | Suite | Où |
|---|---|---|
| 1 | Corrigé. Largeurs maximales de la maquette (122, 140, 112, 136), lignes coupées par `places::couper` (en gras si le ton n'est pas normal, `Ton::gras`), cartes ramenées dans l'écran puis montées au-dessus de celles qu'elles touchent. Tests à 320, 426, 480, 640 px : dans l'écran, aucun recouvrement, rien ne bouge à 640, la soif monte au-dessus de la température à 320. | `places::{CARTE_*_L, ranger_cartes, se_touchent, borne_x}`, `elements::{mettre_carte, carte, CarteMise}`, `hud::dessiner` ; tests `les_cartes_tiennent_dans_l_ecran_sans_se_couvrir`, `une_carte_ne_depasse_pas_sa_largeur` |
| 2 | Corrigé. Une page est `Page { blocs, regles, actions }` ; `carnet::disposer` pose l'état, les règles, puis les actions, et retire les règles générales depuis la fin, puis l'état, tant que tout ne tient pas : les actions restent toujours. Les notes grises du bas cèdent aussi leur place aux actions (`notes_gardees`). Les pages disent le remède (`Avertissement::remede`), la carte et la barre d'action le texte entier, sinon trois carences ne tenaient pas sur la page Nutrition. Test : quatre pages « tout va mal », aucune ligne sous le bas, toutes les flèches présentes. | `textes::Page`, `carnet::{disposer, Trace, notes_gardees, hauteur_actions, dessiner_page}` ; test `aucun_bloc_ne_sort_de_la_page` |
| 3 | Corrigé. En-tête Corps : chiffre en gras, « · état » en normal ; si l'état ne tient pas sur la ligne, il passe en première ligne de la page. La fièvre est une ligne à part (premier bloc). | `textes::entete_corps`, `textes::page_corps`, `carnet::dessiner_page` |
| 4 | Corrigé. `serveur::Avertissement` (enum `repr(u8)`, codes inchangés 1 à 6, 8 à 11 ; la fièvre prend le 7 libre) ; `conseil_corps`, `conseil_eau`, `conseils_nutrition` (une action par groupe en manque) ; `avertissement` garde la priorité globale en les appelant (`PRIORITE`). Les textes sont écrits une fois (`Avertissement::parties`). Les codes `u8` recopiés du HUD sont supprimés. Test frissons + soif 5 + protéines 10 % : chaque page garde son action, la barre dit la soif. | `serveur::{Avertissement, conseil_corps, conseil_eau, conseils_nutrition, avertissement, avertir}` ; tests `chaque_domaine_garde_son_conseil_et_la_barre_dit_le_plus_grave`, `chaque_page_garde_son_action_quand_un_autre_domaine_est_plus_grave` |
| 5 | Corrigé à la source, avec une réserve : **les œufs ne se mangent pas** dans le jeu (`minecraft:egg` n'a pas d'apport dans `nutrition::apport`), le remède des protéines devient « Mangez viande ou poisson. ». Glucides (pain, pommes de terre) et graisses (viande, poisson, laitage = seau de lait) vérifiés contre `nutrition::apport`. Les autres conseils sont aussi passés à l'impératif (coup de chaleur, hypothermie, fièvre, trop chaud). Frissons : « Vous frissonnez. Abritez-vous, séchez-vous ou approchez d'un feu. » (point au lieu de deux-points, pour séparer constat et remède). | `serveur::Avertissement::parties` ; test `les_remedes_nourrissent_le_groupe_qui_manque` |
| 6 | Corrigé. Toute pression (tout bouton) sur le bouton, les onglets ou la page est arrêtée, seul le gauche agit ; le bouton est retenu (`PRESSES`) et son relâchement arrêté par le nouveau hook `screen_mouse_button_released_pre`. | `carnet::{presse, relache}`, `lib.rs` ; test `le_relachement_suit_la_pression_arretee` |
| 7 | Corrigé. `slot_boxes` lu une fois par image dans `fond` (`CASES_VISIBLES`) ; sans cases (livre étroit sur la fenêtre), ni bouton, ni clic, ni infobulle. | `carnet::{fond, premier_plan, presse}` |
| 8 | Corrigé. Sans `pret` ou sans aucun onglet actif : ni bouton, ni place, ni effets touchés, ni inventaire assombri, ni infobulle d'aliment. Onglets montrés : ceux des modules actifs (Corps : température ; Eau : hydratation ; Nutrition ; Saison : saisons ou météo), aux places du bord dans cet ordre. | `textes::Onglet::{actif, actifs}`, `carnet::{disponible, actif, place, effets, exclusions, infobulle}` ; tests `les_onglets_suivent_les_modules`, `un_clic_ouvre_change_d_onglet_ou_laisse_passer` |
| 9 | Corrigé. `LIVRE_CE_CADRE.swap(false)` (et la marque des effets) sur tout écran, avant le test `inventaire`. | `carnet::fin_d_image` |
| 10 | Corrigé. Exige aussi l'absence de titre, la taille 176 × 166 et 46 cases (`InventoryMenu`). **À vérifier en jeu** : le SDK compte « les cases du menu » ; 46 est le compte vanilla de l'inventaire du joueur. | `carnet::{est_inventaire, CASES_INVENTAIRE}` ; test `seul_l_inventaire_du_joueur_est_reconnu` |
| 11 | Corrigé. HUD : abscisses du panneau de température et de la nutrition bornées à l'écran (`places::borne_x`), cartes aussi (n° 1). Carnet : `tient(gw)` (fenêtre décalée et onglets entre les deux bords, soit 374 px au moins) ; sinon pas de place, carnet fermé, bouton grisé avec une infobulle qui dit pourquoi. La largeur vient de `draw.size()` (HUD et fond d'écran). | `places::borne_x`, `hud::dessiner`, `carnet::{tient, retenir_largeur, refus_du_bouton}` ; test `le_carnet_ne_s_ouvre_que_s_il_tient` |
| 12 | Corrigé. `places::tige` rend une `Marque` : 30 % gardé pour les groupes qui ont un effet (« ! ») ; végétaux : tige creuse sans « ! ». Carte : « ! Protéines 26 % : bientôt en manque », « ! Graisses 12 % : en manque », « Végétaux 26 % : pas de cœur doré ». Page : « ! dès 30 % : mangez avant 20 %. ». Le domaine dit quels groupes ont un effet (`nutrition::EFFET_DU_MANQUE`). | `places::{tige, Marque}`, `textes::{ligne_nutrition, page_nutrition}`, `elements::nutrition`, `domaine::nutrition` ; tests `la_tige_se_creuse_sous_trente_et_alerte_si_le_manque_a_un_effet`, `la_carte_nutrition_previent_avant_le_manque` |
| 13 | Corrigé. Au calme : « Ressenti 18 °C · air 14 °C » (« dehors » à l'abri) et six seuils lus dans les réglages (frissons au seuil effectif, hypothermie, perte de vie, chaud « vous avez soif plus vite », plus de course, perte de vie). Effet de l'état en cours sur une ligne. L'état chaud augmente bien la soif (`hydratation::multiplicateur`, constante `SOIF_CORPS_CHAUD`, vérifié dans le test). | `textes::{page_corps, effet_du_corps}` ; test `la_page_corps_n_est_pas_vide_au_calme` |
| 14 | Corrigé. « Corps 34,8 °C · hypothermie, en baisse ». | `textes::carte_temperature` ; test `la_carte_temperature_dit_le_lieu_et_l_etat` |
| 15 | Corrigé. Minutes = secondes par point / facteur de difficulté, « … au repos, plus vite à l'effort, au chaud ou malade. » (une décimale si besoin : 2,1 min en exigeante). | `hydratation::secondes_par_point_au_repos`, `textes::{minutes_par_point, page_eau}` ; test `la_page_eau_suit_les_reglages_la_difficulte_et_la_maladie` |
| 16 | Corrigé. Flèche : apparaît à 0,05, disparaît sous 0,02, reste au moins 3 s ; un saut de plus de 1 °C vide le suivi. L'abri n'est une cause que si l'intérieur s'écarte d'au moins 3 °C de l'air (`ECART_ABRI`). | `places::{Suivi, abri_compte, causes}` ; tests `la_fleche_a_une_hysteresis`, `un_saut_vide_le_suivi`, `l_abri_ne_compte_que_s_il_change_l_air` |
| 17 | Corrigé. Infobulles : bouton « Carnet de survie » ou « Fermez le livre de recettes pour ouvrir le carnet » (grisé), chaque onglet son titre. Note grise en bas de page « En jeu, tenez H : le détail sur l'écran », avec la touche réelle (`mod_key`) ; une touche composée est nommée par le jeu (`Text::translate`). Glyphes des onglets à l'échelle 2 (le creux de 15 px a disparu de l'onglet : un glyphe de 18 px n'y tenait pas). | `carnet::{premier_plan, lignes_notes, nom_simple, onglet_jeu}`, `dessin::{sprite_echelle, glyphe_centre_echelle}` |
| 18 | Corrigé. Carnet ouvert : les effets sont poussés à droite des onglets (`horizontal_offset` + 176, compacts sous 120 px) s'il reste au moins 32 px, sinon pas dessinés et la page dit « Effets en cours : fermez le carnet pour les voir. ». | `carnet::effets`, `lib.rs` |
| 19 | Corrigé, point par point : aiguille de l'en-tête sur fond ardoise ; zone saine au seuil effectif (`corps::seuil_frissons`, `EtatJoueur::graisses_basses`) ; ciel cohérent (`places::CielVu` : « nuit claire », « neige » en climat froid, glyphe et nom ensemble) ; ni ciel ni vent dans le Nether, l'End ou sous terre (médaillon, ses lignes, carte, page) ; « Dernier jour de l'hiver » / « Dernier jour » ; `couper` recolle « : », « % », « °C », « km/h » (et « ! ») au mot d'avant ; « la faim vient 30 % plus vite », « Sous 35 °C : hypothermie, … », « À 3 ou moins : lenteur. » ; « 9 sur 20 » partout (carte, page, `/survie`) ; gouttes vides à contour braise à 0 (`GOUTTE_VIDE_ZERO`) ; libellé « Détail de la survie (maintenir) » (`assets/.../fr_fr.json`) ; nuit = `climat::de_jour` sur l'heure apparente (`client::heure_dessinee`) ; gouttes au-dessus des rangées de cœurs d'une monture vivante (`vehicle` + `max_health`, règle vanilla, **à vérifier en jeu**). | `places`, `textes`, `elements`, `carnet`, `hud::ciel_du_moment` ; tests `le_ciel_dit_ce_qu_il_montre`, `sans_ciel_ni_ciel_ni_vent`, `la_saison_compte_les_jours_restants`, `les_signes_restent_colles_au_mot`, `sous_l_eau_les_gouttes_montent_au_dessus_des_bulles`, `l_eau_s_ecrit_sur_20_partout` |
| 20 | Corrigé. Une seule `client::date_client` publique (HUD, carnet, ambiance) ; `Cause::glyphe()` ; `elements::thermique` appelle `places::calme` ; `hydratation::points` (remplace `places::points_soif`) utilisé par `/survie` (même arrondi) ; constantes du domaine `cultures::{PROTECTION_PAILLAGE, PROTECTION_VOILE, CHANCE_RECUL}`, `nutrition::{PERTE_REPETITION, SEUIL_CARENCE, SEUIL_BIEN_NOURRI}`, `corps::FAIM_AU_FROID` (aussi utilisé par `tick_joueur`), `hydratation::{SEUIL_LENTEUR, SOIF_CORPS_CHAUD}` ; textes formatés depuis elles et reliés par `les_seuils_ecrits_suivent_le_code` ; `nutrition::apport_effectif`, utilisé par `manger` et par l'infobulle (répétitions comprises). | voir colonne ; test `l_apport_effectif_compte_les_repetitions` |
| 21 | Corrigé. Client : `get_existing` (plus de défaut posé), et un compound d'une version plus récente (`etat::format_joueur_inconnu`) laisse `pret = false` jusqu'à la déconnexion. `client::ciel` sans débordement (`div_euclid`, `saturating_*`, ticks bornés à 23 999). `anneau` en `LazyLock` ; bandes des glyphes calculées une fois (`dessin::bandes_retenues`) ; rectangles d'un glyphe, de la jauge et de l'anneau en un seul `gui_paint` (repli `fill` un à un) ; `slot_boxes` une fois par image ; `refresh_biome_colors` au plus une fois toutes les 5 s (un changement plus rapproché attend son tour). | `client::{tick, jour_avec_heure, rafraichir_couleurs}`, `places::anneau`, `dessin::{bandes, peindre, plein, sprite_echelle}` ; tests `le_ciel_ne_deborde_pas_aux_bornes`, `les_bandes_fondent_les_pixels_voisins` |

Aucun constat écarté.

## Fichiers modifiés hors `src\jeu\hud\`

- `src\domaine\climat.rs` : `de_jour(heure)`, seule règle du jour (la méthode d'`Environnement` l'appelle).
- `src\domaine\corps.rs` : `FRISSONS_GRAISSES_BASSES`, `FAIM_AU_FROID`, `seuil_frissons`.
- `src\domaine\cultures.rs` : `PROTECTION_PAILLAGE`, `PROTECTION_VOILE`, `CHANCE_RECUL`.
- `src\domaine\hydratation.rs` : `SOIF_CORPS_CHAUD`, `SEUIL_LENTEUR`, `points`, `secondes_par_point_au_repos`.
- `src\domaine\nutrition.rs` : `SEUIL_CARENCE`, `SEUIL_BIEN_NOURRI`, `PERTE_REPETITION`, `REPAS_RETENUS`, `EFFET_DU_MANQUE`, `apport_effectif`, `graisses_basses`.
- `src\jeu\client.rs` : n° 20 et 21.
- `src\jeu\commandes.rs` : `/survie` écrit l'eau avec `hydratation::points`.
- `src\jeu\etat.rs` : **signalé (nécessité)** — deux ajouts sans toucher aux champs ni au format :
  `format_joueur_inconnu` (le client doit reconnaître un format plus récent ; le décodeur l'appelle) et
  `EtatJoueur::graisses_basses` (la règle des graisses basses n'est plus écrite deux fois). Rien de la
  conversion de l'eau de mer n'est touché, mais l'intégrateur qui corrige l'eau de mer dans `mod\` devra
  fusionner ces deux hunks.
- `src\jeu\serveur.rs` : `Avertissement` et les conseils par domaine (n° 4, 5), `corps::FAIM_AU_FROID`.
- `src\lib.rs` : hook `screen_mouse_button_released_pre`, effets de potion décalés, infobulle avec la vue
  du client.
- `assets\realistic_survival\lang\fr_fr.json` : « Détail de la survie (maintenir) ».

Non touchés : `mer.rs`, `glace.rs`, `eau.rs`.

## Questions pour Kolann (non décidées ici)

Aucun champ ajouté à `EtatJoueur`. Ces informations manquent au client pour aller plus loin :

1. **Feu proche** : la maquette montre « Feu proche » sur la carte Température ; le serveur le sait
   (`Memoire::feu_proche`) mais ne l'envoie pas. Faut-il l'ajouter à l'état synchronisé ?
2. **Météo du lendemain** : la maquette dit « Demain : beau, nuit froide » et « demain brouillard » ; le
   client ne la reçoit pas.
3. **Cause de la maladie** : « Eau souillée : faites-la bouillir » demande de savoir d'où vient la maladie
   (eau, aliment avarié) ; seul le stade est envoyé.
4. **Tenue trempée** : l'isolation perdue par la mouillure n'est pas envoyée ; la page Corps ne peut pas
   dire « votre tenue trempée ne vous protège plus ».

## À vérifier en jeu

- Le nombre de cases de l'inventaire vu par le SDK (46 attendu) : s'il diffère, le carnet n'apparaît pas.
- La hauteur des gouttes sur un cheval (une rangée de cœurs de plus par 20 points de vie au-delà de 20).
- Les effets de potion décalés à droite des onglets (le SDK applique `horizontal_offset` à leur abscisse).
- L'infobulle du bouton grisé quand l'écran est trop étroit (moins de 374 px d'interface).

## Diff des fichiers hors `src\jeu\hud\`

```diff
--- src-hud2-origine/domaine/climat.rs	2026-12-14 18:38:19.600222000 +0100
+++ rs-hud2/src/domaine/climat.rs	2026-12-14 18:44:47.071591800 +0100
@@ -134,10 +134,15 @@
     }
 
     pub fn de_jour(&self) -> bool {
-        (6.0..18.0).contains(&self.heure)
+        de_jour(self.heure)
     }
 }
 
+/// Le jour, de 6 h à 18 h (heure du mod, 6 h au lever vanilla) : seule règle du jour et de la nuit.
+pub fn de_jour(heure: f32) -> bool {
+    (6.0..18.0).contains(&heure)
+}
+
 /// Moyenne annuelle selon la température vanilla, pour les climats tempérés et froids. Points
 /// calés sur des normales réelles 1991-2020 : forêt (0,7) 11,5 °C comme un massif du centre de la
 /// France, plaine (0,8) 12,5 °C comme le Bassin parisien, taïga (0,25) 4 °C comme la Finlande du
--- src-hud2-origine/domaine/corps.rs	2026-12-14 18:38:19.612258000 +0100
+++ rs-hud2/src/domaine/corps.rs	2026-12-14 18:44:47.069994600 +0100
@@ -33,17 +33,27 @@
     }
 }
 
+/// Seuil des frissons quand les graisses manquent (§10).
+pub const FRISSONS_GRAISSES_BASSES: f32 = 36.8;
+/// Frissons et hypothermie : la nutrition baisse 30 % plus vite (on brûle des réserves).
+pub const FAIM_AU_FROID: f32 = 1.3;
+
+/// Seuil effectif des frissons : celui des réglages, avancé quand les graisses manquent.
+pub fn seuil_frissons(r: &Reglages, graisses_basses: bool) -> f32 {
+    if graisses_basses {
+        r.seuil_frissons.max(FRISSONS_GRAISSES_BASSES)
+    } else {
+        r.seuil_frissons
+    }
+}
+
 /// Classe une température corporelle. `graisses_basses` avance les frissons à 36,8 °C (§10).
 pub fn etat(t: f32, r: &Reglages, graisses_basses: bool) -> EtatCorps {
     // Un NaN ferait échouer chaque comparaison et tomberait dans l'état le plus grave.
     if !t.is_finite() {
         return EtatCorps::Normal;
     }
-    let frissons = if graisses_basses {
-        r.seuil_frissons.max(36.8)
-    } else {
-        r.seuil_frissons
-    };
+    let frissons = seuil_frissons(r, graisses_basses);
     if t < r.seuil_mort_froid {
         EtatCorps::MortFroid
     } else if t < r.seuil_hypothermie_severe {
--- src-hud2-origine/domaine/cultures.rs	2026-12-14 18:38:19.615206500 +0100
+++ rs-hud2/src/domaine/cultures.rs	2026-12-14 18:58:16.615389400 +0100
@@ -125,6 +125,13 @@
     base * if favorable { 1.25 } else { 1.0 }
 }
 
+/// Degrés gagnés contre le gel par le paillage.
+pub const PROTECTION_PAILLAGE: f32 = 3.0;
+/// Degrés gagnés contre le gel par le voile d'hivernage.
+pub const PROTECTION_VOILE: f32 = 4.0;
+/// Hors de sa plage (gel, chaleur), une culture recule une fois sur quatre et s'arrête sinon.
+pub const CHANCE_RECUL: f32 = 0.25;
+
 /// Ce qui protège ou expose la culture.
 #[derive(Clone, Copy, Debug, Default, PartialEq)]
 pub struct Situation {
@@ -161,9 +168,10 @@
             return Verdict::Arret;
         }
     }
-    let protection_gel = if s.paillage { 3.0 } else { 0.0 } + if s.voile { 4.0 } else { 0.0 };
+    let protection_gel = if s.paillage { PROTECTION_PAILLAGE } else { 0.0 }
+        + if s.voile { PROTECTION_VOILE } else { 0.0 };
     if t < pl.gel - protection_gel {
-        return if tirage < 0.25 {
+        return if tirage < CHANCE_RECUL {
             Verdict::Recule
         } else {
             Verdict::Arret
@@ -172,7 +180,7 @@
     if let Some(chaleur) = pl.chaleur {
         let seuil = chaleur + if s.irriguee { 5.0 } else { 0.0 };
         if t > seuil {
-            return if tirage < 0.25 {
+            return if tirage < CHANCE_RECUL {
                 Verdict::Recule
             } else {
                 Verdict::Arret
--- src-hud2-origine/domaine/hydratation.rs	2026-12-14 18:38:19.610257700 +0100
+++ rs-hud2/src/domaine/hydratation.rs	2026-12-14 18:58:16.616397600 +0100
@@ -30,6 +30,11 @@
     pub maladie: f32,
 }
 
+/// Corps « chaud » : la soif vient 30 % plus vite.
+pub const SOIF_CORPS_CHAUD: f32 = 1.3;
+/// À ce niveau ou moins : lenteur.
+pub const SEUIL_LENTEUR: f32 = 3.0;
+
 /// Multiplicateur de consommation.
 pub fn multiplicateur(b: &Besoins) -> f32 {
     let mut m = 1.0;
@@ -39,7 +44,7 @@
         m *= 1.5;
     }
     m *= match b.corps {
-        EtatCorps::Chaud => 1.3,
+        EtatCorps::Chaud => SOIF_CORPS_CHAUD,
         EtatCorps::Hyperthermie | EtatCorps::CoupDeChaleur | EtatCorps::MortChaud => 2.0,
         _ => 1.0,
     };
@@ -54,6 +59,18 @@
     m
 }
 
+/// Secondes par point de soif au repos et au frais, difficulté comprise (`tick_joueur` multiplie la
+/// consommation par le facteur de la difficulté).
+pub fn secondes_par_point_au_repos(secondes_par_point: f32, facteur_difficulte: f32) -> f32 {
+    secondes_par_point.max(1.0) / facteur_difficulte.max(0.01)
+}
+
+/// Points d'eau montrés au joueur (0 à 20) : arrondis vers le haut, la rangée ne se vide qu'à 0.
+/// Seule notation du niveau (HUD, carnet et `/survie`).
+pub fn points(niveau: f32) -> i32 {
+    if niveau.is_finite() { niveau.ceil().clamp(0.0, 20.0) as i32 } else { 20 }
+}
+
 /// Consomme pendant `dt` secondes ; `secondes_par_point` : 180 par défaut.
 pub fn consommer(s: Soif, multiplicateur: f32, dt: f32, secondes_par_point: f32) -> Soif {
     let mut perte = multiplicateur * dt / secondes_par_point.max(1.0);
@@ -164,7 +181,7 @@
     EffetsSoif {
         sprint_interdit: s.niveau <= SEUIL_MANQUE,
         regeneration_coupee: s.niveau <= SEUIL_MANQUE,
-        lenteur: s.niveau <= 3.0,
+        lenteur: s.niveau <= SEUIL_LENTEUR,
         degats: s.niveau <= 0.0,
     }
 }
--- src-hud2-origine/domaine/nutrition.rs	2026-12-14 18:38:19.614017900 +0100
+++ rs-hud2/src/domaine/nutrition.rs	2026-12-14 18:58:16.618717200 +0100
@@ -3,6 +3,18 @@
 /// Glucides, protéines, végétaux, graisses.
 pub const GROUPES: [&str; 4] = ["glucides", "protéines", "végétaux", "graisses"];
 
+/// Sous ce pourcentage, un groupe est en manque (`malus`) ; à 0, le manque double.
+pub const SEUIL_CARENCE: f32 = 20.0;
+/// Au-dessus de ce pourcentage dans les quatre groupes, le joueur est bien nourri (cœur doré).
+pub const SEUIL_BIEN_NOURRI: f32 = 60.0;
+/// Part de l'apport retirée à chaque répétition d'un aliment parmi les derniers repas.
+pub const PERTE_REPETITION: f32 = 0.2;
+/// Derniers repas retenus pour compter les répétitions.
+pub const REPAS_RETENUS: usize = 5;
+/// Les groupes dont le manque a un effet en jeu (minage, coups, froid) ; les végétaux ne
+/// comptent que pour le cœur doré.
+pub const EFFET_DU_MANQUE: [bool; 4] = [true, true, false, true];
+
 #[derive(Clone, Debug, PartialEq)]
 pub struct Nutrition {
     /// Quatre jauges de 0 à 100.
@@ -52,16 +64,23 @@
     })
 }
 
+/// Ce que l'aliment rapporterait maintenant : chaque répétition parmi les derniers repas retire
+/// `PERTE_REPETITION` de l'apport. Seul calcul de cette règle (repas et infobulle).
+pub fn apport_effectif(n: &Nutrition, id: &str) -> Option<[f32; 4]> {
+    let a = apport(id)?;
+    let repetitions = n.derniers.iter().filter(|d| d.as_str() == id).count() as f32;
+    let facteur = (1.0 - PERTE_REPETITION * repetitions).max(0.0);
+    Some(a.map(|v| v * facteur))
+}
+
 /// Mange un aliment : chaque répétition parmi les 5 derniers repas retire 20 % de l'apport.
 pub fn manger(n: &mut Nutrition, id: &str) -> bool {
-    let Some(a) = apport(id) else { return false };
-    let repetitions = n.derniers.iter().filter(|d| d.as_str() == id).count() as f32;
-    let facteur = (1.0 - 0.2 * repetitions).max(0.0);
+    let Some(a) = apport_effectif(n, id) else { return false };
     for (jauge, apport) in n.jauges.iter_mut().zip(a) {
-        *jauge = (*jauge + apport * facteur).min(100.0);
+        *jauge = (*jauge + apport).min(100.0);
     }
     n.derniers.push(id.to_string());
-    if n.derniers.len() > 5 {
+    if n.derniers.len() > REPAS_RETENUS {
         n.derniers.remove(0);
     }
     true
@@ -79,7 +98,7 @@
 pub fn malus(valeur: f32) -> u8 {
     if valeur <= 0.0 {
         2
-    } else if valeur < 20.0 {
+    } else if valeur < SEUIL_CARENCE {
         1
     } else {
         0
@@ -88,7 +107,12 @@
 
 /// Les quatre jauges au-dessus de 60.
 pub fn bien_nourri(n: &Nutrition) -> bool {
-    n.jauges.iter().all(|j| *j > 60.0)
+    n.jauges.iter().all(|j| *j > SEUIL_BIEN_NOURRI)
+}
+
+/// Graisses en manque, module nutrition actif : les frissons viennent plus tôt (§10, `corps`).
+pub fn graisses_basses(nutrition_active: bool, jauges: &[f32; 4]) -> bool {
+    nutrition_active && malus(jauges[3]) > 0
 }
 
 #[cfg(test)]
@@ -121,6 +145,15 @@
     }
 
     #[test]
+    fn l_apport_effectif_compte_les_repetitions() {
+        let mut n = Nutrition { jauges: [0.0; 4], derniers: vec![] };
+        assert_eq!(apport_effectif(&n, "minecraft:bread"), Some([25.0, 0.0, 0.0, 0.0]));
+        manger(&mut n, "minecraft:bread");
+        assert_eq!(apport_effectif(&n, "minecraft:bread"), Some([20.0, 0.0, 0.0, 0.0]));
+        assert_eq!(apport_effectif(&n, "minecraft:stone"), None);
+    }
+
+    #[test]
     fn les_jauges_baissent_lentement() {
         let mut n = Nutrition::default();
         digerer(&mut n, 300.0, 300.0, 1.0);
--- src-hud2-origine/jeu/client.rs	2026-12-14 18:38:19.657027200 +0100
+++ rs-hud2/src/jeu/client.rs	2026-12-14 18:57:09.856061800 +0100
@@ -12,16 +12,35 @@
 
 pub const COUCHE_HUD: &str = "realistic_survival:jauges";
 
-/// Chaque tick client : copie l'état reçu du serveur pour les hooks de dessin.
+/// Le serveur a envoyé un état d'une version plus récente du mod : on ne montre rien plutôt qu'un
+/// état par défaut inventé. Retenu jusqu'à la déconnexion (le compound n'est lu qu'une fois).
+static FORMAT_INCONNU: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
+
+/// Chaque tick client : copie l'état reçu du serveur pour les hooks de dessin. Un serveur sans le
+/// mod (rien de reçu) ou d'un format plus récent laisse la vue « pas prête » : ni HUD ni carnet.
 pub fn tick(host: &mut dyn ClientHost) {
+    use std::sync::atomic::Ordering;
     let Some(joueur) = host.local_player() else {
         return;
     };
     let uuid = joueur.uuid();
-    let Ok(e) = JOUEUR.get(host.attachments(), Holder::Player(uuid)) else {
+    let Some(p) = joueur.entity().position(host) else {
         return;
     };
-    let Some(p) = joueur.entity().position(host) else {
+    let holder = Holder::Player(uuid);
+    let store = host.attachments();
+    if let Ok(Some(c)) = store.saved(holder, JOUEUR.namespace, JOUEUR.name)
+        && etat::format_joueur_inconnu(&c)
+    {
+        FORMAT_INCONNU.store(true, Ordering::Relaxed);
+    }
+    // `get_existing` et non `get` : `get` poserait l'état par défaut là où le serveur n'a rien envoyé.
+    let recu = match JOUEUR.get_existing(store, holder) {
+        Ok(Some(e)) if !FORMAT_INCONNU.load(Ordering::Relaxed) => Some(e),
+        _ => None,
+    };
+    let Some(e) = recu else {
+        etat::verrou(&PARTAGE.client).pret = false;
         return;
     };
     // Le client ne lit pas les biomes : la famille de climat et « sous terre » viennent du serveur (G-F1).
@@ -42,7 +61,8 @@
     rafraichir_couleurs(host, &vue);
 }
 
-fn date_client(v: &VueClient, day_time: i64) -> Date {
+/// La date du client pour un `day_time` : seule fonction qui la calcule (ambiance, HUD, carnet).
+pub fn date_client(v: &VueClient, day_time: i64) -> Date {
     let r = etat::reglages();
     date_effective(
         v.etat.jour,
@@ -64,8 +84,8 @@
     Some((v, r))
 }
 
-/// Heure à dessiner pour un `day_time` réel.
-fn heure_dessinee(v: &VueClient, r: &Reglages, day_time: i64) -> f32 {
+/// Heure à dessiner pour un `day_time` réel : celle du ciel que voit le joueur (durée apparente).
+pub fn heure_dessinee(v: &VueClient, r: &Reglages, day_time: i64) -> f32 {
     let h = ambiance::ticks_vers_heure(day_time);
     if !r.duree_jour_apparente || !r.modules.saisons {
         return h;
@@ -88,7 +108,15 @@
         return;
     }
     let h = heure_dessinee(&v, &r, *day_time);
-    *day_time = *day_time - day_time.rem_euclid(24_000) + ambiance::heure_vers_ticks(h);
+    *day_time = jour_avec_heure(*day_time, ambiance::heure_vers_ticks(h));
+}
+
+/// Le même jour, à `ticks` dans la journée (0 à 23 999) ; aucun débordement aux bornes de `i64`.
+fn jour_avec_heure(day_time: i64, ticks: i64) -> i64 {
+    day_time
+        .div_euclid(24_000)
+        .saturating_mul(24_000)
+        .saturating_add(ticks.clamp(0, 23_999))
 }
 
 pub fn brouillard(host: &dyn ClientHost, rgb: &mut [f32; 3]) {
@@ -109,8 +137,19 @@
 /// Teinte de végétation appliquée en dernier : jour, intensité, saisons allumées. Quand elle change
 /// (un nouveau jour, un réglage), le terrain est reconstruit avec les nouvelles couleurs (G-F2).
 static DERNIERE_TEINTE: std::sync::Mutex<Option<(i64, u32, bool, u32)>> = std::sync::Mutex::new(None);
+/// Ticks client depuis la dernière reconstruction demandée.
+static DEPUIS_REPEINT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(u32::MAX);
+/// Une reconstruction prend quelques secondes aux ouvriers du jeu : au plus une toutes les 5 s.
+/// Un changement plus rapproché (réglages rechargés en série) attend son tour.
+const REPEINT_MIN_TICKS: u32 = 100;
 
 fn rafraichir_couleurs(host: &mut dyn ClientHost, v: &VueClient) {
+    use std::sync::atomic::Ordering;
+    let depuis = DEPUIS_REPEINT.load(Ordering::Relaxed).saturating_add(1);
+    DEPUIS_REPEINT.store(depuis, Ordering::Relaxed);
+    if depuis < REPEINT_MIN_TICKS {
+        return;
+    }
     let r = etat::reglages();
     // La durée des saisons change la saison du jour : un réglage à chaud repeint tout de suite (P2-m4).
     let cle = (
@@ -126,13 +165,16 @@
         change
     };
     if change {
+        DEPUIS_REPEINT.store(0, Ordering::Relaxed);
         host.refresh_biome_colors();
     }
 }
 
-/// Le client quitte le monde : la teinte sera recalculée et posée au suivant.
+/// Le client quitte le monde : la teinte sera recalculée et posée au suivant, le format relu.
 pub fn oublier_les_couleurs() {
     *etat::verrou(&DERNIERE_TEINTE) = None;
+    DEPUIS_REPEINT.store(u32::MAX, std::sync::atomic::Ordering::Relaxed);
+    FORMAT_INCONNU.store(false, std::sync::atomic::Ordering::Relaxed);
 }
 
 /// Couleurs de l'herbe et du feuillage d'un biome selon la saison. Le Nether, l'End, les déserts et
@@ -211,3 +253,18 @@
         super::hud::dessiner(host, draw);
     }
 }
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    #[test]
+    fn le_ciel_ne_deborde_pas_aux_bornes() {
+        assert_eq!(jour_avec_heure(48_500, 6_000), 54_000);
+        assert_eq!(jour_avec_heure(-100, 23_000), -1_000);
+        // Aux bornes : pas de panique en débordement, l'heure reste dans la journée.
+        assert_eq!(jour_avec_heure(i64::MAX, 24_000).rem_euclid(24_000), 23_999.min(i64::MAX.rem_euclid(24_000)));
+        assert_eq!(jour_avec_heure(i64::MIN, 0), i64::MIN.div_euclid(24_000).saturating_mul(24_000));
+        assert_eq!(jour_avec_heure(0, 24_000), 23_999);
+    }
+}
--- src-hud2-origine/jeu/commandes.rs	2026-12-14 18:38:19.650416900 +0100
+++ rs-hud2/src/jeu/commandes.rs	2026-12-14 18:45:30.013486200 +0100
@@ -375,7 +375,7 @@
     } else {
     let mut ligne = format!(
         "Eau {} sur 20 · mouillé {} % · {}",
-        format::decimal(e.soif.niveau, 0),
+        crate::domaine::hydratation::points(e.soif.niveau),
         format::decimal(e.mouillure * 100.0, 0),
         format::acclimatation(e.acclimatation)
     );
--- src-hud2-origine/jeu/etat.rs	2026-12-14 18:38:19.640627700 +0100
+++ rs-hud2/src/jeu/etat.rs	2026-12-14 18:58:16.624321800 +0100
@@ -58,6 +58,12 @@
 /// Version du format de `EtatJoueur`.
 const VERSION_JOUEUR: i64 = 1;
 
+/// Le compound vient d'une version plus récente du mod : il se lit comme l'état par défaut. Le
+/// client s'en sert pour ne rien montrer plutôt qu'un état inventé.
+pub(crate) fn format_joueur_inconnu(c: &Compound) -> bool {
+    lire_i64(c, "v", 0) > VERSION_JOUEUR
+}
+
 /// Tout ce que le mod sait d'un joueur. Calculé par le serveur, copié au client.
 #[derive(Clone, Debug, PartialEq)]
 pub struct EtatJoueur {
@@ -135,8 +141,12 @@
     /// État du corps, avec la règle « graisses basses : frissons plus tôt » si la nutrition est active.
     /// Seule source de cette règle (serveur, commande et HUD l'appellent).
     pub fn etat_corps(&self, r: &Reglages) -> crate::domaine::corps::EtatCorps {
-        let graisses_basses = r.modules.nutrition && self.nutrition.jauges[3] < 20.0;
-        crate::domaine::corps::etat(self.t_corps, r, graisses_basses)
+        crate::domaine::corps::etat(self.t_corps, r, self.graisses_basses(r))
+    }
+
+    /// Les graisses manquent, module nutrition actif : les frissons viennent plus tôt.
+    pub fn graisses_basses(&self, r: &Reglages) -> bool {
+        crate::domaine::nutrition::graisses_basses(r.modules.nutrition, &self.nutrition.jauges)
     }
 
     pub fn meteo(&self) -> MeteoJour {
@@ -213,7 +223,7 @@
 fn decoder_joueur(c: &Compound) -> Result<EtatJoueur, AttachmentError> {
     let d = EtatJoueur::default();
     // Un format plus récent que celui du mod redonne l'état par défaut plutôt que de casser.
-    if lire_i64(c, "v", 0) > VERSION_JOUEUR {
+    if format_joueur_inconnu(c) {
         return Ok(d);
     }
     let mut jauges = d.nutrition.jauges;
--- src-hud2-origine/jeu/serveur.rs	2026-12-14 18:38:19.646961200 +0100
+++ rs-hud2/src/jeu/serveur.rs	2026-12-14 18:55:56.715100100 +0100
@@ -522,7 +522,7 @@
             etat_corps,
             EtatCorps::Frissons | EtatCorps::Hypothermie | EtatCorps::HypothermieSevere
         ) {
-            1.3
+            corps::FAIM_AU_FROID
         } else {
             1.0
         };
@@ -682,77 +682,163 @@
 const DEGATS_SOIF: &str = "minecraft:dry_out";
 const DEGATS_CHAUD: &str = "minecraft:generic";
 
-/// Ce que le joueur doit savoir, dans l'ordre de gravité : le plus grave seul est dit.
-pub(crate) fn avertissement(e: &EtatJoueur, corps: EtatCorps, r: &Reglages) -> (u8, &'static str) {
-    let s = hydratation::effets(&e.soif);
-    let j = &e.nutrition.jauges;
-    if r.modules.temperature {
-        match corps {
-            EtatCorps::MortFroid | EtatCorps::HypothermieSevere => {
-                return (
-                    1,
-                    "Hypothermie sévère : vous perdez de la vie. Réchauffez-vous tout de suite.",
-                );
-            }
-            EtatCorps::MortChaud | EtatCorps::CoupDeChaleur => {
-                return (
-                    2,
-                    "Coup de chaleur : vous perdez de la vie. Ombre, eau, vêtements légers.",
-                );
-            }
-            _ => {}
-        }
-    }
-    if r.modules.hydratation && s.degats {
-        return (3, "Déshydratation : vous perdez de la vie. Buvez.");
-    }
-    if r.modules.temperature {
-        match corps {
-            EtatCorps::Hypothermie => {
-                return (
-                    4,
-                    "Hypothermie : vous ralentissez. Il vous faut un feu et des vêtements secs.",
-                );
-            }
-            // La fièvre peut, à elle seule, porter le corps au-dessus de 38 °C, même par grand froid (G-E4).
-            EtatCorps::Hyperthermie if r.modules.hydratation && e.maladie.symptomes(0).fievre > 0.0 => {
-                return (5, "La fièvre vous brûle : vous ne pouvez plus courir. Repos et eau bouillie.");
-            }
-            EtatCorps::Hyperthermie => {
-                return (
-                    5,
-                    "Vous avez trop chaud : vous ne pouvez plus courir. Ombre et eau.",
-                );
-            }
-            _ => {}
-        }
-    }
-    if r.modules.hydratation && s.sprint_interdit {
-        return (6, "Vous avez soif : vous ne pouvez plus courir.");
-    }
-    if r.modules.temperature && corps == EtatCorps::Frissons {
-        return (
-            8,
-            "Vous frissonnez : abritez-vous, séchez-vous ou approchez d'un feu.",
-        );
+/// Un conseil du mod : ce que le joueur doit savoir et faire. Le texte est écrit ici seulement ;
+/// la barre d'action en dit un (le plus grave, `avertissement`), le carnet et les cartes de détail
+/// celui de leur domaine (`conseil_corps`, `conseil_eau`, `conseils_nutrition`).
+#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
+#[repr(u8)]
+pub enum Avertissement {
+    /// Rien à dire.
+    Aucun = 0,
+    HypothermieSevere = 1,
+    CoupDeChaleur = 2,
+    Deshydratation = 3,
+    Hypothermie = 4,
+    Hyperthermie = 5,
+    Soif = 6,
+    /// Hyperthermie portée par la fièvre (G-E4).
+    Fievre = 7,
+    Frissons = 8,
+    Glucides = 9,
+    Proteines = 10,
+    Graisses = 11,
+}
+
+impl Avertissement {
+    /// Du plus grave au moins grave : la barre d'action dit le premier présent.
+    const PRIORITE: [Avertissement; 11] = [
+        Avertissement::HypothermieSevere,
+        Avertissement::CoupDeChaleur,
+        Avertissement::Deshydratation,
+        Avertissement::Hypothermie,
+        Avertissement::Fievre,
+        Avertissement::Hyperthermie,
+        Avertissement::Soif,
+        Avertissement::Frissons,
+        Avertissement::Glucides,
+        Avertissement::Proteines,
+        Avertissement::Graisses,
+    ];
+
+    /// Le code gardé en mémoire pour ne dire un avertissement qu'au changement.
+    pub fn code(self) -> u8 {
+        self as u8
+    }
+
+    fn rang(self) -> usize {
+        Self::PRIORITE.iter().position(|a| *a == self).unwrap_or(usize::MAX)
+    }
+
+    /// Le constat et le remède, écrits ici seulement. La barre d'action et les cartes disent les
+    /// deux ; une page du carnet, qui montre déjà l'état, dit le remède.
+    pub fn parties(self) -> (&'static str, &'static str) {
+        match self {
+            Avertissement::Aucun => ("", ""),
+            Avertissement::HypothermieSevere => {
+                ("Hypothermie sévère : vous perdez de la vie.", "Réchauffez-vous tout de suite.")
+            }
+            Avertissement::CoupDeChaleur => (
+                "Coup de chaleur : vous perdez de la vie.",
+                "Mettez-vous à l'ombre, buvez, allégez vos vêtements.",
+            ),
+            Avertissement::Deshydratation => ("Déshydratation : vous perdez de la vie.", "Buvez."),
+            Avertissement::Hypothermie => {
+                ("Hypothermie : vous ralentissez.", "Approchez d'un feu et mettez des vêtements secs.")
+            }
+            Avertissement::Fievre => (
+                "La fièvre vous brûle : vous ne pouvez plus courir.",
+                "Reposez-vous et buvez de l'eau bouillie.",
+            ),
+            Avertissement::Hyperthermie => {
+                ("Vous avez trop chaud : vous ne pouvez plus courir.", "Mettez-vous à l'ombre et buvez.")
+            }
+            Avertissement::Soif => ("Vous avez soif : vous ne pouvez plus courir.", "Buvez."),
+            Avertissement::Frissons => {
+                ("Vous frissonnez.", "Abritez-vous, séchez-vous ou approchez d'un feu.")
+            }
+            Avertissement::Glucides => {
+                ("Manque de glucides : vous minez plus lentement.", "Mangez du pain ou des pommes de terre.")
+            }
+            // Les œufs ne se mangent pas en jeu : viande et poisson portent les protéines.
+            Avertissement::Proteines => {
+                ("Manque de protéines : vous frappez moins fort.", "Mangez viande ou poisson.")
+            }
+            // Sans graisses, on a froid plus vite : le joueur doit le savoir avant de frissonner (G-E8).
+            Avertissement::Graisses => {
+                ("Manque de graisses : vous avez froid plus vite.", "Mangez viande, poisson ou laitage.")
+            }
+        }
+    }
+
+    /// Le texte entier : « Vous avez soif : vous ne pouvez plus courir. Buvez. »
+    pub fn texte(self) -> String {
+        match self.parties() {
+            ("", _) => String::new(),
+            (constat, remede) => format!("{constat} {remede}"),
+        }
+    }
+
+    /// Ce qu'il faut faire : « Buvez. »
+    pub fn remede(self) -> &'static str {
+        self.parties().1
+    }
+}
+
+/// Le conseil du corps (module température), s'il y en a un.
+pub(crate) fn conseil_corps(e: &EtatJoueur, corps: EtatCorps, r: &Reglages) -> Option<Avertissement> {
+    if !r.modules.temperature {
+        return None;
     }
-    if r.modules.nutrition && nutrition::malus(j[0]) > 0 {
-        return (
-            9,
-            "Manque de glucides : vous minez plus lentement. Pain, pommes de terre.",
-        );
+    Some(match corps {
+        EtatCorps::MortFroid | EtatCorps::HypothermieSevere => Avertissement::HypothermieSevere,
+        EtatCorps::MortChaud | EtatCorps::CoupDeChaleur => Avertissement::CoupDeChaleur,
+        EtatCorps::Hypothermie => Avertissement::Hypothermie,
+        // La fièvre peut, à elle seule, porter le corps au-dessus de 38 °C, même par grand froid (G-E4).
+        EtatCorps::Hyperthermie if r.modules.hydratation && e.maladie.symptomes(0).fievre > 0.0 => {
+            Avertissement::Fievre
+        }
+        EtatCorps::Hyperthermie => Avertissement::Hyperthermie,
+        EtatCorps::Frissons => Avertissement::Frissons,
+        EtatCorps::Normal | EtatCorps::Chaud => return None,
+    })
+}
+
+/// Le conseil de l'eau (module hydratation), s'il y en a un.
+pub(crate) fn conseil_eau(e: &EtatJoueur, r: &Reglages) -> Option<Avertissement> {
+    if !r.modules.hydratation {
+        return None;
     }
-    if r.modules.nutrition && nutrition::malus(j[1]) > 0 {
-        return (
-            10,
-            "Manque de protéines : vous frappez moins fort. Viande, poisson, œufs.",
-        );
+    let s = hydratation::effets(&e.soif);
+    if s.degats {
+        Some(Avertissement::Deshydratation)
+    } else if s.sprint_interdit {
+        Some(Avertissement::Soif)
+    } else {
+        None
     }
-    // Sans graisses, on a froid plus vite : le joueur doit le savoir avant de frissonner (G-E8).
-    if r.modules.nutrition && nutrition::malus(j[3]) > 0 {
-        return (11, "Manque de graisses : vous avez froid plus vite. Viande, poisson, lait.");
+}
+
+/// Un conseil par groupe en manque qui a un effet (module nutrition).
+pub(crate) fn conseils_nutrition(e: &EtatJoueur, r: &Reglages) -> Vec<Avertissement> {
+    if !r.modules.nutrition {
+        return Vec::new();
     }
-    (0, "")
+    let j = &e.nutrition.jauges;
+    [(0, Avertissement::Glucides), (1, Avertissement::Proteines), (3, Avertissement::Graisses)]
+        .into_iter()
+        .filter(|(i, _)| nutrition::malus(j[*i]) > 0)
+        .map(|(_, a)| a)
+        .collect()
+}
+
+/// Ce que le joueur doit savoir, dans l'ordre de gravité : le plus grave seul est dit.
+pub(crate) fn avertissement(e: &EtatJoueur, corps: EtatCorps, r: &Reglages) -> Avertissement {
+    conseil_corps(e, corps, r)
+        .into_iter()
+        .chain(conseil_eau(e, r))
+        .chain(conseils_nutrition(e, r))
+        .min_by_key(|a| a.rang())
+        .unwrap_or(Avertissement::Aucun)
 }
 
 /// Dit le stade de la maladie quand il change, avant tout autre avertissement : l'aggravation par
@@ -792,15 +878,11 @@
     mem: &mut etat::Memoire,
     creatif: bool,
 ) {
-    let (code, texte) = if creatif {
-        (0, "")
-    } else {
-        avertissement(e, corps, r)
-    };
-    if code != mem.avertissement {
-        mem.avertissement = code;
-        if code != 0 {
-            let _ = player.action_bar(host, Text::literal(texte));
+    let a = if creatif { Avertissement::Aucun } else { avertissement(e, corps, r) };
+    if a.code() != mem.avertissement {
+        mem.avertissement = a.code();
+        if a != Avertissement::Aucun {
+            let _ = player.action_bar(host, Text::literal(a.texte()));
         }
     }
 }
@@ -1218,6 +1300,40 @@
     use super::*;
 
     #[test]
+    fn chaque_domaine_garde_son_conseil_et_la_barre_dit_le_plus_grave() {
+        let r = Reglages::default();
+        let mut e = EtatJoueur { t_corps: 36.0, ..EtatJoueur::default() };
+        e.soif.niveau = 5.0;
+        e.nutrition.jauges = [70.0, 10.0, 70.0, 70.0];
+        let corps = e.etat_corps(&r);
+        assert_eq!(corps, EtatCorps::Frissons);
+        assert_eq!(conseil_corps(&e, corps, &r), Some(Avertissement::Frissons));
+        assert_eq!(conseil_eau(&e, &r), Some(Avertissement::Soif));
+        assert_eq!(conseils_nutrition(&e, &r), vec![Avertissement::Proteines]);
+        // La soif passe avant les frissons dans la barre d'action.
+        assert_eq!(avertissement(&e, corps, &r), Avertissement::Soif);
+        e.soif.niveau = 0.0;
+        assert_eq!(avertissement(&e, corps, &r), Avertissement::Deshydratation);
+        // Les codes gardés en mémoire ne changent pas d'un avertissement à l'autre.
+        assert_eq!(Avertissement::Soif.code(), 6);
+        assert_eq!(Avertissement::Aucun.code(), 0);
+        for a in Avertissement::PRIORITE {
+            assert!(a.texte().ends_with('.'), "{a:?}");
+        }
+    }
+
+    #[test]
+    fn les_remedes_nourrissent_le_groupe_qui_manque() {
+        // « pain ou pommes de terre », « viande ou poisson », « viande, poisson ou laitage ».
+        let donne = |id: &str, g: usize| nutrition::apport(id).is_some_and(|a| a[g] > 0.0);
+        assert!(donne("minecraft:bread", 0) && donne("minecraft:baked_potato", 0));
+        assert!(donne("minecraft:cooked_beef", 1) && donne("minecraft:cooked_cod", 1));
+        assert!(donne("minecraft:cooked_beef", 3) && donne("minecraft:cooked_salmon", 3));
+        assert!(donne("minecraft:milk_bucket", 3));
+        assert_eq!(nutrition::apport("minecraft:egg"), None, "les œufs ne se mangent pas");
+    }
+
+    #[test]
     fn pas_plus_de_vingt_betes_par_tick() {
         let passees = (0..50).filter(|_| place_pour_une_bete(123_456)).count();
         assert_eq!(passees as u32, BETES_PAR_TICK, "G-C10");
--- src-hud2-origine/lib.rs	2026-12-14 18:38:19.596172800 +0100
+++ rs-hud2/src/lib.rs	2026-12-14 18:58:35.267755000 +0100
@@ -370,12 +370,29 @@
         }
     }
 
+    fn screen_mouse_button_released_pre(
+        &self,
+        _host: &dyn ClientHost,
+        event: &mut mod_api::ScreenMouseButtonReleasedPreEvent<'_>,
+    ) -> Flow {
+        if hud::carnet::relache(event.button) {
+            Flow::Cancel
+        } else {
+            Flow::Continue
+        }
+    }
+
     fn screen_render_inventory_mob_effects(
         &self,
         _host: &dyn ClientHost,
         event: &mut mod_api::ScreenRenderInventoryMobEffectsEvent<'_>,
     ) -> Flow {
-        if hud::carnet::cacher_effets(event.screen) {
+        if hud::carnet::effets(
+            event.screen,
+            event.available_space,
+            &mut event.compact,
+            &mut event.horizontal_offset,
+        ) {
             Flow::Cancel
         } else {
             Flow::Continue
@@ -392,7 +409,7 @@
 
     fn item_tooltip(&self, host: &dyn ClientHost, event: &mut mod_api::ItemTooltipEvent<'_>) {
         let id = event.stack.item().id(host);
-        hud::carnet::infobulle(&etat::reglages(), &id, event.lines);
+        hud::carnet::infobulle(&etat::reglages(), &etat::vue_client(), &id, event.lines);
     }
 
     fn sky_environment(&self, _host: &dyn ClientHost, event: &mut SkyEnvironmentEvent) {
```

Langue (`assets`, hors du diff de `src`) :

```diff
@@ -2,5 +2,5 @@
   "block.realistic_survival.sea_water": "Eau de mer",
   "fluid_type.realistic_survival.sea_water": "Eau de mer",
   "item.realistic_survival.sea_water_bucket": "Seau d'eau de mer",
-  "key.realistic_survival.detail": "Détail de la survie (tenir)"
+  "key.realistic_survival.detail": "Détail de la survie (maintenir)"
 }
\ No newline at end of file
```
