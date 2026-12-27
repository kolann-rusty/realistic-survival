# Lot « cartes », partie Hiver (27/12/2026)

Les effets, les parades et les défis des 13 cartes de l'hiver (`docs/conception-cartes/hiver.md`, `cartes.json`).
**Rien de cette partie n'a tourné en jeu** : les règles chiffrées sont testées, les crochets non.

## Où c'est

- `domaine/cartes_hiver.rs` : toutes les règles et leurs seuils, avec leurs tests ; `jeu/cartes_hiver.rs` : ce qui se lit du
  jeu et s'y écrit ; `outils/contenu_hiver.py` : les messages, en français et en anglais.
- Quatre pièces jointes en fin d'`etat.rs` : `hiver_joueur` (grippe, engelures, scorbut ; gardée à la mort), `hiver_voile`
  (seule synchronisée), `hiver_monde` (froid, bûcher, meute, offrandes, convoi, colporteur), `hiver_bete` (toux, origine).
- `EtatJoueur` gagne `longue_nuit`, `MeteoJour` gagne `carte` : absents d'une sauvegarde, ils valent « rien ».

## Ce qui est fait

| Carte | Effet | Parade | Défis codés ici |
|---|---|---|---|
| Grippe | 5 min sous 36,5 °C dans la journée, réveil sous 36,5 °C après une nuit sous 8 °C, ou 5 min à moins de 4 blocs d'un malade. Un jour d'incubation, trois de fièvre : +1 °C, Faiblesse I, soif × 1,5, plus de cœur doré au réveil. Une fois tous les 8 jours | Tisane et nuit à 16 °C : un jour de moins | A et B : la nuit bleue, avec la raison d'un échec |
| Engelures | Une minute sous 35 °C : un cœur de moins, trois au plus | Une nuit à 16 °C rend un cœur ; tous rendus à la fin de la carte | A : 8 poissons, bouchon en mer gelée, glace à 3 blocs |
| Scorbut | 5 jours sans végétal (prévenu au 3e) : un soin naturel sur trois, un repas coûte de l'épuisement | Trois repas de végétaux, à 5 min d'écart | B : 16 baies cueillies à la main en taïga, six par repas au plus |
| Neige aveugle | Tête nue sur la neige en plein soleil : voile blanc dès 30 s, une minute de Cécité à 2 min | Un casque, l'ombre | aucun (socle) |
| Toux | Pièce sous 80 % d'air, ou plus de 12 bêtes : une bête tousse, +6 de stress par jour, plus aucun produit, une contagion par jour dans sa pièce | Aérer, séparer | A et B : soufre ou poudre de Blaze, clic sur un foyer allumé à moins de 8 blocs d'une bête |
| Loups | Une nuit sur trois, 3 à 5 loups visent une bête d'élevage dehors ou sous 8 de lumière, à 40 blocs du joueur | Rentrer et éclairer ; un chien apprivoisé prévient | A : la louve grise ; B : 16 viandes au sol, nuits de suite |
| Disette | Un gibier sur quatre (chunks neufs compris), un poisson sur deux, vivres épuisés chez les villageois à moins de 800 blocs | | A : le convoi ; B : deux bêtes de loin |
| Grand hiver | −15 °C sur l'air de la Surface en deux jours, repart en deux jours | | A : le bûcher ; B : la braise |
| Longue nuit | Six heures de soleil (cinq minutes), monstres dès que le soleil baisse | | A : un cœur de grinceur brûlé chez soi |
| Bois sec | Cheminées et poêles : bois × 1,3, doublé × 1,6, nuit sautée comprise | | |
| Neige douce | Neige sur un toit : isole comme la laine ; le vent froid mord à moitié. Doublé : pas d'un bloc dans la neige | | |
| Ciel de cristal | Ni orage ni tempête ; nuit au chaud : deux cœurs dorés, quatre si doublé | | |
| Colporteur | Tous les sept jours, près de la maison, jusqu'au soir ; doublé, il reprend les reliques | | |

`cartes::bete_perdue()` est appelé quand une bête d'élevage meurt de stress, de faim ou de climat, ou part avec la meute.

## Mes choix

- **Un seul endroit pour le froid** : `MeteoJour::carte`, ajouté dans `climat::ambiante_surface`. HUD, bêtes, cultures, neige,
  pièces et aube annoncée le lisent donc tous ; le client reçoit l'air déjà calculé. Les grottes gardent leur air. Un autre
  écart de saison peut s'ajouter à `ecart_de_l_air` dans `serveur::tick_niveau`.
