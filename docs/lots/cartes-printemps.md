# Lot « cartes », partie Printemps

Les effets, les parades et les défis des 12 cartes du printemps. Règles : `domaine/cartes_printemps.rs` ; jeu :
`jeu/cartes_printemps.rs` ; textes : `outils/contenu_printemps.py`. Aucun objet ni bloc nouveau.

**Rien n'a été essayé en jeu.** Les tests couvrent les règles ; les crochets jamais éprouvés portent un ★ plus bas.

## Ce qui est fait

| Carte | Effet | Défi codé ici |
|---|---|---|
| La rouille des blés | À la Surface, aucune culture ne pousse sous le ciel. Les champs noircissent place par place en trois jours. Champignons, grottes, Nether et grain ancien épargnés. Vaincue, la pousse revient en deux jours | La jarre se sème : clic droit sur une terre labourée, à 64 blocs de la maison au plus ; jusqu'à neuf plants, épargnés par la rouille |
| La grande crue | Pluie cinq jours par semaine (20 sur 28). Sous Y 66, à découvert, la terre ralentit de 30 % le joueur et sa monture ; les champs s'y arrêtent et pourrissent en trois ou quatre jours. Pêche doublée, barque sans gêne. Recul en deux jours | Mené par le socle |
| Le rhume des foins | Fleurs à 6 blocs, sous le ciel, sans pluie depuis un quart de jour : un éternuement toutes les 20 à 45 s, un coup raté pendant 1,5 s, les monstres à 16 blocs prennent le joueur pour cible. Le masque filtrant protège | Miel d'un nid sauvage pris dans un biome où le joueur n'a ni dormi ni habité, puis mangé. Nuit en mer |
| Les eaux troubles | 25 points de risque de plus pour rivière, lac, marais et eau inconnue | Gourde vide remplie au-dessus de Y 150 ou en grotte luxuriante, bue chez soi jusqu'à la dernière gorgée ; le lieu se lit sur la gourde |
| La fièvre des tiques | Marcher dans l'herbe haute sans rien sur les jambes : 3 % par seconde. Deux jours de Faiblesse, un jour de répit | Mené par le socle |
| Les gelées tardives | Quatre nuits à −6 °C, tirées du 9e au 20e jour, dites la veille et l'après-midi même | Orge ou seigle mûr récolté en pays froid, puis ressemé chez soi. Feu de veille au-dessus de Y 160 |
| Les mises bas difficiles | Hors d'une étable à 10 °C avec litière : une naissance sur deux échoue, la mère perd trois cœurs sans en mourir | Échange avec un berger à 800 blocs ou plus. Baies lumineuses données aux bêtes |
| Les ruches muettes | Les tiges mûres ne donnent plus de courge ni de melon, les buissons plus de baies, les feuillages plus de pommes | Ruche habitée prise à 800 blocs (Toucher de soie), posée chez soi. Abeilles de cerisaie menées en laisse |
| Les portées doubles | Un second petit, 25 % des naissances, 50 % doublée | |
| La sève montante | Cultures et pousses d'arbre 20 % plus vite, 40 % doublée | |
| La pluie douce | Il pleut chaque nuit, jamais le jour, sans tempête ni orage. Doublée : les chaudrons à découvert sont pleins au lever | |
| Les bonnes étapes | +25 % de vitesse sur un chemin de terre ; les montures aussi quand elle est doublée | |

Chaque effet dit sa cause une fois par jour dans la discussion. Accroupi, main vide, un clic sur une culture dit quelle
carte l'arrête.

**Rangs II et III** : effets multipliés par 1,5 et 2 (noircissement, boue jusqu'à −60 %, éternuements, risque de l'eau,
piqûres, jours de fièvre, froid des gelées, échecs et blessures des mises bas). Les ruches muettes ne changent pas d'effet
avec le rang : seul le défi s'allonge.

## Règle réutilisable

