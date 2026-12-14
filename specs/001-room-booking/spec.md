# Spécification fonctionnelle : Réservation de salles de réunion

**Feature Branch**: `claude/intelligent-bohr-r7rilj`

**Created**: 2026-12-14

**Status**: Draft

**Input**: Description utilisateur : « Permettre à un utilisateur de réserver une salle de réunion sur un créneau donné (date, heure de début, heure de fin). Les salles ont un nom et une capacité. Une réservation est refusée si elle chevauche une réservation existante sur la même salle, ou si le nombre de participants dépasse la capacité de la salle. L'utilisateur peut consulter les réservations d'une salle pour une journée. »

## Scénarios utilisateur et tests *(obligatoire)*

### User Story 1 - Réserver une salle sur un créneau libre (Priority: P1)

Un utilisateur choisit une salle, une date, une heure de début, une heure de fin et indique le
nombre de participants. Si la salle est libre sur ce créneau et assez grande, la réservation est
enregistrée et confirmée.

**Why this priority**: c'est la raison d'être du produit ; sans création de réservation, aucune
autre fonctionnalité n'a de sens.

**Independent Test**: avec une salle « Atlas » de capacité 8 et aucune réservation, réserver
Atlas le 2027-01-15 de 10:00 à 11:00 pour 5 participants ; la réservation est confirmée et
enregistrée.

**Acceptance Scenarios**:

1. **Given** la salle « Atlas » (capacité 8) sans réservation le 2027-01-15, **When** l'utilisateur réserve Atlas ce jour-là de 10:00 à 11:00 pour 5 participants, **Then** la réservation est acceptée et une confirmation reprenant salle, date, horaires et nombre de participants est affichée.
2. **Given** la salle « Atlas » (capacité 8), **When** l'utilisateur réserve pour exactement 8 participants sur un créneau libre, **Then** la réservation est acceptée (la capacité est une limite inclusive).
3. **Given** une réservation d'Atlas le 2027-01-15 de 10:00 à 11:00, **When** l'utilisateur réserve Atlas le même jour de 11:00 à 12:00, **Then** la réservation est acceptée (des créneaux qui se touchent ne se chevauchent pas).
4. **Given** une réservation d'Atlas le 2027-01-15 de 10:00 à 11:00, **When** l'utilisateur réserve la salle « Borée » sur le même créneau, **Then** la réservation est acceptée (le conflit ne concerne que la même salle).

---

### User Story 2 - Refus des réservations invalides (Priority: P1)

Le système refuse toute réservation qui chevauche une réservation existante de la même salle ou
dont le nombre de participants dépasse la capacité de la salle, et explique clairement le motif
du refus à l'utilisateur.

**Why this priority**: ces règles métier garantissent qu'une salle n'est jamais attribuée deux
fois ni surchargée ; une réservation acceptée à tort est pire qu'une absence de service.

**Independent Test**: avec une réservation existante d'Atlas de 10:00 à 11:00, tenter une
réservation de 10:30 à 11:30 et une réservation de 12 participants (capacité 8) ; les deux sont
refusées avec un motif explicite et aucune n'est enregistrée.

**Acceptance Scenarios**:

1. **Given** une réservation d'Atlas le 2027-01-15 de 10:00 à 11:00, **When** l'utilisateur réserve Atlas le même jour de 10:30 à 11:30, **Then** la réservation est refusée avec le motif « créneau déjà réservé » et aucune réservation n'est créée.
2. **Given** une réservation d'Atlas le 2027-01-15 de 10:00 à 11:00, **When** l'utilisateur réserve Atlas de 09:00 à 12:00 (créneau englobant) ou de 10:15 à 10:45 (créneau inclus), **Then** la réservation est refusée pour chevauchement.
3. **Given** la salle « Atlas » de capacité 8, **When** l'utilisateur réserve pour 9 participants sur un créneau libre, **Then** la réservation est refusée avec le motif « capacité dépassée » indiquant la capacité de la salle.
4. **Given** une demande dont l'heure de fin est égale ou antérieure à l'heure de début, **When** l'utilisateur la soumet, **Then** elle est refusée avec le motif « créneau invalide ».
5. **Given** une demande portant sur une salle inexistante, **When** l'utilisateur la soumet, **Then** elle est refusée avec le motif « salle inconnue ».

---

### User Story 3 - Consulter les réservations d'une salle pour une journée (Priority: P2)

L'utilisateur choisit une salle et une date et voit la liste des réservations de cette salle ce
jour-là, triée par heure de début, afin d'identifier les créneaux disponibles.

**Why this priority**: utile pour choisir un créneau libre avant de réserver, mais la
réservation reste possible sans cette vue (le système refuse les conflits).

**Independent Test**: avec trois réservations d'Atlas le 2027-01-15 (dont une saisie dans le
désordre) et une le 2027-01-16, consulter Atlas le 2027-01-15 ; seules les trois réservations du
jour apparaissent, triées par heure de début.

**Acceptance Scenarios**:

1. **Given** des réservations d'Atlas le 2027-01-15 à 14:00, 09:00 et 11:00, et une le 2027-01-16, **When** l'utilisateur consulte Atlas pour le 2027-01-15, **Then** il voit exactement les trois réservations du 15, dans l'ordre 09:00, 11:00, 14:00, avec pour chacune l'heure de début, l'heure de fin et le nombre de participants.
2. **Given** aucune réservation d'Atlas le 2027-01-20, **When** l'utilisateur consulte Atlas pour cette date, **Then** il obtient une liste vide accompagnée d'un message indiquant qu'aucune réservation n'existe ce jour-là.
3. **Given** des réservations de la salle « Borée » le 2027-01-15, **When** l'utilisateur consulte Atlas pour cette date, **Then** les réservations de Borée n'apparaissent pas.
4. **Given** une salle inexistante, **When** l'utilisateur demande à consulter ses réservations, **Then** il reçoit le motif « salle inconnue ».

