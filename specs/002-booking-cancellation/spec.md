# Spécification fonctionnelle : Annulation d'une réservation

**Feature Branch**: `claude/affectionate-lovelace-2glc65`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Description utilisateur : « Permettre à un utilisateur d'annuler une réservation existante. Chaque réservation reçoit désormais un numéro de réservation unique, communiqué à l'utilisateur lorsqu'elle est acceptée et affiché pour chaque réservation lors de la consultation des réservations d'une salle pour une journée (évolution du comportement de la fonctionnalité 001, sans changer ses autres règles). L'annulation se fait à partir de ce numéro. Une réservation ne peut être annulée que si elle n'est pas encore terminée au moment de la demande. Un numéro inconnu est refusé avec un motif explicite. Une fois annulée, la réservation disparaît de la consultation et son créneau redevient immédiatement réservable. Hypothèse : en l'absence d'authentification (hors périmètre), toute personne connaissant le numéro peut annuler la réservation. »

**Fonctionnalité amendée** : [001 - Réservation de salles de réunion](../001-room-booking/spec.md). Cette
spécification fait évoluer FR-008 (confirmation) et FR-009 (consultation) de la fonctionnalité 001
en y ajoutant le numéro de réservation ; toutes les autres règles de 001 (motifs de refus, ordre
de priorité, alignement sur 30 minutes, demande illisible, tri de la consultation) restent
inchangées.

## Clarifications

### Session 2026-12-16

- Q: Le numéro de réservation doit-il être difficile à deviner, ou un numéro simple et prévisible (par exemple 1, 2, 3…) suffit-il ? → A: Un numéro prévisible est accepté (par exemple un entier croissant) ; le risque qu'un tiers annule une réservation en devinant son numéro est assumé et documenté.
- Q: Avec une annulation désignée par un numéro, qu'est-ce qu'une demande « sans numéro » (FR-009) ? → A: Une demande d'annulation qui n'indique aucun numéro (numéro absent ou vide) est une demande illisible (statut HTTP 400), rejetée avant tout motif de FR-008.
- Q: Comment traiter un numéro mal écrit (par exemple `007`, `abc`, `0`) ? → A: Il est traité comme une réservation inconnue (statut HTTP 404, motif « réservation inconnue ») ; une seule écriture désigne un numéro, si bien que `007` n'annule pas la réservation 7.
- Q: La numérotation survit-elle à un redémarrage du serveur ? → A: Non : conformément à l'hypothèse de persistance (stockage de 001), la numérotation repart à 1 au redémarrage du serveur, en même temps que les réservations disparaissent.

## Scénarios utilisateur et tests *(obligatoire)*

### User Story 1 - Recevoir et retrouver le numéro de sa réservation (Priority: P1)

Lorsqu'une réservation est acceptée, l'utilisateur reçoit, en plus de la confirmation habituelle,
un numéro de réservation qui l'identifie de façon unique. Ce numéro apparaît aussi pour chaque
réservation lorsqu'il consulte les réservations d'une salle pour une journée, ce qui lui permet
de le retrouver s'il ne l'a pas noté.

**Why this priority**: le numéro est le seul moyen de désigner la réservation à annuler ; sans
lui, l'annulation (US2) est impossible.

**Independent Test**: avec la salle « Atlas » libre, réserver Atlas le 2027-01-15 de 10:00 à 11:00
puis de 14:00 à 15:00 ; chaque confirmation contient un numéro, les deux numéros sont différents,
et la consultation d'Atlas pour le 2027-01-15 affiche chaque réservation avec le numéro reçu lors
de sa confirmation.

**Acceptance Scenarios**:

1. **Given** la salle « Atlas » (capacité 8) sans réservation le 2027-01-15, **When** l'utilisateur réserve Atlas ce jour-là de 10:00 à 11:00 pour 5 participants, **Then** la réservation est acceptée et la confirmation reprend la salle, la date, les horaires, le nombre de participants et indique un numéro de réservation.
2. **Given** une réservation d'Atlas le 2027-01-15 de 10:00 à 11:00 ayant reçu un numéro, **When** l'utilisateur réserve Atlas le même jour de 14:00 à 15:00, **Then** la nouvelle réservation reçoit un numéro différent du premier.
3. **Given** des réservations d'Atlas le 2027-01-15 de 14:00 à 15:00 puis de 09:00 à 10:00, **When** l'utilisateur consulte Atlas pour le 2027-01-15, **Then** il voit les deux réservations dans l'ordre 09:00, 14:00, chacune avec son heure de début, son heure de fin, son nombre de participants et le numéro communiqué lors de sa confirmation.
4. **Given** une réservation d'Atlas et une réservation de « Borée » sur le même créneau, **When** les deux sont acceptées, **Then** elles reçoivent des numéros différents (l'unicité vaut pour toutes les salles).
5. **Given** une demande de réservation refusée (par exemple « créneau déjà réservé »), **When** le refus est communiqué, **Then** aucun numéro de réservation n'est attribué ni indiqué.

---

### User Story 2 - Annuler une réservation à partir de son numéro (Priority: P1)

L'utilisateur indique le numéro d'une réservation qui n'est pas encore terminée. Le système
annule la réservation, le confirme, la retire de la consultation et rend son créneau
immédiatement réservable.

**Why this priority**: c'est l'objet de la fonctionnalité ; elle libère des salles qui seraient
sinon bloquées par des réunions qui n'auront pas lieu.

**Independent Test**: réserver Atlas le 2027-01-15 de 10:00 à 11:00, annuler cette réservation
avec son numéro, constater qu'elle n'apparaît plus dans la consultation d'Atlas pour le
2027-01-15, puis réserver de nouveau Atlas de 10:00 à 11:00 : la nouvelle réservation est
acceptée.

**Acceptance Scenarios**:

1. **Given** le moment de la demande est le 2027-01-14 à 16:00 et une réservation d'Atlas le 2027-01-15 de 10:00 à 11:00 pour 5 participants, **When** l'utilisateur demande l'annulation avec le numéro de cette réservation, **Then** l'annulation est acceptée et une confirmation reprenant le numéro, la salle, la date, les horaires et le nombre de participants de la réservation annulée est affichée.
2. **Given** des réservations d'Atlas le 2027-01-15 de 09:00 à 10:00 et de 10:00 à 11:00, **When** l'utilisateur annule celle de 10:00 à 11:00 puis consulte Atlas pour le 2027-01-15, **Then** il ne voit plus que la réservation de 09:00 à 10:00.
3. **Given** une réservation d'Atlas le 2027-01-15 de 10:00 à 11:00 qui vient d'être annulée, **When** l'utilisateur réserve Atlas le même jour de 10:00 à 11:00, **Then** la réservation est acceptée (le créneau est redevenu libre) et reçoit un numéro différent de celui de la réservation annulée.
4. **Given** le moment de la demande est le 2027-01-15 à 10:12 et une réservation d'Atlas ce jour-là de 10:00 à 11:00, **When** l'utilisateur demande son annulation, **Then** l'annulation est acceptée (réservation en cours : sa fin n'est pas encore passée).
5. **Given** une réservation d'Atlas et une réservation de Borée le 2027-01-15 de 10:00 à 11:00, **When** l'utilisateur annule celle d'Atlas, **Then** la réservation de Borée reste inchangée et apparaît toujours dans la consultation de Borée.

---

### User Story 3 - Refus des annulations impossibles (Priority: P2)

Le système refuse l'annulation d'une réservation inconnue ou déjà terminée, avec un motif unique
et explicite, sans rien modifier.

**Why this priority**: ces règles protègent l'historique des réunions passées et évitent une
fausse confirmation ; l'annulation nominale (US2) apporte toutefois déjà l'essentiel de la valeur.

**Independent Test**: demander l'annulation d'un numéro jamais attribué, puis celle d'une
réservation terminée ; les deux sont refusées avec leur motif respectif et la consultation est
inchangée.

**Acceptance Scenarios**:

1. **Given** aucune réservation ne porte un numéro donné, **When** l'utilisateur demande l'annulation avec ce numéro, **Then** l'annulation est refusée avec le motif « réservation inconnue » et aucune réservation n'est modifiée.
2. **Given** une réservation d'Atlas qui vient d'être annulée, **When** l'utilisateur demande de nouveau l'annulation avec le même numéro, **Then** l'annulation est refusée avec le motif « réservation inconnue ».
3. **Given** le moment de la demande est le 2027-01-15 à 11:20 et une réservation d'Atlas ce jour-là de 10:00 à 11:00, **When** l'utilisateur demande son annulation, **Then** l'annulation est refusée avec le motif « réservation terminée » et la réservation apparaît toujours dans la consultation d'Atlas pour le 2027-01-15.
4. **Given** le moment de la demande est le 2027-01-15 à 11:00 exactement et une réservation d'Atlas ce jour-là de 10:00 à 11:00, **When** l'utilisateur demande son annulation, **Then** l'annulation est refusée avec le motif « réservation terminée » (une fin égale au moment de la demande est considérée comme passée).
5. **Given** une demande d'annulation qui n'indique aucun numéro, **When** l'utilisateur la soumet, **Then** elle est rejetée comme demande illisible, sans motif de FR-008, et aucune réservation n'est modifiée.

---

### Edge Cases

- Réservation en cours (début passé, fin future, par exemple 10:00–11:00 annulée à 10:12) : annulable. Une fois annulée, son créneau redevient réservable selon les règles de 001 : à 10:12, 10:00–11:00, 10:00–10:30 ou 10:30–11:00 peuvent de nouveau être réservés, puisqu'un créneau en cours dont la fin n'est pas passée est réservable (FR-006 de 001).
- Réservation dont la fin est égale ou antérieure au moment de la demande (fin à 11:00 demandée à 11:00 ou plus tard, ou réservation d'un jour précédent) : refusée (« réservation terminée ») ; elle reste visible dans la consultation.
- Double annulation : la seconde demande avec le même numéro est refusée (« réservation inconnue »), une réservation annulée n'existant plus.
- Numéro jamais attribué, mal recopié ou appartenant à une réservation annulée : refusé (« réservation inconnue ») ; le système ne révèle pas si le numéro a existé.
- Demande d'annulation sans numéro (champ absent ou vide) : rejetée comme demande illisible (FR-009).
- Un numéro n'est jamais réattribué : après annulation puis nouvelle réservation du même créneau, l'ancien numéro reste inconnu et ne permet pas d'annuler la nouvelle réservation.
- Annulation d'une réservation adjacente à une autre (09:00–10:00 et 10:00–11:00) : seule la réservation désignée est retirée.
- Ordre des motifs : « réservation inconnue » est évalué en premier ; « réservation terminée » ne peut s'appliquer qu'à un numéro qui désigne une réservation existante.
- Les refus de réservation de 001 ne produisent aucun numéro ; les numéros ne sont attribués qu'aux réservations acceptées.

## Exigences *(obligatoire)*

### Functional Requirements

- **FR-001**: Le système DOIT attribuer à chaque réservation acceptée un numéro de réservation qui l'identifie de façon unique parmi toutes les réservations créées par le système, toutes salles confondues, y compris celles annulées depuis. Un numéro attribué ne DOIT jamais être réattribué à une autre réservation.
- **FR-002**: La confirmation d'une réservation acceptée (FR-008 de 001) DOIT indiquer, en plus des éléments déjà prévus, le numéro de réservation attribué. Aucun numéro n'est attribué ni indiqué lors d'un refus.
- **FR-003**: La consultation des réservations d'une salle pour une journée (FR-009 de 001) DOIT indiquer, pour chaque réservation, son numéro de réservation, en plus de l'heure de début, de l'heure de fin et du nombre de participants. Les autres règles de la consultation (réservations de la seule salle et de la seule date demandées, tri par heure de début croissante, motif « salle inconnue », date illisible) restent inchangées.
- **FR-004**: Les utilisateurs DOIVENT pouvoir demander l'annulation d'une réservation en indiquant uniquement son numéro de réservation.
- **FR-005**: Le système DOIT accepter une demande d'annulation si et seulement si le numéro désigne une réservation existante (non annulée) dont la fin est strictement postérieure au moment de la demande. Une réservation en cours (début passé, fin future) est donc annulable.
- **FR-006**: Lorsqu'une annulation est acceptée, le système DOIT supprimer la réservation et confirmer à l'utilisateur le numéro, la salle, la date, les heures de début et de fin et le nombre de participants de la réservation annulée.
- **FR-007**: Dès qu'une annulation est acceptée, la réservation annulée NE DOIT plus apparaître dans la consultation (FR-003) et NE DOIT plus être prise en compte dans la détection des chevauchements (FR-003 de 001) : une nouvelle demande de réservation sur tout ou partie de son créneau est évaluée comme si la réservation annulée n'avait jamais existé.
- **FR-008**: Lorsqu'une demande d'annulation lisible (voir FR-009) est refusée, le système NE DOIT modifier aucune réservation et DOIT indiquer un seul motif de refus compréhensible, le premier applicable dans l'ordre de priorité suivant :
  1. réservation inconnue (le numéro ne désigne aucune réservation existante, notamment parce qu'il n'a jamais été attribué ou que la réservation a déjà été annulée) ;
  2. réservation terminée (la fin de la réservation est égale ou antérieure au moment de la demande).
- **FR-009**: Une demande d'annulation qui n'indique pas de numéro de réservation (champ absent ou vide) DOIT être rejetée comme demande illisible, avant tout motif de FR-008 ; aucune réservation n'est modifiée.
- **FR-010**: Le système NE DOIT exiger aucune preuve d'identité pour annuler : toute personne qui indique le numéro d'une réservation annulable peut l'annuler.

### Key Entities

- **Réservation** (entité de 001, enrichie) : occupation d'une salle sur un créneau. Attributs : numéro de réservation (nouveau, unique, attribué à l'acceptation), salle concernée, date, heure de début, heure de fin, nombre de participants. Une réservation annulée cesse d'exister pour la consultation et pour la détection des conflits.
- **Numéro de réservation** : identifiant communiqué à l'utilisateur, qui désigne une et une seule réservation et n'est jamais réattribué. Il doit pouvoir être lu, noté et ressaisi par un utilisateur ; il peut être prévisible (par exemple un entier croissant).
- **Salle** : inchangée par rapport à 001.