`domaine::cartes_printemps::Veille` : une condition tenue du coucher au lever, éveillé ou endormi. Elle sert au feu de
veille et à la nuit en mer. Elle commence dans les deux heures après le coucher, et la condition doit tenir au lever.

## Choix

- **Le ciel** passe par un seul endroit : `serveur::tick_niveau` tire la météo, `cartes_printemps::meteo` la change. Tout le
  reste lit le résultat. La météo se tire de nouveau quand une carte commence, finit ou est conjurée. La pluie douce passe
  après la crue : même sous la crue, il ne pleut alors que la nuit.
- **La gelée** est un champ de `MeteoJour`, retiré par `climat::ambiante` de 18 h à 6 h.
- **Une verrière n'arrête pas la rouille** : toute culture qui reçoit la lumière du ciel est « en plein air ».
- **Cannes, cactus, cacao et buissons** s'arrêtent sans mourir : seuls les champs labourés noircissent.
- **La rouille passe de `Utiliser` à `Action`**, comme les baies des mises bas de `Rapporter` à `Action`.
- **« Chez soi »** : 32 blocs pour boire et mener les abeilles, 64 pour le champ, l'étable et la ruche.
- **« Ailleurs »** : miel, épis et abeilles se prennent à 300 blocs au moins de la maison.
- **Sans zone de chaleur** suivie, une étable compte si elle a un toit et que l'air du dehors y suffit.
- **La nuit en mer** se vérifie sur 24 points, à 60, 130 et 200 blocs. Un îlot entre deux points passe inaperçu.
- **L'eau d'une source notée** garde 5 % de risque et ne se fait pas bouillir au feu de camp, ce qui effacerait sa marque.

## Corrigé en passant

`serveur::aubes_du_lieu` prenait la météo du lendemain pour la nuit en cours, de 6 h à minuit. `/survie meteo` aurait donc
contredit l'annonce d'une gelée. Un jour du calendrier va du lever au lever : la nuit qui vient est la sienne.

## Limites connues

- Module Météo coupé : ni pluie de la crue ni pluie douce ; les gelées restent.
- Module Cultures coupé : rouille, crue et ruches n'agissent plus sur les champs ; les pommes manquent encore.
- Le « seigle du nord » doit être mûr. Il faut donc le semer sur place, avec de la poudre d'os pour aller plus vite.
- Miel, épis et nuit en cours sont comptés par joueur, pas marqués sur l'objet : manger un autre miel compte aussi.
- La nuit en cours se perd à la déconnexion et à la mort.
- Une ruche prise au loin se reconnaît si le joueur l'a cassée lui-même pendant que la carte est ouverte.
- Le second petit reprend la robe de la mère, sans mélange avec l'autre parent.
- La vitesse se relit une fois par seconde : elle tient jusqu'à une seconde après la sortie du chemin ou de la boue.

## À essayer en jeu

Préparer chaque essai par `/survie saison fixer 1`, puis `/survie cartes poser <carte>` et `/survie cartes commencer`.

`/time set` remet l'horloge au jour 0 et recule le calendrier du mod : le faire avant `/survie saison fixer` et avant de
poser les cartes. Ensuite, avancer seulement, par `/time add`.

