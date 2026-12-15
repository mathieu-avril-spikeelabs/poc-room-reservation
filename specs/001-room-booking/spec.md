# Spécification fonctionnelle : Réservation de salles de réunion

**Feature Branch**: `claude/intelligent-bohr-r7rilj`

**Created**: 2026-12-14

**Status**: Draft

**Input**: Description utilisateur : « Permettre à un utilisateur de réserver une salle de réunion sur un créneau donné (date, heure de début, heure de fin). Les salles ont un nom et une capacité. Une réservation est refusée si elle chevauche une réservation existante sur la même salle, ou si le nombre de participants dépasse la capacité de la salle. L'utilisateur peut consulter les réservations d'une salle pour une journée. »

## Clarifications

### Session 2026-12-15

- Q: Une réservation dont le début est déjà passé mais dont la fin ne l'est pas encore (par exemple 10:00–10:30 demandé à 10:12) doit-elle être refusée pour « créneau dans le passé » ? → A: Non, elle est acceptée : seul un créneau dont la fin est égale ou antérieure au moment de la demande est refusé ; le créneau en cours est réservable.
- Q: Que se passe-t-il pour une demande dont la date, les heures ou le nombre de participants ne peuvent pas être lus (format invalide, date inexistante comme le 2027-02-30, champ manquant) ? → A: Elle est rejetée comme demande illisible, avant tout motif de FR-007 (y compris « salle inconnue ») ; aucune réservation n'est créée (FR-012). Il en va de même d'une consultation dont la date ne peut pas être lue.

## Scénarios utilisateur et tests *(obligatoire)*

### User Story 1 - Réserver une salle sur un créneau libre (Priority: P1)

Un utilisateur choisit une salle, une date, une heure de début, une heure de fin (alignées sur
des tranches de 30 minutes) et indique le nombre de participants. Si la salle est libre sur ce
créneau et assez grande, la réservation est enregistrée et confirmée.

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
5. **Given** la salle « Atlas » sans réservation le 2027-01-15 après-midi, **When** l'utilisateur réserve Atlas ce jour-là de 14:30 à 16:00, **Then** la réservation est acceptée (début et fin alignés sur des tranches de 30 minutes).
6. **Given** la salle « Atlas » sans réservation le 2027-01-15 de 10:00 à 10:30, **When** l'utilisateur réserve Atlas de 10:00 à 10:30, **Then** la réservation est acceptée (durée minimale de 30 minutes).
7. **Given** le moment de la demande est le 2027-01-15 à 10:12 et la salle « Atlas » est libre de 10:00 à 10:30, **When** l'utilisateur réserve Atlas ce jour-là de 10:00 à 10:30, **Then** la réservation est acceptée (créneau en cours : sa fin n'est pas encore passée).

---

### User Story 2 - Refus des réservations invalides (Priority: P1)

Le système refuse toute réservation qui chevauche une réservation existante de la même salle,
dont le nombre de participants dépasse la capacité de la salle, ou dont les horaires ne sont pas
alignés sur des tranches de 30 minutes. Il indique à l'utilisateur un motif de refus unique et
explicite.

**Why this priority**: ces règles métier garantissent qu'une salle n'est jamais attribuée deux
fois ni surchargée ; une réservation acceptée à tort est pire qu'une absence de service.

**Independent Test**: avec une réservation existante d'Atlas de 10:00 à 11:00, tenter une
réservation de 10:30 à 11:30, une réservation de 12 participants (capacité 8) et une réservation
de 14:20 à 16:00 ; les trois sont refusées avec leur motif respectif et aucune n'est enregistrée.

**Acceptance Scenarios**:

1. **Given** une réservation d'Atlas le 2027-01-15 de 10:00 à 11:00, **When** l'utilisateur réserve Atlas le même jour de 10:30 à 11:30, **Then** la réservation est refusée avec le motif « créneau déjà réservé » et aucune réservation n'est créée.
2. **Given** une réservation d'Atlas le 2027-01-15 de 10:00 à 11:00, **When** l'utilisateur réserve Atlas de 09:00 à 12:00 (créneau englobant), **Then** la réservation est refusée avec le motif « créneau déjà réservé ».
3. **Given** une réservation d'Atlas le 2027-01-15 de 10:00 à 12:00, **When** l'utilisateur réserve Atlas de 10:30 à 11:30 (créneau inclus), **Then** la réservation est refusée avec le motif « créneau déjà réservé ».
4. **Given** la salle « Atlas » de capacité 8, **When** l'utilisateur réserve pour 9 participants sur un créneau libre, **Then** la réservation est refusée avec le motif « capacité dépassée » indiquant la capacité de la salle.
5. **Given** une demande dont l'heure de fin est égale ou antérieure à l'heure de début (par exemple 11:00 à 10:00), **When** l'utilisateur la soumet, **Then** elle est refusée avec le motif « créneau invalide ».
6. **Given** une demande portant sur une salle inexistante, **When** l'utilisateur la soumet, **Then** elle est refusée avec le motif « salle inconnue ».
7. **Given** la salle « Atlas » libre le 2027-01-15 après-midi, **When** l'utilisateur réserve Atlas de 14:20 à 16:00, **Then** la réservation est refusée avec le motif « horaires non alignés », qui rappelle que début et fin doivent tomber sur une tranche de 30 minutes (minutes à 00 ou 30).
8. **Given** la salle « Atlas » libre le 2027-01-15 matin, **When** l'utilisateur réserve Atlas de 10:00 à 10:45 (fin non alignée), **Then** la réservation est refusée avec le motif « horaires non alignés ».
9. **Given** une réservation d'Atlas (capacité 8) le 2027-01-15 de 10:00 à 11:00, **When** l'utilisateur réserve Atlas de 10:30 à 11:30 pour 12 participants, **Then** la réservation est refusée avec le seul motif « capacité dépassée » (prioritaire sur « créneau déjà réservé »).
10. **Given** le moment de la demande est le 2027-01-15 à 10:12 et la salle « Atlas » est libre toute la matinée, **When** l'utilisateur réserve Atlas ce jour-là de 09:00 à 10:00, **Then** la réservation est refusée avec le motif « créneau dans le passé » et aucune réservation n'est créée.
11. **Given** le moment de la demande est le 2027-01-15 à 10:00 exactement, **When** l'utilisateur réserve la salle « Atlas » ce jour-là de 09:30 à 10:00, **Then** la réservation est refusée avec le motif « créneau dans le passé » (une fin égale au moment de la demande est considérée comme passée).
12. **Given** la salle « Atlas » (capacité 8), **When** l'utilisateur soumet une demande pour Atlas à la date 2027-02-30 (date inexistante) de 10:00 à 11:00 pour 5 participants, **Then** la demande est rejetée comme demande illisible, aucun motif de FR-007 n'est indiqué et aucune réservation n'est créée.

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

1. **Given** des réservations d'Atlas le 2027-01-15 de 14:00 à 15:00, de 09:00 à 10:00 et de 11:00 à 12:30, et une le 2027-01-16, **When** l'utilisateur consulte Atlas pour le 2027-01-15, **Then** il voit exactement les trois réservations du 15, dans l'ordre 09:00, 11:00, 14:00, avec pour chacune l'heure de début, l'heure de fin et le nombre de participants.
2. **Given** aucune réservation d'Atlas le 2027-01-20, **When** l'utilisateur consulte Atlas pour cette date, **Then** il obtient une liste vide accompagnée d'un message indiquant qu'aucune réservation n'existe ce jour-là.
3. **Given** des réservations de la salle « Borée » le 2027-01-15, **When** l'utilisateur consulte Atlas pour cette date, **Then** les réservations de Borée n'apparaissent pas.
4. **Given** une salle inexistante, **When** l'utilisateur demande à consulter ses réservations, **Then** il reçoit le motif « salle inconnue ».

---

### Edge Cases