- **Rangs II et III** : les effets × 1,5 et × 2 sont pris sur ce qui se compte (durée de la fièvre et soif, délai des engelures
  et du scorbut, stress, fréquence des meutes, gibier, froid). La fièvre reste à +1 °C : à +2, elle menait seule vers le coup de
  chaleur. La longue nuit ne raccourcit pas plus : six heures sont la borne de l'horloge.
- **Longue nuit** : elle commence et finit au lever du soleil, où l'horloge change de vitesse sans saut.
- **Villageois** : les offres de vivres sont épuisées, pas effacées. Elles reviennent au réapprovisionnement.
- **Convoi** : le dernier échange ne compte qu'au retour, bête de bât à 24 blocs. Tout échange compte, pas seulement les vivres.
- **Bêtes de loin** : leur origine se note la première fois qu'un joueur les mène (laisse, bateau, selle).
- **Meute** : ses loups, la louve et le colporteur ne sont pas sauvegardés ; la louve l'est une fois apprivoisée. Une clôture
  arrête les loups 45 secondes, puis ils trouvent un passage. Au bout de trois minutes, ils renoncent.
- **Nuit dormie** : la meute vient quand même. Une bête manque au matin, sauf si un chien apprivoisé est à 40 blocs.
- **Bûcher** : 64 bûches qui se touchent, allumées au briquet en forêt noire. Le feu ne les mange pas avant l'aube, puis elles
  disparaissent. Dressé, il tient malgré la pluie et la neige : le mod ranime ses flammes chaque seconde, et ce feu ne gagne pas
  la forêt. Seules l'eau versée contre le tas et des bûches retirées l'éteignent. Une nuit perdue se dit toujours, sur le
  moment ou à l'aube ; il faut un témoin à moins de 128 blocs, éveillé ou endormi. Des troncs qui touchent le tas comptent et brûlent avec lui.
- **Braise** : un pot de fleurs vide, clic sur du magma ou du feu dans le Nether ; dix minutes de jeu. Le foyer doit être garni.
- **Cœur de grinceur** : tant que le défi est ouvert, un cœur sauvage tombe entier, sans Toucher de soie.
- **Conjurée ou finie**, une épreuve du corps s'éteint à la seconde suivante ; le mode créatif l'efface aussi.

## Écarts et manques

- **Doublée, « La neige douce »** : ni le jeu ni le mod ne ralentissent dans la neige en couches ; j'ai rendu le passage d'une
  couche à l'autre sans arrêt (`step_height`). La neige poudreuse garde son frein.
- **« Manger redonne moins de force »** : le jeu ne dit pas ce que vaut une bouchée ; le malade paie 8 d'épuisement par repas,
  soit deux points.
- **Baies** : le jeu ne dit pas combien tombent d'un buisson ; j'en compte trois d'un buisson mûr, deux d'un plus jeune.
- **Colporteur** : il ne vérifie pas qu'une relique est en double.
- **Longue nuit** : sans effet sur le jour si `[modules]` coupe le jour des saisons ; les monstres sortent quand même.
- **Toux** : une bête malade ne guérit qu'avec la carte, conjurée ou finie. Une étable loin de tout joueur n'est pas regardée.
- **Loups** : une seule meute par nuit pour tout le serveur, chez le premier joueur qui a une proie.
- **Conseil au HUD** : la grippe n'a pas de ligne au carnet ; l'icône de Faiblesse et les messages la disent.

## À essayer en jeu

Monde d'essai en survie, âgé de plus de 28 jours pour les fléaux. Pour chaque carte : `/survie cartes poser <id>`, attendre
l'annonce, puis `/survie cartes commencer`. ★ : repose sur un crochet jamais éprouvé.

`/time set` remet l'horloge au jour 0 et recule le calendrier du mod : le faire avant `/survie saison fixer` et avant de
poser les cartes. Ensuite, avancer seulement, par `/time add`.

