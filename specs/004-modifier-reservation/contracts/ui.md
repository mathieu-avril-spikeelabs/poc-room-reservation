# Contrat de l'interface : modification d'une réservation

**Fonctionnalité** : `specs/004-modifier-reservation` | **Plan** : [../plan.md](../plan.md)

Ce document complète le [contrat de l'écran de 003](../../003-booking-web-ui/contracts/ui.md), dont
rien n'est retiré. Les tests cherchent les éléments par ces libellés et ces rôles.

## 1. Éléments ajoutés

| Zone | Élément | Libellé visible / rôle | Exigences |
|------|---------|------------------------|-----------|
| Journée, colonne « Action » | `<button>` par ligne, avant « Annuler » | texte « Modifier », nom accessible « Modifier la réservation n° {n} » | FR-010 |
| Modification | `<form>` nommé par son titre `<h2>` | « Modifier la réservation n° {n} — salle {salle} » (numéro et salle en texte, non modifiables) | FR-010, US3-1 |
| Modification | `<input type="date">` | « Date », prérempli ; reçoit le focus à l'ouverture | FR-010, FR-014 |
| Modification | deux `<select>` | « Heure de début », « Heure de fin », préremplis, mêmes 49 options que le formulaire de réservation | FR-010 |
| Modification | `<input type="text" inputmode="numeric">` | « Nombre de participants », prérempli | FR-010 |
| Modification | `<button type="submit">` | « Enregistrer » ; pendant la demande : « Enregistrement en cours… », désactivé | FR-011, FR-014 |
| Modification | `<button type="button">` | « Renoncer à la modification » | FR-011, US3-3 |

Le formulaire est placé après la journée et avant les messages d'action. Il n'existe que si une
modification est ouverte. Certains libellés existent aussi hors de ce formulaire : les tests
cherchent dans le formulaire (`within`).

## 2. Disponibilité des contrôles

| Situation | « Modifier » | « Annuler » | Formulaire de modification | Autres contrôles |
|-----------|--------------|-------------|----------------------------|------------------|
| Aucune modification ouverte | actifs | actifs | absent | actifs |
| Modification ouverte | désactivés | actifs | actif | actifs |
| Demande en cours (réserver, annuler, modifier) | désactivés | désactivés | désactivé | désactivés |

Changer la salle ou la date **de la vue** ferme la modification. Changer la date **dans** la
modification ne change pas la vue.

## 3. Messages d'action ajoutés

| Situation | Texte | Rôle |
|-----------|-------|------|
| Modification acceptée | « Réservation n° {n} modifiée : salle {salle}, le {date}, de {début} à {fin}, pour {participants} participant(s). » | `status` |
| Modification refusée | `message` du système, tel quel | `alert` |
| Modification injoignable | « Le système de réservation est injoignable : la modification n'a pas pu être confirmée. Vérifiez la journée avant de réessayer. » | `alert` |

Les valeurs du premier message sont celles renvoyées par le système.
