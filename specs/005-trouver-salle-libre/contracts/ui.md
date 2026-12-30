# Contrat de l'interface : zone « Trouver une salle libre »

**Fonctionnalité** : `specs/005-trouver-salle-libre` | **Plan** : [../plan.md](../plan.md)

Ce document complète [celui de 003](../../003-booking-web-ui/contracts/ui.md), dont aucun libellé ni
texte ne change. Les tests de composants s'appuient uniquement sur les rôles et libellés ci-dessous.

## 1. Structure

La zone suit la vue de la journée dans l'ordre de lecture et de tabulation. Elle s'affiche à côté
sur un écran large, en dessous sinon. Comme la journée, elle apparaît une fois la liste des salles
chargée.

| Élément | Libellé visible / rôle | Exigences |
|---------|------------------------|-----------|
| `<h2>` | « Trouver une salle libre » ; nomme le formulaire | FR-006 |
| `<input type="date">` | « Date de la réunion » ; date du jour à l'ouverture | FR-006, US1-7 |
| `<select>` | « Début de la réunion » : « non choisi » puis 00:00 … 23:30 | FR-006 |
| `<select>` | « Fin de la réunion » : mêmes options, sans filtrage | FR-006 |
| `<input type="text" inputmode="numeric">` | « Participants à la réunion » | FR-006 |
| `<button type="submit">` | « Rechercher » ; pendant la recherche : « Recherche en cours… » | FR-006, FR-012 |
| `<h3>` | « Résultat pour le {date}, de {début} à {fin}, {n} participant(s) » ; présent dès qu'un résultat est affiché, même vide | FR-007 |
| `<ul>` | une ligne par salle, dans l'ordre fourni : « {nom} ({capacité} places) » | FR-007, US1-1 |
| `<button>` par salle | texte « Réserver », nom accessible « Réserver la salle {nom} » ; pendant sa demande : texte et nom « Réservation en cours… » | FR-008, FR-012 |
| `<p role="status">` | le `message` du système si le résultat est vide, tel quel | FR-005, FR-007 |
| `<div role="alert">` | refus ou indisponibilité (§2) | FR-011, FR-012 |

Aucun élément `status` ou `alert` n'est rendu quand il n'a rien à dire.

Pendant toute demande, quelle que soit la zone d'origine, tous les contrôles des deux zones sont
désactivés, y compris ceux du panneau de confirmation d'annulation et du formulaire de modification
(004) s'ils sont ouverts.

## 2. Messages

| Situation | Texte | Emplacement et rôle |
|-----------|-------|---------------------|
| Refus d'une recherche ou d'une réservation issue de la recherche | `message` du système, tel quel | zone de recherche, `alert` |
| Recherche injoignable | « Le système de réservation est injoignable : la recherche n'a pas pu aboutir. Vous pouvez la relancer. » | zone de recherche, `alert` |
| Réservation injoignable | « Le système de réservation est injoignable : la réservation de la salle {nom} n'a pas pu être confirmée. Vérifiez la journée du {date} pour cette salle avant de réessayer. » | zone de recherche, `alert` |
| Réservation acceptée | texte de 003 : « Réservation n° {n} confirmée : … » | message d'action de 003, `status` |
| Réservation acceptée, journée non relue | texte de 003 : « La vue de la journée n'a pas pu être mise à jour… » | zone de la journée |

Durée d'affichage : [data-model.md](../data-model.md) §3, transitions.