- Créneaux adjacents (fin de l'un = début de l'autre, par exemple 10:00–11:00 puis 11:00–12:00) : autorisés, ils ne constituent pas un chevauchement.
- Créneau englobant ou inclus dans une réservation existante : refusé pour chevauchement.
- Nombre de participants égal à la capacité : accepté ; nombre de participants nul ou négatif : refusé (« nombre de participants invalide »).
- Heure de fin égale ou antérieure à l'heure de début : refusée (« créneau invalide »). Un créneau ne pouvant pas franchir minuit, une fin à 00:00 est antérieure au début et donc refusée pour ce motif ; le dernier créneau possible d'une journée se termine à 23:30.
- Début non aligné (par exemple 14:20) ou fin non alignée (par exemple 10:45) : refusé (« horaires non alignés »).
- Durée de 30 minutes exactement (par exemple 10:00–10:30) : acceptée, c'est la durée minimale ; aucune durée plus courte n'est possible puisque début et fin sont alignés et que la fin doit suivre le début.
- Créneau dont la fin est égale ou antérieure au moment de la demande (par exemple 09:00–10:00 demandé à 10:12, ou un jour précédent) : refusé (« créneau dans le passé »). Créneau en cours, dont le début est passé mais pas la fin (par exemple 10:00–10:30 demandé à 10:12) : accepté s'il satisfait les autres règles.
- Demande illisible (FR-012) : date inexistante (2027-02-30) ou mal écrite, heure mal écrite (25:00, 24:00, 9:00), nombre de participants qui n'est pas un nombre (« abc »), champ manquant : rejetée comme demande illisible, avant tout motif de FR-007, même si la salle est inconnue. En revanche, une heure bien écrite mais non alignée (10:45) est lisible (« horaires non alignés »), et un nombre non entier (2,5) est lisible mais refusé comme « nombre de participants invalide ». Une consultation dont la date est absente ou illisible est rejetée de la même façon.
- Plusieurs motifs de refus applicables à une même demande : le système indique UN seul motif, le premier applicable dans l'ordre de priorité défini par FR-007. Exemples : 14:20 à 14:20 → « créneau invalide » (et non « horaires non alignés ») ; chevauchement et capacité dépassée → « capacité dépassée » ; salle inconnue avec des horaires non alignés → « salle inconnue ».

## Exigences *(obligatoire)*

### Functional Requirements

- **FR-001**: Le système DOIT disposer d'un ensemble de salles, chacune identifiée par un nom unique et dotée d'une capacité (nombre entier de personnes, strictement positif).
- **FR-002**: Les utilisateurs DOIVENT pouvoir demander la réservation d'une salle en indiquant la salle, la date, l'heure de début, l'heure de fin et le nombre de participants.
- **FR-003**: Le système DOIT refuser une réservation dont le créneau chevauche celui d'une réservation existante sur la même salle. Deux créneaux d'une même salle et d'une même date se chevauchent si et seulement si le début de l'un est strictement antérieur à la fin de l'autre et réciproquement.
- **FR-004**: Le système DOIT refuser une réservation dont le nombre de participants est strictement supérieur à la capacité de la salle.
- **FR-005**: Le système DOIT refuser une réservation dont l'heure de fin n'est pas strictement postérieure à l'heure de début, dont le nombre de participants n'est pas un entier strictement positif, ou qui porte sur une salle inconnue.
- **FR-006**: Le système DOIT refuser une réservation dont la fin est égale ou antérieure au moment de la demande. Un créneau en cours (début passé, fin future) n'est pas considéré comme passé et reste réservable.
- **FR-007**: Lorsqu'une demande lisible (voir FR-012) est refusée, le système DOIT n'enregistrer aucune réservation et DOIT indiquer à l'utilisateur un seul motif de refus compréhensible : le premier applicable dans l'ordre de priorité suivant :
  1. salle inconnue ;
  2. créneau invalide ;
  3. horaires non alignés (le motif rappelle que début et fin doivent tomber sur une tranche de 30 minutes, minutes à 00 ou 30) ;
  4. nombre de participants invalide ;
  5. créneau dans le passé ;
  6. capacité dépassée ;
  7. créneau déjà réservé.
