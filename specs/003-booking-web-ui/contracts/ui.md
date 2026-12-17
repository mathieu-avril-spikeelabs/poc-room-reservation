# Contrat de l'interface : écran unique « Réservation de salles »

**Fonctionnalité** : `specs/003-booking-web-ui` | **Plan** : [../plan.md](../plan.md)

Ce document fixe ce que l'utilisateur voit et ce que les tests de composants recherchent : rôles
ARIA, libellés visibles et textes produits par l'interface. Les tests s'appuient **uniquement**
sur ces libellés et rôles (requêtes `getByLabelText`, `getByRole`), ce qui vérifie FR-014. Les
textes de refus ne figurent pas ici : ils sont fournis par le système et affichés tels quels
(FR-009).

L'interface est en français (FR-014). Tous les contrôles sont des éléments HTML natifs
(`<select>`, `<input>`, `<button>`, `<table>`), utilisables au clavier sans code spécifique.

## 1. Structure de l'écran

| Zone | Élément | Libellé visible / rôle | Exigences |
|------|---------|------------------------|-----------|
| En-tête | `<h1>` | « Réservation de salles » | FR-014 |
| Choix | `<select>` | « Salle » ; une option par salle, texte « {nom} ({capacité} places) », dans l'ordre fourni | FR-001, FR-002, US1-1 |
| Choix | `<input type="date">` | « Date » ; valeur initiale = date du jour | FR-003, US1-2 |
| Journée | `<h2>` | « Réservations du {date} — {salle} » | FR-004 |
| Journée | `<table>` | colonnes « N° », « Début », « Fin », « Participants », « Action » ; une ligne par réservation, dans l'ordre fourni | FR-004, US1-3 |
| Journée | `<button>` par ligne | « Annuler la réservation n° {n} » (nom accessible ; texte visible « Annuler ») | FR-007 |
| Journée | `<p role="status">` | état de la journée (§2) | FR-005, FR-011 |
| Confirmation | `<div role="group">` | « Annuler la réservation n° {n} ({début}–{fin}) ? » + boutons « Confirmer l'annulation » et « Renoncer » ; focus sur « Renoncer » ; `Échap` = « Renoncer » | FR-007, US3-1, US3-2 |
| Réserver | `<form>` | titre « Nouvelle réservation » | FR-006 |
| Réserver | `<select>` | « Heure de début » : « non choisi » puis 00:00 … 23:30 (49 options) | FR-015, US4-3 |
| Réserver | `<select>` | « Heure de fin » : mêmes options, sans filtrage | FR-015, FR-010 |
| Réserver | `<input type="text" inputmode="numeric">` | « Nombre de participants » | FR-006, FR-010 |
| Réserver | `<button type="submit">` | « Réserver » ; pendant la demande : « Réservation en cours… », désactivé | FR-006, FR-013 |
| Message | `<div role="alert">` (refus, indisponibilité) ou `<div role="status">` (confirmation) | un seul message d'action à la fois (§3) | FR-008, FR-009, FR-011, FR-012 |

Pendant une demande de réservation ou d'annulation, tous les contrôles (choix, formulaire,
boutons d'annulation) sont désactivés (plan.md, point P3).

## 2. États de la journée et de la liste des salles

| Situation | Texte affiché |
|-----------|---------------|
| Salles en cours de chargement | « Chargement des salles… » |
| Salles injoignables | « Le système de réservation est injoignable : impossible d'afficher la liste des salles. » + bouton « Réessayer » ; ni liste de salles, ni journée affichées (US4-9) |
| Journée en cours de chargement | « Chargement… » |
| Journée vide | « Aucune réservation pour cette salle ce jour-là. » (US1-4, FR-005) |
| Journée refusée par le système | le `message` fourni par le système |
| Journée injoignable | « Le système de réservation est injoignable : impossible d'afficher les réservations. » + bouton « Réessayer » |
| Journée injoignable après une action acceptée | « La vue de la journée n'a pas pu être mise à jour : le système de réservation est injoignable. » + bouton « Réessayer » |

## 3. Messages d'action

| Situation | Texte | Rôle |
|-----------|-------|------|
| Réservation acceptée | « Réservation n° {n} confirmée : salle {salle}, le {date}, de {début} à {fin}, pour {participants} participant(s). » | `status` |
| Annulation acceptée | « Réservation n° {n} annulée : salle {salle}, le {date}, de {début} à {fin}, pour {participants} participant(s). » | `status` |
| Refus (réservation ou annulation) | `message` du système, tel quel | `alert` |
| Réservation injoignable | « Le système de réservation est injoignable : la réservation n'a pas pu être confirmée. Vérifiez la journée avant de réessayer. » | `alert` |
| Annulation injoignable | « Le système de réservation est injoignable : l'annulation n'a pas pu être confirmée. Vérifiez la journée avant de réessayer. » | `alert` |

Les valeurs `{n}`, `{salle}`, `{date}`, `{début}`, `{fin}`, `{participants}` sont celles de la
réservation **renvoyée par le système** (FR-008). Les dates sont affichées au format du système
(`YYYY-MM-DD`), les heures au format `HH:MM`.

Les messages d'indisponibilité ne contiennent jamais le mot « refus » ni un motif de refus
(US4-8 : « distinct de tout motif de refus »).
