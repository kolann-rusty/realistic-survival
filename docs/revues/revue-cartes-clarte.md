# Revue du lot « cartes » : clarté pour le joueur

Relecture d'ergonomie du lot entier, puis correction de ses 20 constats (1 bloquant, 6 majeurs, 10 moyens, 3 mineurs) sur la
branche `lot-cartes-clarte`. Aucun constat n'est écarté ; ce qui s'éloigne de la correction proposée est dit dans le tableau.
Le code est vérifié par `cargo test` et `horizon-mod check` ; **rien n'a été essayé en jeu** (liste plus bas).

| Constat | Commit | Ce qui change |
|---|---|---|
| C1. Le lieu du défi disparaît alors que la boussole est reliée | `c3a7703` | Le lieu et « Vous approchez » demandent une boussole reliée à une magnétite qui existe, où que soit le lit. Les 64 blocs ne décident plus que de ce que le présage donne, et la consigne les dit. La maison est la magnétite dès la première seconde de jeu ; cassée, le lit la remplace. `/survie boussole` suit la même règle |
| C2. La grippe prise dans un sac bien chaud | `887ce81` | Il faut une nuit sous 8 °C et un corps sous 36,5 °C au réveil. Carte et message corrigés |
| C3. Les bêtes ramenées à l'appât ne comptent pas | `c05e6b4` | Les deux cartes disent « en laisse, montées ou en barque ». La règle ne change pas |
| C4. Des défis gagnés sans le geste écrit | `c17edf6`, `fd4e223` | Six voies demandent leur geste : voir plus bas |
| C5. Des gestes attendus écrits nulle part | `ee69461` | Le clic droit est écrit pour la crue A, les tiques B, les rêves B, la toux A et la longue nuit A |
| C6. Les vents du midi, voie B | `2c71449` | 300 blocs entre deux feux. Un feu allumé est jugé où il est, même si le joueur s'en éloigne ; refusé, il dit pourquoi. Le refus cite aussi le ciel ouvert et la distance |
| C7. La ligne de la boussole efface les messages uniques | `0e067a0`, `7a7aa4d` | La ligne attend trois secondes après tout message du mod dans la barre d'action, avertissements du froid et de la soif compris ; « Vous approchez » passe dans la discussion |
| C8. « À la cave » veut dire plus de 8 blocs sous le sol | `d56a277` | La parade, le cor et le message du coffre le disent |
| C9. « À moins de 32 blocs de votre lit » est faux | `7487092` | « de votre magnétite (de votre lit si vous n'en avez pas) » |
| C10. La nuit bleue, voie B, tait trois conditions | `172d764` | Sac, aucun feu à 8 blocs, 36 °C au réveil sont écrits |
| C11. Conditions cachées des loups B et du mal du noir A | `7ec4357` | « Jeter au sol, la nuit tombée » et « à ciel ouvert ». Textes seuls : une aube manquée sous un toit ne dit toujours rien |
| C12. La gourde doit être vide | `a1060a4` | Les deux voies disent « une gourde vide » ; une gourde complétée à une source du défi répond « Videz d'abord votre gourde » |
| C13. La parade du mal du bois prive du feu de camp demandé | `6dc89d4` | La parade dit de garder quelques bûches. La recette du feu de camp ne change pas |
| C14. Aux rangs II et III, le texte contredit la barre | `286aa92` | L'onglet Défi renvoie aux barres dès le rang II, seulement si une voie demande vraiment plus. La glacière dit son nombre de jours |
| C15. Module coupé, cartes tirées quand même | `9169199` | Table `BESOINS` (`domaine/cartes.rs`) : 29 cartes nomment leurs modules et ne se tirent pas s'ils manquent. Une carte déjà en jeu, ou posée par un opérateur, n'est pas retirée |
| C16. Trop de lignes au changement de saison | `449ef77` | Une seule ligne pour les cartes qui partent ; le bilan et les vivres viennent une minute après |
| C17. La fiole n'est pas dans le chaudron | `468509a` | La carte parle du coffre marqué, et le message dit « Aucun coffre à fouiller ici » |
| C18. Le bandeau du vagabond n'existe pas en jeu | `5941045` | Chaque vagabond vaincu au bon endroit laisse son bandeau. C'est la victoire qui fait avancer le défi, pas le ramassage : la carte dit « il laisse son bandeau » |
| C19. Faveur seule, doublement impossible | `d120f5c` | Sans épreuve dans sa main, la faveur affiche « Aucune épreuve cette saison : la faveur reste simple » dans les deux onglets |
| C20. Anglais incohérent entre carte et message | `d94da3f` | Les messages reprennent les noms des cartes. Deux textes hors des cartes disent encore « barn » (litière, naissances d'hiver) |

## C4 : les gestes demandés

| Voie | Geste | Détails |
|---|---|---|
| Les mouches B | 12 sels mis dans un tonneau, chez soi | Tonneau du jeu, ou sel versé dans le tonneau du mod pour une salaison ou un fromage |
| La moisissure A | 12 sels rangés dans des coffres ou des tonneaux, chez soi | Même compte |
| La moisissure B | 8 soufres brûlés dans un foyer ou un feu de camp allumé, chez soi | Si la toux des étables court aussi, un feu près des bêtes sert d'abord l'étable |
| La sécheresse B | 8 glaces posées à moins de 8 blocs d'une terre labourée | Elles fondent en 10 s sans laisser d'eau, qui emporterait les semis |
| Le mal du noir B | 8 lianes lumineuses à moins de 8 blocs du lit | Une baie plantée là luit aussitôt ; le compte est celui des lianes qui luisent |
| Le mal du troupeau B | 8 soufres passés sur les bêtes, à moins de 64 blocs de chez soi | Un soufre par clic droit ; plusieurs sur la même bête comptent |

- Une ressource gardée d'avant le présage compte : il n'est plus demandé d'être passé à la grotte ou au biome. Une glace prise
  ailleurs que dans un pays froid compte donc aussi.
- Le sel se compte de l'ouverture à la fermeture du coffre : celui qu'on y met avance le défi, celui qu'on reprend le fait
  reculer. Du sel déjà rangé avant le présage est à sortir puis à ranger de nouveau.
- Un grand coffre ouvert au même moment par ses deux moitiés, par deux joueurs, peut compter deux fois le même sel.

## À voir en jeu

| Essai | Résultat attendu |
|---|---|
| Magnétite à 80 blocs du lit, boussole reliée, puis dormir dans un lit de village en route | Le carnet garde la direction du défi ; « Vous approchez » se dit dans la discussion |
| Quitter puis revenir dans ce village | Les directions partent toujours de la magnétite |
| `/survie cartes poser mouches`, 12 sels dans un tonneau chez soi, le refermer | « Sel rangé : … », puis la carte se conjure ; 12 sels dans le sac ne font rien |
| `/survie cartes poser moisissure`, 8 soufres sur un feu de camp allumé chez soi | « Le soufre brûle : 1 sur 8 » ; aucun bloc de soufre posé contre le feu |
| `/survie cartes poser secheresse`, glace près d'un champ, puis loin | Elle disparaît en 10 s et compte ; loin, le message donne les 8 blocs |
| `/survie cartes poser noir`, 8 baies au plafond de la chambre | Chaque liane luit dans la seconde ; « … : 3 sur 8 » |
| `/survie cartes poser troupeau`, soufre en main sur une vache | Un soufre de moins, progrès dit ; rien d'autre ne se passe au clic |
| `/survie cartes poser vents`, feu de camp dans un creux, puis sur trois collines | Le refus au creux ; 1 sur 3, 2 sur 3, conjurée |
| Briquet sur un feu de camp éteint au sommet d'une colline | Il compte comme un feu posé |
| `/survie cartes poser neigeaveugle`, vaincre un vagabond en plaine enneigée | Le bandeau tombe à sa place |
| Passage de l'hiver au printemps | Une ligne « Avec la saison s'en vont », puis le bilan une minute après |
| `[nuit] compte = false`, tirer plusieurs mains d'hiver | Ni grippe ni engelures |
