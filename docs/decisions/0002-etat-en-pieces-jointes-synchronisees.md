# 0002 — Garder l'état dans des pièces jointes synchronisées, calculées par le serveur

- **État** : acceptée
- **Date** : 2026-12-13
- **Décideurs** : Claude (principe 3 du document de conception validé par Kolann)

## Contexte

Il faut garder l'état du joueur, du calendrier, des bêtes et des cultures dans la sauvegarde, et
montrer au client ce qu'il doit afficher, en solo comme sur un serveur.

## Options considérées

1. **Pièces jointes (`AttachmentType`) avec codec et `sync: true`** : sauvegarde et synchronisation
   faites par Horizon, en fin de tick, aux seuls joueurs concernés ; le format suit le codec (pas de
   mise à jour partielle).
2. **Fichiers du mod (`world_data_files`) + charges utiles typées** : contrôle total ; il faut écrire la
   sauvegarde, le chargement et l'envoi soi-même.
3. **Calcul en double (serveur et client)** : pas de réseau ; deux résultats qui divergent.

## Choix

Option 1. Le serveur calcule, le client lit. Les états sont petits (une vingtaine de nombres), le coût
de la synchronisation complète est négligeable.

## Conséquences

- Chaque format porte un numéro de version ; un format inconnu redonne la valeur par défaut.
- Un client sans le mod ne reçoit rien (le canal `horizon:attachment_sync` est optionnel).
- Les données des bêtes et des cultures ne sont pas synchronisées : le client n'en a pas besoin.
- Depuis le lot « cartes » (27/12/2026), les pièces d'un joueur que le client affiche sont des `OwnerAttachmentType` :
  même identifiant et même codec, mais envoyées au seul client de ce joueur, pas à ceux qui le voient.