| Essai | Résultat attendu |
|---|---|
| `poser rouille`, champ de blé dehors, `/tick rate 200` quelques minutes | ★ Rien ne pousse, des places noircissent, message « La rouille a noirci… ». Champignons en cave et verrues poussent |
| Clic accroupi, main vide, sur ce blé ; poudre d'os | « la rouille du pays l'arrête » ; poudre refusée |
| `/give @s realistic_survival:ancient_grain_jar`, clic en l'air, puis sur une terre labourée chez soi | « Semez ce grain… », puis neuf plants, carte conjurée, relique reçue |
| `poser crue`, marcher sur l'herbe sous Y 66, puis sur des planches, puis en barque | ★ Ralenti, éclaboussures et message ; normal ; normal |
| Même carte, champ à Y 65 et champ à Y 70 ; pêcher | ★ Le bas pourrit, le haut pousse ; ★ deux prises par ferrage |
| `poser crue`, `/survie meteo` sur sept jours (`/time add 24000`) | Cinq jours de pluie sur sept |
| `poser foins`, rester à 3 blocs de fleurs par beau temps | ★ Son d'éternuement, message ; frapper aussitôt : « rater votre coup » |
| Même essai avec un zombie calme à 12 blocs, puis avec `realistic_survival:filter_mask` sur la tête | ★ Le zombie se tourne ; avec le masque, rien |
| Nid plein (`/setblock ~ ~ ~2 minecraft:bee_nest[honey_level=5]`) à 500 blocs, dans un biome neuf, bouteille vide, puis manger | ★ « Du miel d'un pays inconnu », puis carte conjurée |
| `/tp` en plein océan profond, en barque, `/time add` jusqu'au tic 11500 du jour, attendre, `/time add` jusqu'au tic 23990 du jour | ★ « Aucune terre à 200 blocs », puis carte conjurée au lever |
| `poser troubles`, `/tp ~ 160 ~` près d'une source d'eau, gourde vide ; revenir et boire | « prise à la source », ligne sur la gourde, « Gorgées encore à boire », puis conjurée |
| Cette gourde tendue à un feu de camp | Refus : « buvez-la telle quelle » |
| `poser tiques`, courir dans `minecraft:tall_grass` jambes nues, puis avec un pantalon | Piqûre et Faiblesse ; rien avec le pantalon. `/time add 48000` : « un jour de répit » |
| `poser gelees` ; lire le journal ; `/survie saison fixer` à la veille d'une nuit listée | « Gelée tardive demain » ; la nuit, `/survie meteo` montre 6 °C de moins |
| Seigle mûr (`/setblock … realistic_survival:rye[age=7]`) cassé dans une taïga à 500 blocs, ressemé chez soi | ★ « Un épi du nord », puis la voie avance à chaque semis |
| Feu de camp à Y 165, `/time add` jusqu'au tic 11900 du jour, attendre 13 000, puis `/time add` jusqu'au tic 23990 du jour | « Le feu de veille est pris », puis la voie est gagnée ; éteint : « s'est éteint » ; parti à plus de 48 blocs : « Vous avez quitté » |
| Le même avec un feu nu au briquet sur la pierre, `/weather rain` | ★ Il reprend dans la seconde ; un seau d'eau l'éteint pour de bon |
| `poser misesbas`, faire naître des veaux dehors, puis dans une étable tiède avec litière | ★ Un échec sur deux et mère blessée ; aucun échec dans l'étable |
| Berger d'un village à plus de 800 blocs, un échange | ★ Carte conjurée ; plus près : « Ce berger est du pays » |
| `poser ruches`, tige de melon mûre ; feuillage de chêne cassé vingt fois avec Butin | ★ Aucun fruit, aucune pomme, messages |
| Ruche habitée cassée au Toucher de soie à 900 blocs, posée en route puis chez soi | ★ Pose refusée en route ; carte conjurée chez soi |
| Deux abeilles de cerisaie en laisse, ramenées | ★ « Une abeille de la cerisaie », puis la voie avance à l'arrivée |
| `poser portees`, dix naissances de moutons | ★ Deux ou trois paires de petits, le second du même coloris que la mère |
| `poser seve`, vingt pousses de chêne | ★ Elles grandissent un peu plus vite, sans erreur au journal |
| `poser pluiedouce`, un jour et une nuit | ★ Sec le jour, pluie au coucher, sec au lever |
| La même, doublée (`poser pluiedouce toux`, `conjurer toux`), chaudron vide dehors depuis une minute, passer la nuit | ★ Plein au lever, eau de pluie |
| `poser etape`, marcher sur un chemin ; doublée, à cheval | ★ Plus rapide ; le cheval aussi |
| Quitter et revenir avec une piqûre, trois épis, un champ de grain ancien | Tout est gardé |
| Monde de l'alpha.4 | S'ouvre sans erreur, aucun effet sans carte |