| Essai | Résultat attendu |
|---|---|
| Ouvrir un monde de l'alpha.4 | Aucune erreur au journal, air et durée du jour inchangés |
| `poser grippe`, `/survie corps 36`, attendre 5 min au froid | « Vous avez pris froid », puis au lendemain (`/time add 24000`) la fièvre, Faiblesse, corps vers 38 °C |
| Tisane, puis nuit dans une chambre à plus de 16 °C | Deux messages, fièvre finie un jour plus tôt, pas de cœur doré |
| Sac déroulé en grotte de glace (`/locate biome minecraft:ice_caves`), vêtements secs, dormir | « La nuit bleue est tenue », carte conjurée ; avec un feu, un lit ou un sac trempé, la raison de l'échec |
| Le même sur un sommet enneigé au-dessus de Y 140 | ★ la voie B avance |
| `poser engelures`, `/survie corps 34`, une minute | ★ un cœur de moins à la barre ; après la mort, il manque toujours ; une nuit au chaud le rend |
| `/survie cartes conjurer engelures` | ★ tous les cœurs reviennent |
| Pêcher en mer gelée, dans un trou de la glace | ★ « poisson 1 sur 8 » au carnet ; sans glace, le conseil |
| `poser scorbut`, `/time add 72000`, puis `/time add 48000` | Annonce, puis « Scorbut » ; ★ la vie remonte trois fois moins vite ; trois repas de carottes à 5 min le guérissent |
| Clic sur un buisson de baies mûr en taïga, manger | « Baies de taïga à manger : 3 », puis le progrès ; à la septième, « Assez de baies » |
| `poser neigeaveugle`, tête nue sur la neige à midi, `/weather clear` | ★ l'écran blanchit sous le HUD, Cécité à deux minutes ; un casque l'arrête |
| `poser toux`, treize vaches dans une pièce close, 10 s | « Une bête tousse », « toux » à l'inspection, plus de lait ; `/time add 24000` : une de plus |
| Soufre sur la cheminée allumée de l'étable, puis loin des bêtes | Progrès à chaque clic, le bloc ne se pose pas ; loin des bêtes, le refus |
| `poser loups`, vache nommée dehors, `/time add` jusqu'au tic 14000 du jour trois nuits de suite, rester éveillé | ★ une des trois nuits, la meute vient, mord, la vache part sans butin ; au journal « hiver : une meute » |
| Le même avec une clôture, puis un chien apprivoisé, puis des loups tués | ★ passage après 45 s ; « Votre chien gronde » ; « La meute est repoussée » |
| Le même en dormant | Une bête en moins au matin, ou le message du chien |
| `/tp` dans une vieille taïga | ★ « Des traces fraîches », une louve cendrée et nommée ; un os ou la mort conjure la carte |
| 16 viandes jetées au sol à plus de 500 blocs, la nuit | Elles disparaissent, « Nuit 1 sur 3 » |
| `poser disette`, boulanger d'un village proche | ★ ses vivres sont barrés ; à plus de 800 blocs, non |
| `/survie elevage` avant et après une heure en plaine ; pêcher | ★ moins de bêtes naissent ; une prise sur deux « Le poisson manque » |
| Trois échanges au loin avec un âne apprivoisé, puis rentrer avec lui | ★ « Le convoi est chargé », conjurée au retour |
| Vache en laisse prise à 1 000 blocs, ramenée | ★ « Bête prise à … blocs », le progrès monte chez soi |
| `poser gel`, `/survie meteo` avant, puis après `/time add 48000` | 15 °C de moins au HUD, à l'aube annoncée et pour les bêtes ; −7 à mi-chemin |
| `/survie cartes conjurer gel`, puis `/time add 48000` | « Le grand froid recule », l'air revient |
| 64 bûches posées à la main par le même joueur en forêt noire (`/fill` ne compte pas), briquet, `/time add` jusqu'au tic 12500 du jour, veiller puis dormir | ★ « Le bûcher est dressé », les bûches tiennent, au matin elles ont disparu et la voie A avance |
| Le même sous la neige, `/weather rain`, dormir à côté | ★ Les flammes reprennent dans la seconde, la forêt ne brûle pas ; au matin la nuit compte |
| Le même : un seau d'eau sur le tas ; puis rallumer et retirer une bûche ; puis dormir à plus de 128 blocs | ★ « L'eau a éteint le bûcher », « Le bûcher est défait », et à l'aube « n'a pas brûlé toute la nuit auprès de vous » |
| Pot de fleurs sur du magma du Nether, rentrer, clic sur la cheminée garnie | ★ le pot à braise, « Braise : 9 min », la cheminée s'allume, conjurée ; après dix minutes, refusée |
| `poser nuit`, attendre un lever de soleil | ★ jour de cinq minutes, soleil bas, `/survie jour` cohérent, creepers dès l'après-midi, pas d'à-coup à l'aube |
| Casser un cœur de grinceur sauvage à la hache, le brûler chez soi | ★ un cœur tombe, « Le cœur pâle brûle » |
| `poser boissec`, une cheminée à une charge | 78 s au lieu de 60 |
| `poser neigedouce`, neige sur le toit d'une cabane chauffée, `/survie chaleur` | La pièce gagne quelques degrés en une minute ; vent moitié moins mordant dans `/survie` |
| `poser cielcristal`, nuit au chaud ; `/survie meteo` un jour d'orage | ★ deux cœurs dorés ; ni orage ni tempête |
| `poser colporteur`, rester chez soi le jour | ★ un marchand à dix blocs, sept offres du mod seulement ; il part le soir, revient sept jours après |
| `[modules] cartes = false` pendant une épreuve | Cœurs, voile et air reviennent aussitôt |
