# Revue : la lave ne se transporte pas (14/12/2026)

Règle (cahier §8.5, décision de Kolann du 14/12/2026) : le seau vide ne ramasse plus la lave, ni à
une source, ni dans un chaudron de lave, ni par un distributeur. Créatif libre. Message :
« Le seau fondrait au contact de la lave. »

Code : `src/jeu/lave.rs` (nouveau) ; hooks `fill_bucket`, `dispenser_acts` et `right_click_block`
dans `src/lib.rs` ; correction voisine dans `src/jeu/eau.rs` (`eau_visee`).

Pas de dépôt Git : les constats corrigés sont décrits par le changement du code, pas par un commit.

## Trois revues adverses

Trois relecteurs indépendants (factorisation et fonctionnel, ergonomie, cybersécurité) ont lu le
code, pas la conclusion de l'auteur. Aucun bloquant.

| # | Revue | Gravité | Constat | Suite |
|---|---|---|---|---|
| F1 | fonctionnel | majeur | Le client refusait le clic avec ses propres réglages ; un serveur qui coupe la règle (module température) et un client qui la garde se contredisent (réglages non synchronisés, G-C1) | Corrigé : le refus côté client est retiré, seul le serveur décide (`fill_bucket`, `right_click_block` côté serveur). L'essai en jeu montre qu'aucun seau fantôme n'apparaît côté client |
| F2 | fonctionnel, cyber | majeur / mineur | Seul `minecraft:bucket` est reconnu ; le seau vide d'un autre mod prend la lave | Écarté, limite écrite dans `lave.rs` et le cahier : le mod se joue seul ; un tag d'objets sera ajouté si un mod de seaux est visé |
| F3 | fonctionnel | mineur | Lancer de rayon recopié d'`eau_visee` dans `lave_visee` | Corrigé de fait : `lave_visee` est retiré avec le refus côté client (F1) |
| F3 b | fonctionnel | mineur | `eau_visee` traversait une source de lave et notait l'eau située derrière, alors que le jeu s'arrête à la première source | Corrigé dans `eau.rs` : une source d'un autre fluide arrête la visée |
| F4 | fonctionnel | mineur | Message envoyé à deux endroits (`lave.rs` et `lib.rs`) | Corrigé : `chaudron_refuse` et `seau_refuse` préviennent le joueur eux-mêmes (`prevenir`) |
| F5 | fonctionnel | mineur | `h.player` résolu deux fois ; commentaire de tête de `right_click_block` décalé | Corrigé |
| F6 | fonctionnel, cyber | mineur | Portée et forme du rayon client plus larges que le jeu | Sans objet après F1 |
| F7 | fonctionnel, cyber | mineur | `distributeur` lisait le fluide sans vérifier que le chunk est chargé | Corrigé : face à un bloc non chargé, le distributeur rate |
| C1 | cyber | mineur | `acting_player()` absent : la règle ne s'applique pas | Écarté : la doc du hook garantit le joueur pour un clic de joueur ; sans joueur, le niveau n'est pas connu. Les distributeurs passent par `dispenser_acts` |
| C2 | cyber | info | Commandes, mods tiers déplaçant des fluides hors `BucketItem` non couverts | Écarté : hors de la règle (commandes d'opérateur, mod seul) |
| E1 | ergonomie | majeur (à vérifier) | Le message n'apparaissait peut-être pas si le client annulait le clic | Sans objet après F1 ; vérifié en jeu : le message s'affiche à la source et au chaudron |
| E2 | ergonomie | mineur | Cahier : « le seau vide ne reprend plus rien » et « le four perd son combustible » inexacts | Corrigé dans le cahier : « ne reprend plus de lave », les seaux pleins brûlent encore une fois, le seau prend toujours l'eau, le lait et la neige poudreuse |
| E3 | ergonomie | mineur | Distributeur : le raté ne dit pas pourquoi | Corrigé dans le cahier : « le seau reste dans le distributeur » |
| E4 | ergonomie | mineur | Un seau de fer ne fond pas à la température de la lave | Écarté : message choisi avec Kolann ; « Le seau ne résisterait pas à la lave » reste l'alternative si Kolann le préfère |
| E6 | ergonomie | mineur | `/survie chaleur` pourrait citer la lave parmi les sources | Reporté, hors de ce lot |
| T | fonctionnel | mineur | `lave.rs` n'a pas de test unitaire | Écarté : chaque fonction lit le jeu (fluide, bloc, mode) ; couvert par l'essai en jeu ci-dessous |

## Essai en jeu (14/12/2026, instance `essai-realistic-survival`, mod seul)

| Cas | Résultat |
|---|---|
| Survie, seau vide sur une source de lave | Refus, « Le seau fondrait au contact de la lave. », la lave reste, aucun seau de lave dans l'inventaire du client |
| Survie, seau vide sur un chaudron de lave | Refus, même message, chaudron toujours plein, inventaire inchangé |
| Distributeur à seau vide face à une source, alimenté | Le seau reste dans le distributeur, la lave reste |
| Créatif, seau vide sur la source | Le seau prend la lave (règle libre en créatif) |

`cargo test --lib` : 155 réussis, 2 ignorés. `cargo clippy --all-targets` : propre.