- **FR-008**: Lorsqu'une réservation est acceptée, le système DOIT l'enregistrer et confirmer à l'utilisateur la salle, la date, les heures de début et de fin et le nombre de participants.
- **FR-009**: Les utilisateurs DOIVENT pouvoir consulter, pour une salle et une date données, la liste des réservations de cette salle ce jour-là, triée par heure de début croissante, avec pour chacune l'heure de début, l'heure de fin et le nombre de participants.
- **FR-010**: Une réservation DOIT commencer et se terminer le même jour calendaire.
- **FR-011**: Le système DOIT refuser une réservation dont l'heure de début ou l'heure de fin ne tombe pas sur une tranche de 30 minutes (minutes égales à 00 ou 30). La durée minimale d'une réservation est donc de 30 minutes. Exemple : 14:30 → 16:00 est accepté ; 14:20 → 16:00 est refusé.
- **FR-012**: Une demande dont la date, les heures ou le nombre de participants ne peuvent pas être lus (format invalide, date inexistante, champ manquant) DOIT être rejetée comme demande illisible, avant tout motif de FR-007 ; aucune réservation n'est enregistrée. Une demande de consultation (FR-009) dont la date ne peut pas être lue est rejetée de la même façon. Un nombre de participants lisible mais non entier ou non strictement positif relève du motif « nombre de participants invalide » (FR-005), et une heure lisible mais non alignée du motif « horaires non alignés » (FR-011).

### Key Entities

- **Salle** : espace de réunion réservable. Attributs : nom (unique), capacité (nombre maximal de participants).
- **Réservation** : occupation d'une salle sur un créneau. Attributs : salle concernée, date, heure de début, heure de fin (toutes deux alignées sur une tranche de 30 minutes), nombre de participants. Une salle possède zéro ou plusieurs réservations ; une réservation concerne exactement une salle.

## Success Criteria *(obligatoire)*

### Measurable Outcomes

- **SC-001**: 100 % des demandes qui chevauchent une réservation existante de la même salle, dépassent sa capacité ou ont des horaires non alignés sur une tranche de 30 minutes sont refusées, vérifié par l'ensemble des scénarios d'acceptation et des cas limites ci-dessus.
- **SC-002**: 100 % des demandes valides sont acceptées. Une demande est valide si elle porte sur une salle connue, que sa fin est strictement postérieure à son début le même jour, que son début et sa fin sont alignés sur une tranche de 30 minutes (minutes à 00 ou 30), que son nombre de participants est un entier strictement positif ne dépassant pas la capacité, que sa fin est postérieure au moment de la demande et que le créneau est libre.
- **SC-003**: 100 % des refus de demandes lisibles indiquent exactement un motif, issu de la liste de FR-007, qui est le premier applicable dans l'ordre de priorité, et qui désigne l'élément de la demande à corriger ; 100 % des demandes illisibles sont rejetées comme telles (FR-012) sans qu'aucune réservation soit créée.
- **SC-004**: La consultation d'une journée affiche exactement les réservations de la salle et de la date demandées, sans omission ni intrus, dans l'ordre chronologique.

## Assumptions

- Les salles sont prédéfinies (fournies au démarrage du système) ; la création, la modification et la suppression de salles sont hors périmètre de cette fonctionnalité.
- L'annulation et la modification d'une réservation sont hors périmètre de cette fonctionnalité et feront l'objet d'une spécification ultérieure.
- Aucune authentification ni gestion des droits n'est requise : tout utilisateur peut réserver et consulter toutes les salles. L'identité de l'auteur d'une réservation n'est pas enregistrée.
- Tous les horaires sont exprimés dans un fuseau horaire unique, celui du lieu où se trouvent les salles. Ils sont saisis en heures et minutes et ne sont acceptés que s'ils sont alignés sur une tranche de 30 minutes (FR-011).
- Aucune contrainte d'horaires d'ouverture ni de durée maximale de réservation n'est imposée, au-delà du fait que le créneau doit tenir dans une même journée (FR-010) ; la durée minimale de 30 minutes découle de FR-011.
- Le POC fonctionne avec un seul utilisateur à la fois ; la gestion des demandes simultanées est hors périmètre.