## Success Criteria *(obligatoire)*

### Measurable Outcomes

- **SC-001**: 100 % des réservations acceptées reçoivent un numéro, indiqué dans leur confirmation et dans la consultation de leur journée ; aucun numéro n'est partagé par deux réservations, y compris lorsque l'une d'elles a été annulée, vérifié par les scénarios d'acceptation et les cas limites ci-dessus.
- **SC-002**: 100 % des demandes d'annulation portant sur une réservation existante non terminée sont acceptées ; immédiatement après, la réservation est absente de la consultation et une nouvelle réservation sur le même créneau est acceptée si elle respecte par ailleurs les règles de 001.
- **SC-003**: 100 % des demandes d'annulation refusées indiquent exactement un motif, issu de la liste de FR-008 et premier applicable dans l'ordre de priorité, et laissent l'ensemble des réservations strictement inchangé ; 100 % des demandes sans numéro sont rejetées comme illisibles.
- **SC-004**: 100 % des scénarios d'acceptation et cas limites de la fonctionnalité 001 restent satisfaits, la seule différence observable étant la présence du numéro de réservation dans la confirmation et dans la consultation.

## Assumptions

- Aucune authentification n'est requise (hors périmètre) : toute personne connaissant le numéro peut annuler la réservation (FR-010).
- Le numéro de réservation peut être prévisible (par exemple un entier croissant) : aucune exigence de difficulté à deviner n'est imposée. Le risque qu'un tiers annule une réservation en devinant son numéro est assumé dans le cadre de ce POC pédagogique (sécurité avancée hors périmètre selon la constitution). Le format exact est laissé au plan, sous réserve qu'il puisse être lu et ressaisi par un utilisateur.
- Une réservation annulée n'est pas conservée de façon visible : aucun historique des annulations n'est consultable, et son numéro est ensuite traité comme inconnu (pas de motif distinct « réservation déjà annulée »).
- Aucun délai minimal de prévenance n'est imposé : une réservation peut être annulée jusqu'à l'instant de sa fin.
- L'annulation est totale : l'annulation partielle (réduction du créneau ou du nombre de participants) et la modification d'une réservation sont hors périmètre.
- Les notions de moment de la demande, de fuseau horaire unique et de fonctionnement avec un seul utilisateur à la fois sont celles de la fonctionnalité 001.
- L'unicité des numéros vaut pour toute la durée pendant laquelle le système conserve les réservations, selon la persistance retenue par 001.