---

### Edge Cases

- Créneaux adjacents (fin de l'un = début de l'autre) : autorisés, ils ne constituent pas un chevauchement.
- Créneau englobant ou inclus dans une réservation existante : refusé pour chevauchement.
- Nombre de participants égal à la capacité : accepté ; nombre de participants nul ou négatif : refusé (« nombre de participants invalide »).
- Heure de fin égale ou antérieure à l'heure de début : refusée (« créneau invalide »).
- Réservation à une date/heure de début déjà passée : refusée (« créneau dans le passé »).
- Plusieurs motifs de refus simultanés (ex. chevauchement et capacité dépassée) : la réservation est refusée et au moins un motif est indiqué ; les erreurs de saisie (créneau invalide, participants invalides, salle inconnue) sont signalées avant les conflits métier.
- Deux demandes concurrentes sur le même créneau de la même salle : une seule peut être acceptée.

## Exigences *(obligatoire)*

### Functional Requirements

- **FR-001**: Le système DOIT disposer d'un ensemble de salles, chacune identifiée par un nom unique et dotée d'une capacité (nombre entier de personnes, strictement positif).
- **FR-002**: Les utilisateurs DOIVENT pouvoir demander la réservation d'une salle en indiquant la salle, la date, l'heure de début, l'heure de fin et le nombre de participants.
- **FR-003**: Le système DOIT refuser une réservation dont le créneau chevauche celui d'une réservation existante sur la même salle. Deux créneaux d'une même salle et d'une même date se chevauchent si et seulement si le début de l'un est strictement antérieur à la fin de l'autre et réciproquement.
- **FR-004**: Le système DOIT refuser une réservation dont le nombre de participants est strictement supérieur à la capacité de la salle.
- **FR-005**: Le système DOIT refuser une réservation dont l'heure de fin n'est pas strictement postérieure à l'heure de début, dont le nombre de participants n'est pas un entier strictement positif, ou qui porte sur une salle inconnue.
- **FR-006**: Le système DOIT refuser une réservation dont le début est antérieur au moment de la demande.
- **FR-007**: Lorsqu'une réservation est refusée, le système DOIT n'enregistrer aucune réservation et DOIT indiquer à l'utilisateur un motif de refus compréhensible parmi : salle inconnue, créneau invalide, nombre de participants invalide, créneau dans le passé, créneau déjà réservé, capacité dépassée.
- **FR-008**: Lorsqu'une réservation est acceptée, le système DOIT l'enregistrer et confirmer à l'utilisateur la salle, la date, les heures de début et de fin et le nombre de participants.
- **FR-009**: Les utilisateurs DOIVENT pouvoir consulter, pour une salle et une date données, la liste des réservations de cette salle ce jour-là, triée par heure de début croissante, avec pour chacune l'heure de début, l'heure de fin et le nombre de participants.
- **FR-010**: Le système DOIT garantir qu'à aucun moment deux réservations acceptées d'une même salle ne se chevauchent, y compris en cas de demandes simultanées.
- **FR-011**: Une réservation DOIT commencer et se terminer le même jour calendaire.

### Key Entities

- **Salle** : espace de réunion réservable. Attributs : nom (unique), capacité (nombre maximal de participants).
- **Réservation** : occupation d'une salle sur un créneau. Attributs : salle concernée, date, heure de début, heure de fin, nombre de participants. Une salle possède zéro ou plusieurs réservations ; une réservation concerne exactement une salle.

## Success Criteria *(obligatoire)*

### Measurable Outcomes

- **SC-001**: 100 % des demandes qui chevauchent une réservation existante de la même salle ou dépassent sa capacité sont refusées, vérifié par l'ensemble des scénarios d'acceptation et des cas limites ci-dessus.
- **SC-002**: 100 % des demandes valides (salle connue, créneau libre, capacité respectée, créneau futur et cohérent) sont acceptées.
- **SC-003**: Chaque refus est accompagné d'un motif qui permet à l'utilisateur, sans aide extérieure, de comprendre pourquoi et de corriger sa demande.
- **SC-004**: Un utilisateur peut réserver une salle ou consulter le planning d'une journée en moins d'une minute.
- **SC-005**: La consultation d'une journée affiche exactement les réservations de la salle et de la date demandées, sans omission ni intrus, dans l'ordre chronologique.

## Assumptions

- Les salles sont prédéfinies (fournies au démarrage du système) ; la création, la modification et la suppression de salles sont hors périmètre de cette fonctionnalité.
- L'annulation et la modification d'une réservation sont hors périmètre de cette fonctionnalité et feront l'objet d'une spécification ultérieure.
- Aucune authentification ni gestion des droits n'est requise : tout utilisateur peut réserver et consulter toutes les salles. L'identité de l'auteur d'une réservation n'est pas enregistrée.
- Tous les horaires sont exprimés dans un fuseau horaire unique, celui du lieu où se trouvent les salles ; les heures sont saisies à la minute près.
- Aucune contrainte d'horaires d'ouverture ni de durée minimale/maximale de réservation n'est imposée, au-delà du fait que le créneau doit tenir dans une même journée.
- Conformément à la constitution (POC pédagogique), un seul utilisateur à la fois est le cas d'usage principal ; FR-010 couvre néanmoins l'intégrité en cas de demandes simultanées.
