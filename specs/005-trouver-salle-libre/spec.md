# Spécification fonctionnelle : Trouver une salle libre

**Feature Branch**: `feature/005-trouver-salle-libre`

**Created**: 2026-12-29

**Status**: Draft

**Input**: Description utilisateur : « Trouver une salle libre : pour une date, un créneau et un nombre de participants, afficher les salles assez grandes et libres, puis réserver directement l'une d'elles. »

**Fonctionnalités utilisées** : [001 - Réservation de salles de réunion](../001-room-booking/spec.md),
[002 - Annulation d'une réservation](../002-booking-cancellation/spec.md),
[003 - Interface web de réservation de salles](../003-booking-web-ui/spec.md) et
[004 - Modification d'une réservation](../004-modifier-reservation/spec.md). Cette spécification
ne modifie aucune de leurs règles. Elle ajoute au système une seule capacité, la recherche des
salles libres (FR-001), et à l'interface une zone de recherche à partir de laquelle on réserve.

## Clarifications

### Session 2026-12-29

- Q: Une modification de réservation (fonctionnalité 004) faite depuis la vue de la journée doit-elle retirer les salles proposées, comme une réservation ou une annulation ? → A: Oui. Toute modification acceptée retire les salles proposées : elles ne reflètent plus l'état du système.

### Session 2026-12-29

- Q: Une modification est ouverte dans la vue de la journée quand une réservation issue de la recherche est acceptée : que devient-elle ? → A: Si la salle ou la date de la vue change, la modification est abandonnée sans effet (FR-011 de 004) ; sinon elle reste ouverte avec sa saisie.

## Scénarios utilisateur et tests *(obligatoire)*

Les exemples utilisent les salles prédéfinies du système, fournies dans cet ordre : « Atlas »
(capacité 8) et « Borée » (capacité 4). Sauf mention contraire, le moment présent est antérieur au
2027-01-15 et aucune réservation n'existe. Les motifs cités entre guillemets sont ceux de 001 ; le
texte exact affiché est celui que fournit le système.

### User Story 1 - Voir les salles libres et assez grandes (Priority: P1)

L'utilisateur a besoin d'une salle pour une réunion, sans préférence pour l'une ou l'autre. Il
indique une date, une heure de début, une heure de fin et un nombre de participants, puis lance la
recherche. Il voit les salles qui peuvent accueillir ce nombre de participants et qui sont libres
sur tout le créneau, avec leur nom et leur capacité, la plus petite salle suffisante en premier.

**Why this priority**: aujourd'hui, il faut ouvrir la journée de chaque salle l'une après l'autre
et comparer soi-même. La liste des salles libres apporte à elle seule cette réponse : l'utilisateur
peut ensuite réserver par la vue de la journée existante (003).

**Independent Test**: avec Borée réservée le 2027-01-15 de 10:00 à 11:00, rechercher ce jour-là
pour 3 participants : de 10:30 à 11:30, seule Atlas est proposée ; de 11:00 à 12:00, Borée puis
Atlas sont proposées.

**Acceptance Scenarios**:

1. **Given** aucune réservation, **When** l'utilisateur recherche une salle le 2027-01-15 de 10:00 à 11:00 pour 3 participants, **Then** il voit exactement Borée (capacité 4) puis Atlas (capacité 8), avec le rappel de la date, du créneau et du nombre de participants recherchés.
2. **Given** aucune réservation, **When** l'utilisateur recherche pour 5 participants, **Then** seule Atlas est proposée.
3. **Given** aucune réservation, **When** l'utilisateur recherche pour 4 participants, puis pour 8, **Then** Borée et Atlas sont proposées la première fois, Atlas seule la seconde (un nombre égal à la capacité convient).
4. **Given** Borée réservée le 2027-01-15 de 10:00 à 11:00, **When** l'utilisateur recherche ce jour-là de 10:30 à 11:30 pour 3 participants, **Then** seule Atlas est proposée.
5. **Given** Borée réservée le 2027-01-15 de 10:00 à 11:00, **When** l'utilisateur recherche ce jour-là de 11:00 à 12:00 ou de 09:00 à 10:00 pour 3 participants, **Then** Borée et Atlas sont proposées (des créneaux adjacents ne se chevauchent pas).
6. **Given** Borée réservée le 2027-01-15 de 10:00 à 11:00 puis cette réservation annulée, **When** l'utilisateur recherche ce créneau pour 3 participants, **Then** Borée est de nouveau proposée.
7. **Given** l'utilisateur ouvre l'interface le 2027-01-15, **When** il n'a encore rien saisi dans la recherche, **Then** la date proposée est le 2027-01-15, les heures et le nombre de participants sont vides, et aucun résultat ni message d'absence de salle n'est affiché.

---

### User Story 2 - Réserver directement une salle proposée (Priority: P1)

Dans la liste des salles proposées, chaque salle porte une action « Réserver ». L'utilisateur la
choisit : la réservation est demandée pour cette salle avec la date, le créneau et le nombre de
participants de la recherche, sans rien ressaisir. Si le système l'accepte, un message confirme la
réservation avec son numéro, et la journée de la salle réservée s'affiche avec cette réservation.

**Why this priority**: c'est la seconde moitié du besoin exprimé ; sans elle, l'utilisateur doit
ressaisir dans la vue de la journée ce qu'il vient d'indiquer dans la recherche.

**Independent Test**: rechercher le 2027-01-15 de 10:00 à 11:00 pour 3 participants, réserver
Borée depuis la liste : un message confirme la réservation avec son numéro et la vue de la journée
montre Borée le 2027-01-15 avec cette réservation.

**Acceptance Scenarios**:

1. **Given** le résultat de la recherche du 2027-01-15 de 10:00 à 11:00 pour 3 participants (Borée, Atlas), **When** l'utilisateur choisit « Réserver » pour Borée et que le système accepte, **Then** une seule réservation est créée, pour Borée, le 2027-01-15 de 10:00 à 11:00 pour 3 participants, et un message la confirme en rappelant ces éléments et son numéro.
2. **Given** la vue de la journée affiche Atlas le 2027-01-20, **When** la réservation du scénario 1 est acceptée, **Then** la vue de la journée affiche Borée le 2027-01-15, avec la nouvelle réservation, sans autre action de l'utilisateur.
3. **Given** la réservation du scénario 1 vient d'être acceptée, **When** l'utilisateur regarde la zone de recherche, **Then** la liste des salles proposées a disparu, les heures et le nombre de participants sont remis à vide et la date est conservée.
4. **Given** le résultat d'une recherche est affiché, **When** l'utilisateur modifie la date, une heure ou le nombre de participants, **Then** les salles proposées disparaissent aussitôt et aucune réservation n'est possible depuis la recherche avant d'en avoir relancé une.
5. **Given** la réservation du scénario 1 a été acceptée, **When** l'utilisateur relance la même recherche, **Then** seule Atlas est proposée.

---

### User Story 3 - Comprendre pourquoi aucune salle n'est proposée ou pourquoi la demande échoue (Priority: P2)

Lorsqu'aucune salle ne convient, l'utilisateur sait si c'est parce qu'aucune n'est assez grande ou
parce que celles qui le sont sont déjà prises : dans le premier cas il doit réduire le groupe, dans
le second changer de créneau. Lorsque sa recherche ou sa réservation est refusée, ou que le système
est injoignable, il voit le motif et garde sa saisie.

**Why this priority**: la recherche et la réservation apportent déjà leur valeur sans ces
explications, mais une liste vide sans raison laisse l'utilisateur tâtonner.

**Independent Test**: rechercher pour 9 participants : le message indique qu'aucune salle n'est
assez grande et que la plus grande accueille 8 personnes ; réserver Atlas de 10:00 à 11:00 puis
rechercher ce créneau pour 5 participants : le message indique que les salles assez grandes sont
déjà réservées.

**Acceptance Scenarios**:

1. **Given** aucune réservation, **When** l'utilisateur recherche pour 9 participants, **Then** un message indique qu'aucune salle ne peut accueillir 9 personnes et que la plus grande en accueille 8 ; la saisie est conservée.
2. **Given** Atlas réservée le 2027-01-15 de 10:00 à 11:00, **When** l'utilisateur recherche ce créneau pour 5 participants, **Then** un message indique que toutes les salles assez grandes sont déjà réservées sur ce créneau, distinct de celui du scénario 1 ; la saisie est conservée.
3. **Given** une heure de fin égale ou antérieure à l'heure de début, **When** l'utilisateur lance la recherche, **Then** le motif « créneau invalide » est affiché, aucune salle n'est proposée et la saisie est conservée.
4. **Given** un nombre de participants égal à 0, **When** l'utilisateur lance la recherche, **Then** le motif « nombre de participants invalide » est affiché.
5. **Given** le moment présent est le 2027-01-15 à 10:12, **When** l'utilisateur recherche ce jour-là de 09:00 à 10:00, puis de 10:00 à 10:30, **Then** la première recherche est refusée avec le motif « créneau dans le passé » et la seconde propose les salles qui conviennent (créneau en cours).
6. **Given** l'heure de début n'est pas choisie, **When** l'utilisateur lance la recherche, **Then** le système rejette la demande comme illisible et l'interface affiche son message, qui désigne en langage courant l'heure de début à choisir.
7. **Given** le résultat affiché propose Borée, et Borée a été réservée entre-temps sur ce créneau depuis une autre fenêtre, **When** l'utilisateur choisit « Réserver » pour Borée, **Then** le motif « créneau déjà réservé » est affiché, aucune réservation n'est créée, la saisie et la liste restent en place et l'utilisateur peut réserver une autre salle proposée ou relancer la recherche.
8. **Given** le système est injoignable, **When** l'utilisateur lance une recherche, **Then** un message indique que le système est injoignable, distinct d'un refus et de l'absence de salle ; aucune salle n'est affichée, la saisie est conservée et la recherche peut être relancée sans recharger l'interface.

---

### Edge Cases

- Réservation qui touche seulement une partie du créneau recherché, l'englobe ou y est incluse : la salle n'est pas proposée ; il faut qu'elle soit libre sur tout le créneau.
- Réservation de la même salle à une autre date, ou d'une autre salle : sans effet sur la proposition.
- Nombre de participants supérieur à toutes les capacités alors que toutes les salles sont aussi réservées : le message « aucune salle assez grande » l'emporte, car changer de créneau n'y ferait rien.
- Plusieurs motifs de refus applicables à une même recherche : un seul est donné, selon l'ordre de FR-004. Exemple : 14:00 à 13:00 pour 0 participant → « créneau invalide ». Un refus l'emporte toujours sur l'absence de salle : 9 participants sur un créneau passé → « créneau dans le passé ».
- Horaires non alignés sur 30 minutes : impossibles à saisir dans l'interface (FR-006) ; si le système en reçoit, il refuse la recherche avec le motif « horaires non alignés ».
- Recherche répétée sans changement des réservations : même résultat, dans le même ordre ; rechercher ne réserve ni ne bloque aucune salle.
- Créneau devenu passé entre la recherche et la réservation : la réservation est refusée par le système (« créneau dans le passé ») et traitée comme au scénario US3-7.
- Réservation, modification ou annulation acceptée depuis la vue de la journée pendant qu'un résultat est affiché : les salles proposées disparaissent, car elles peuvent être périmées ; les critères saisis sont conservés.
- Critères modifiés pendant qu'une recherche est en cours : impossible, les contrôles sont désactivés jusqu'à la réponse ou au délai de 10 secondes (règle de 003) ; une réponse arrivée après ce délai est ignorée.
- Réservation sans réponse du système dans les 10 secondes : le message précise que le résultat n'a pas pu être confirmé et invite à vérifier la journée de la salle concernée, comme dans 003.
- Réservation acceptée mais journée de la salle impossible à afficher : le message de confirmation avec le numéro reste affiché et un message distinct indique que la vue n'a pas pu être mise à jour, comme dans 003.
- Modification refusée, sans réponse ou abandonnée pendant qu'un résultat est affiché : les salles proposées restent en place, puisqu'aucune modification n'a été acceptée.
- Modification ouverte dans la vue de la journée (FR-010 de 004) quand une réservation issue de la recherche est acceptée : si la salle ou la date de la vue change, la modification est abandonnée sans effet (FR-011 de 004) ; sinon elle reste ouverte avec sa saisie.

## Exigences *(obligatoire)*

### Functional Requirements

**Recherche (système)**

- **FR-001**: Le système DOIT permettre de rechercher les salles libres en indiquant une date, une heure de début, une heure de fin et un nombre de participants. C'est la seule capacité ajoutée au système ; elle n'enregistre, ne modifie et ne bloque aucune réservation.
- **FR-002**: Pour une recherche recevable, le système DOIT fournir toutes les salles, et seulement celles, dont la capacité est supérieure ou égale au nombre de participants et dont aucune réservation existante ne chevauche le créneau, au sens de FR-003 de 001. Une salle est donc proposée si et seulement si une demande de réservation portant sur les mêmes éléments serait acceptée au même moment.
- **FR-003**: Le système DOIT fournir pour chaque salle son nom et sa capacité, et les classer par capacité croissante ; à capacité égale, dans l'ordre de la liste des salles (FR-001 de 003).
- **FR-004**: Le système DOIT appliquer à la recherche les règles de recevabilité d'une réservation. Une recherche dont la date, une heure ou le nombre de participants est absent ou ne peut pas être lu DOIT être rejetée comme demande illisible (FR-012 de 001), avec un message en langage courant désignant le premier champ à corriger dans l'ordre date, heure de début, heure de fin, nombre de participants. Une recherche lisible DOIT être refusée avec un seul motif, le premier applicable dans l'ordre suivant, qui est celui de FR-007 de 001 sans les motifs propres à une salle :
  1. créneau invalide ;
  2. horaires non alignés ;
  3. nombre de participants invalide ;
  4. créneau dans le passé.
- **FR-005**: Lorsqu'une recherche recevable ne trouve aucune salle, le système NE DOIT pas la traiter comme un refus ; il DOIT fournir un résultat vide accompagné d'un message en langage courant qui distingue deux cas : aucune salle n'a une capacité suffisante (le message indique la plus grande capacité existante), ou toutes les salles de capacité suffisante sont déjà réservées sur tout ou partie du créneau. Le premier cas l'emporte.

**Recherche et réservation (interface)**

- **FR-006**: L'interface DOIT proposer, à côté de la vue de la journée de 003 et sans la remplacer, une zone de recherche avec une date (par défaut la date du jour), une heure de début et une heure de fin choisies dans les mêmes listes que FR-015 de 003, un nombre de participants et une action explicite qui lance la recherche. Ces critères sont indépendants de la salle et de la date de la vue de la journée ainsi que de la saisie de son formulaire.
- **FR-007**: L'interface DOIT afficher les salles fournies par le système, dans l'ordre où il les fournit, chacune avec son nom et sa capacité, en rappelant la date, le créneau et le nombre de participants recherchés. Si le résultat est vide, elle DOIT afficher le message fourni par le système (FR-005). Elle NE DOIT ni filtrer, ni trier, ni compléter elle-même ce résultat.
- **FR-008**: Pour chaque salle proposée, l'interface DOIT offrir une action « Réserver » qui transmet directement au système, sans nouvelle saisie ni étape de confirmation, une demande de réservation de cette salle avec les critères de la recherche affichée. Cette demande est une réservation ordinaire de 001 : le système la réévalue entièrement et peut la refuser.
- **FR-009**: Après une réservation acceptée depuis la recherche, l'interface DOIT afficher le message de confirmation de FR-008 de 003 (numéro, salle, date, horaires, participants), DOIT afficher dans la vue de la journée la salle et la date réservées, à jour, et DOIT retirer les salles proposées et remettre à vide les heures et le nombre de participants de la recherche ; la date de la recherche est conservée, de même que la saisie du formulaire de la vue de la journée.
- **FR-010**: Les salles proposées DOIVENT être retirées de l'affichage dès qu'un critère de recherche est modifié, dès qu'une nouvelle recherche est lancée et dès qu'une réservation, une modification (004) ou une annulation est acceptée depuis la vue de la journée. Un changement de salle ou de date dans la vue de la journée ne les retire pas.
- **FR-011**: Lorsque le système refuse une recherche ou une réservation issue de la recherche, l'interface DOIT afficher le motif qu'il fournit et conserver les critères saisis. Un refus de réservation DOIT en plus laisser en place les salles proposées et la vue de la journée.
- **FR-012**: Les règles de 003 sur l'absence de refus anticipé par l'interface (FR-010 de 003), l'indisponibilité du système (FR-011 de 003), la durée d'affichage des messages (FR-012 de 003), les demandes en cours (FR-013 de 003) et l'utilisation en français et au clavier (FR-014 de 003) DOIVENT s'appliquer à la recherche et à la réservation qui en est issue. Le lancement d'une recherche ou la modification d'un critère rend caducs les messages affichés pour la recherche précédente.

### Key Entities

- **Recherche** : date, heure de début, heure de fin et nombre de participants. Elle n'est pas conservée par le système.
- **Résultat de recherche** : liste ordonnée, éventuellement vide, des salles qui conviennent au moment de la recherche ; s'il est vide, un message en donne la raison. Il ne garantit pas que la salle sera encore libre au moment de réserver.
- **Salle** (entité de 001) : nom et capacité, inchangée.
- **Réservation** (entité de 001 enrichie par 002) : inchangée ; rien ne distingue une réservation issue d'une recherche d'une autre.

## Success Criteria *(obligatoire)*

### Measurable Outcomes

- **SC-001**: Un utilisateur qui connaît sa date, son créneau et son nombre de participants trouve et réserve une salle en moins de 30 secondes, sans consulter la journée d'aucune salle.
- **SC-002**: Dans 100 % des recherches recevables, les salles proposées sont exactement celles pour lesquelles la même demande de réservation serait acceptée au même moment : aucune salle manquante, aucune salle en trop.
- **SC-003**: Une fois le résultat affiché, réserver une salle proposée demande une seule action et aucune ressaisie.
- **SC-004**: Le résultat d'une recherche s'affiche en moins de 2 secondes (système local, conditions normales).
- **SC-005**: Dans 100 % des recherches sans salle proposée, l'utilisateur voit un message qui en donne la raison (capacité insuffisante, salles déjà réservées, refus ou système injoignable) et sa saisie est intacte.
- **SC-006**: Toutes les fonctions et tous les scénarios d'acceptation de 001, 002, 003 et 004 restent valables sans modification.

## Assumptions

- La recherche porte sur le créneau exact demandé. Proposer d'autres créneaux ou d'autres dates quand aucune salle ne convient, combiner plusieurs salles, filtrer selon des équipements et réserver de façon récurrente sont hors périmètre.
- Le classement par capacité croissante est un choix par défaut : il met en avant la plus petite salle suffisante et préserve les grandes salles. L'utilisateur reste libre de choisir n'importe quelle salle proposée.
- « Réserver directement » signifie sans étape de confirmation : l'action peut être défaite par l'annulation de 002, accessible dans la vue de la journée affichée après la réservation.
- Une salle proposée n'est pas retenue pour l'utilisateur ; une autre fenêtre peut la réserver avant lui (US3-7). La mise à jour automatique du résultat dans ce cas est hors périmètre, comme dans 003.
- Les hypothèses de 001 et 003 restent valables : salles prédéfinies, fuseau horaire unique, aucune authentification, un seul utilisateur à la fois, navigateur récent sur ordinateur.
- Cette fonctionnalité est livrée après 004. La modification d'une réservation relève de 004 ; seuls ses effets sur la recherche sont décrits ici (FR-010 et cas limites).
