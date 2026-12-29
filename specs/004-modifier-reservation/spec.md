# Spécification fonctionnelle : Modification d'une réservation

**Feature Branch**: `feature/004-modifier-reservation`

**Created**: 2026-12-29

**Status**: Draft

**Input**: Description utilisateur : « je souhaite pouvoir changer le créneau ou le nombre de participants d'une réservation existante. Les mêmes règles qu'une nouvelle réservation s'appliquent, sans tenir compte de la réservation modifiée elle-même. Le numéro est conservé. »

**Fonctionnalités utilisées** : [001 - Réservation de salles de réunion](../001-room-booking/spec.md),
[002 - Annulation d'une réservation](../002-booking-cancellation/spec.md) et
[003 - Interface web](../003-booking-web-ui/spec.md). Cette spécification ajoute la modification,
que ces trois fonctionnalités plaçaient hors périmètre. Elle ne change aucune de leurs règles :
réserver, consulter et annuler se comportent comme avant.

## Scénarios utilisateur et tests *(obligatoire)*

Les exemples utilisent les salles prédéfinies « Atlas » (capacité 8) et « Borée » (capacité 4).
Le **créneau** désigne la date, l'heure de début et l'heure de fin. Sauf mention contraire, le
moment de la demande est le 2027-01-14 à 16:00.

### User Story 1 - Modifier une réservation à partir de son numéro (Priority: P1)

L'utilisateur indique le numéro d'une réservation qui n'est pas terminée et ce qu'il veut changer :
la date, l'heure de début, l'heure de fin, le nombre de participants, ou plusieurs de ces éléments.
Ce qu'il n'indique pas est conservé. Si le résultat respecte les règles d'une nouvelle réservation,
la modification est enregistrée et confirmée ; la réservation garde son numéro et sa salle.

**Why this priority**: c'est l'objet de la fonctionnalité. Aujourd'hui, il faut annuler puis
réserver de nouveau, au risque de perdre le créneau et en changeant de numéro.

**Independent Test**: réserver Atlas le 2027-01-15 de 10:00 à 11:00 pour 5 participants, puis
modifier cette réservation pour 10:30–11:30 et 6 participants ; la modification est confirmée avec
le même numéro, et la consultation d'Atlas affiche cette seule réservation avec ses nouvelles
valeurs.

**Acceptance Scenarios**:

1. **Given** la réservation n° 1 d'Atlas le 2027-01-15 de 10:00 à 11:00 pour 5 participants, **When** l'utilisateur la modifie pour 14:00–15:00, **Then** la modification est acceptée et la confirmation indique le numéro 1, Atlas, le 2027-01-15, 14:00–15:00 et 5 participants.
2. **Given** la même réservation n° 1, **When** l'utilisateur ne change que le nombre de participants, pour 8, **Then** la modification est acceptée et la réservation reste le 2027-01-15 de 10:00 à 11:00, avec 8 participants.
3. **Given** la même réservation n° 1, seule réservation d'Atlas ce jour-là, **When** l'utilisateur la modifie pour 10:30–11:30, **Then** la modification est acceptée (le chevauchement avec son propre ancien créneau ne compte pas).
4. **Given** la même réservation n° 1, **When** l'utilisateur ne change que la date, pour le 2027-01-16, **Then** la modification est acceptée, la réservation n'apparaît plus dans la consultation du 2027-01-15 et apparaît dans celle du 2027-01-16, de 10:00 à 11:00, avec le numéro 1.
5. **Given** la réservation n° 1 vient de passer de 10:00–11:00 à 14:00–15:00, **When** l'utilisateur demande une nouvelle réservation d'Atlas le 2027-01-15 de 10:00 à 11:00, **Then** elle est acceptée (l'ancien créneau est libéré).
6. **Given** la réservation n° 1 vient de passer de 10:00–11:00 à 14:00–15:00, **When** l'utilisateur demande une nouvelle réservation d'Atlas le 2027-01-15 de 14:30 à 15:30, **Then** elle est refusée avec le motif « créneau déjà réservé » (le nouveau créneau est occupé).
7. **Given** la réservation n° 1 vient d'être modifiée, **When** l'utilisateur l'annule avec le numéro 1, **Then** l'annulation est acceptée et sa confirmation reprend les valeurs modifiées.
8. **Given** le moment de la demande est le 2027-01-15 à 10:12, **When** l'utilisateur modifie la réservation n° 1 (10:00–11:00, en cours) pour 10:00–11:30, **Then** la modification est acceptée (ni la réservation ni le nouveau créneau ne sont terminés).

---

### User Story 2 - Refus des modifications impossibles (Priority: P1)

Le système refuse une modification dont le résultat ne serait pas accepté comme nouvelle
réservation, ou qui porte sur une réservation inconnue ou terminée. Il indique un motif unique, et
la réservation reste telle qu'elle était.

**Why this priority**: sans ces refus, la modification permettrait de contourner les règles de 001
(double réservation, capacité dépassée).

**Independent Test**: avec Atlas réservée le 2027-01-15 de 10:00 à 11:00 (n° 1) et de 11:00 à 12:00
(n° 2), modifier la n° 1 pour 10:30–11:30, puis pour 9 participants, puis modifier un numéro jamais
attribué : les trois demandes sont refusées avec leur motif respectif et la consultation est
inchangée.

**Acceptance Scenarios**:

1. **Given** des réservations d'Atlas le 2027-01-15 de 10:00 à 11:00 (n° 1) et de 11:00 à 12:00 (n° 2), **When** l'utilisateur modifie la n° 1 pour 10:30–11:30, **Then** la modification est refusée avec le motif « créneau déjà réservé » et la n° 1 reste de 10:00 à 11:00.
2. **Given** la réservation n° 1 d'Atlas pour 5 participants, **When** l'utilisateur la modifie pour 9 participants, **Then** la modification est refusée avec le motif « capacité dépassée », qui indique la capacité de la salle, et la réservation garde 5 participants.
3. **Given** la réservation n° 1 d'Atlas de 10:00 à 11:00, **When** l'utilisateur ne change que l'heure de début, pour 11:00, **Then** la modification est refusée avec le motif « créneau invalide » (l'heure de fin conservée, 11:00, n'est plus postérieure au début).
4. **Given** la réservation n° 1 d'Atlas, **When** l'utilisateur la modifie pour 14:20–16:00, **Then** la modification est refusée avec le motif « horaires non alignés ».
5. **Given** la réservation n° 1 d'Atlas, **When** l'utilisateur la modifie pour 0 participant, **Then** la modification est refusée avec le motif « nombre de participants invalide ».
6. **Given** le moment de la demande est le 2027-01-15 à 10:40 et la réservation n° 1 d'Atlas ce jour-là de 10:00 à 11:00, **When** l'utilisateur la modifie pour 10:00–10:30, **Then** la modification est refusée avec le motif « créneau dans le passé » et la réservation reste de 10:00 à 11:00.
7. **Given** aucune réservation ne porte le numéro 99, **When** l'utilisateur demande la modification du numéro 99, **Then** elle est refusée avec le motif « réservation inconnue » ; il en va de même pour le numéro d'une réservation annulée.
8. **Given** le moment de la demande est le 2027-01-15 à 11:00 exactement et la réservation n° 1 d'Atlas ce jour-là de 10:00 à 11:00, **When** l'utilisateur la modifie pour le 2027-01-16, **Then** la modification est refusée avec le motif « réservation terminée » et la réservation est inchangée.
9. **Given** des réservations d'Atlas de 10:00 à 11:00 (n° 1) et de 11:00 à 12:00 (n° 2), **When** l'utilisateur modifie la n° 1 pour 10:30–11:30 et 12 participants, **Then** la modification est refusée avec le seul motif « capacité dépassée » (ordre de priorité de 001) et ni le créneau ni le nombre de participants ne changent.
10. **Given** la réservation n° 1 d'Atlas, **When** l'utilisateur la modifie pour la date 2027-02-30 (inexistante), ou envoie une demande qui n'indique rien à changer, **Then** la demande est rejetée comme demande illisible et la réservation est inchangée.

---

### User Story 3 - Modifier une réservation depuis l'interface web (Priority: P2)

Dans la vue de la journée, l'utilisateur choisit de modifier une réservation affichée. L'interface
présente ses valeurs actuelles, qu'il corrige avant d'enregistrer ou de renoncer. Si le système
accepte, un message le confirme et la vue est mise à jour ; s'il refuse, le motif s'affiche et la
saisie est conservée.

**Why this priority**: l'interface rend la fonctionnalité accessible sans connaître l'API, mais
elle dépend de US1 et de US2, qui apportent déjà la capacité et ses garde-fous.

**Independent Test**: depuis la vue d'Atlas pour le 2027-01-15, modifier la réservation de
10:00–11:00 pour 14:00–15:00 : un message rappelle son numéro et ses nouvelles valeurs, et la vue
l'affiche à 14:00 sans autre action.

**Acceptance Scenarios**:

1. **Given** la vue d'Atlas pour le 2027-01-15 affichant la réservation n° 1 de 10:00 à 11:00 pour 5 participants, **When** l'utilisateur choisit de la modifier, **Then** l'interface rappelle le numéro 1 et la salle, et propose la date, les heures et le nombre de participants préremplis avec 2027-01-15, 10:00, 11:00 et 5 ; rien n'est encore modifié.
2. **Given** la modification de la n° 1 est ouverte et une autre réservation existe de 12:00 à 13:00, **When** l'utilisateur choisit 14:00–15:00, enregistre et que le système accepte, **Then** un message confirme la modification avec le numéro, la salle, la date, les horaires et le nombre de participants, et la vue affiche les réservations dans l'ordre 12:00, 14:00 sans rechargement.
3. **Given** la modification de la n° 1 est ouverte et sa saisie changée, **When** l'utilisateur renonce, **Then** aucune demande n'est envoyée au système et la réservation reste affichée avec ses valeurs d'origine.
4. **Given** une autre réservation d'Atlas de 11:00 à 12:00, **When** l'utilisateur enregistre la n° 1 pour 10:30–11:30, **Then** le motif « créneau déjà réservé » fourni par le système est affiché, la modification reste ouverte avec 10:30 et 11:30, et la vue est inchangée.
5. **Given** la vue d'Atlas pour le 2027-01-15, **When** l'utilisateur enregistre la n° 1 pour le 2027-01-16 et que le système accepte, **Then** la vue reste sur le 2027-01-15, où la n° 1 n'apparaît plus, et le message de confirmation indique la nouvelle date.
6. **Given** le système est injoignable, **When** l'utilisateur enregistre une modification, **Then** un message, distinct de tout refus, indique que le système est injoignable et que la modification n'a pas pu être confirmée, invite à vérifier la journée, et la saisie est conservée.

---

### Edge Cases

- Nouveau créneau inclus dans l'ancien, l'englobant ou le chevauchant en partie : accepté si aucune **autre** réservation de la salle ne le chevauche.
- Nouveau créneau adjacent à une autre réservation : accepté, comme dans 001.
- Nouveau créneau identique à celui d'une réservation d'une autre salle : accepté, le conflit ne concerne que la même salle.
- Valeurs demandées identiques aux valeurs actuelles : la modification est acceptée et confirmée, sans effet visible.
- Un seul élément du créneau indiqué : les règles s'appliquent à la réservation complète qui résulterait de la modification, pas au seul élément indiqué (US2-3).
- Élément indiqué mais vide ou illisible (heure « 25:00 », participants « abc », date vidée dans l'interface) : la demande est rejetée comme illisible ; il n'est jamais traité comme un élément à conserver.
- Demande sans numéro : rejetée comme illisible. Numéro mal écrit (`007`, `abc`, `0`) : « réservation inconnue », comme pour l'annulation.
- Demande illisible portant sur un numéro inconnu : rejetée comme illisible, ce rejet précédant tout motif.
- Réservation terminée et nouveau créneau invalide : « réservation terminée » est le seul motif indiqué.
- Réservation en cours déplacée vers un créneau futur : acceptée ; le créneau d'origine est libéré en entier.
- Modification refusée portant sur plusieurs éléments dont certains sont valides : rien n'est appliqué, même en partie.
- Numérotation : une modification n'attribue ni ne consomme aucun numéro ; la réservation suivante reçoit le numéro qu'elle aurait reçu sans la modification.
- Interface, réservation annulée entre-temps : le motif « réservation inconnue » du système est affiché.
- Interface, changement de salle ou de date de la vue pendant une modification : la modification est abandonnée sans rien envoyer au système.

## Exigences *(obligatoire)*

### Functional Requirements

**Modification par le système**

- **FR-001**: Les utilisateurs DOIVENT pouvoir demander la modification d'une réservation en indiquant son numéro et au moins un des éléments suivants : date, heure de début, heure de fin, nombre de participants. Tout élément non indiqué DOIT conserver sa valeur actuelle.
- **FR-002**: Une modification NE DOIT changer ni le numéro ni la salle de la réservation, et NE DOIT attribuer aucun nouveau numéro.
- **FR-003**: Le système DOIT accepter une demande de modification lisible si et seulement si le numéro désigne une réservation existante dont la fin actuelle est strictement postérieure au moment de la demande, et si la réservation résultante (éléments indiqués et éléments conservés) respecte toutes les règles d'une nouvelle réservation (FR-003 à FR-006, FR-010 et FR-011 de 001).
- **FR-004**: Pour détecter les chevauchements, le système DOIT comparer le nouveau créneau à toutes les autres réservations de la salle, et NE DOIT pas tenir compte de la réservation modifiée elle-même.
- **FR-005**: Lorsqu'une modification est acceptée, le système DOIT l'enregistrer et confirmer à l'utilisateur le numéro, la salle, la date, les heures de début et de fin et le nombre de participants résultants.
- **FR-006**: Dès qu'une modification est acceptée, la consultation, la détection des chevauchements et l'annulation DOIVENT se fonder sur les seules nouvelles valeurs : l'ancien créneau est libéré, sauf la partie commune avec le nouveau.
- **FR-007**: Lorsqu'une demande lisible est refusée, le système NE DOIT modifier aucune réservation, même en partie, et DOIT indiquer un seul motif compréhensible sans connaissance technique, le premier applicable dans l'ordre suivant :
  1. réservation inconnue ;
  2. réservation terminée (la fin actuelle est égale ou antérieure au moment de la demande) ;
  3. créneau invalide ;
  4. horaires non alignés ;
  5. nombre de participants invalide ;
  6. créneau dans le passé (la fin du nouveau créneau est égale ou antérieure au moment de la demande) ;
  7. capacité dépassée ;
  8. créneau déjà réservé.

  Les motifs 3 à 8 sont ceux de FR-007 de 001, dans le même ordre ; « salle inconnue » ne peut pas se produire, la salle étant conservée.
- **FR-008**: Une demande qui n'indique pas de numéro, qui n'indique aucun élément à modifier, ou dont un élément indiqué est vide ou ne peut pas être lu (au sens de FR-012 de 001) DOIT être rejetée comme demande illisible, avant tout motif de FR-007 ; aucune réservation n'est modifiée. Le rejet DOIT indiquer en langage courant ce qu'il faut corriger.
- **FR-009**: Le système NE DOIT exiger aucune preuve d'identité pour modifier une réservation, comme pour l'annuler (FR-010 de 002).

**Modification depuis l'interface web**

- **FR-010**: Pour chaque réservation affichée, l'interface DOIT permettre d'en demander la modification. Elle DOIT rappeler le numéro et la salle, non modifiables, et proposer la date, les heures et le nombre de participants préremplis avec les valeurs affichées. Les heures se choisissent dans la liste de FR-015 de 003. Une seule modification est ouverte à la fois.
- **FR-011**: Rien NE DOIT être transmis au système tant que l'utilisateur n'a pas enregistré. S'il renonce, ou s'il change la salle ou la date de la vue, la modification DOIT être abandonnée sans effet. L'enregistrement ne demande pas de confirmation supplémentaire.
- **FR-012**: Après une modification acceptée, l'interface DOIT fermer la modification, afficher un message de confirmation reprenant les éléments de FR-005 et mettre à jour la vue sans action de l'utilisateur. La salle et la date de la vue sont conservées, même si la réservation a changé de date.
- **FR-013**: Lorsque le système refuse une modification ou est injoignable, l'interface DOIT afficher respectivement le motif fourni par le système ou un message d'indisponibilité, garder la modification ouverte et conserver toute la saisie.
- **FR-014**: La modification DOIT suivre les autres règles d'interface de 003 : aucune règle métier anticipée (FR-010 de 003), délai de 10 secondes (FR-011 de 003), durée d'affichage des messages (FR-012 de 003), demande en cours signalée et non renouvelable (FR-013 de 003), textes en français, libellés visibles et usage au clavier (FR-014 de 003). Elle NE DOIT pas effacer la saisie en cours du formulaire de nouvelle réservation.

### Key Entities

- **Réservation** (entité de 001, enrichie par 002) : la date, l'heure de début, l'heure de fin et le nombre de participants deviennent modifiables ; le numéro et la salle sont fixés à la création. Seules les valeurs actuelles sont conservées, sans historique.
- **Demande de modification** : un numéro de réservation et un à quatre éléments à changer. Elle est appliquée en entier ou pas du tout.

## Success Criteria *(obligatoire)*

### Measurable Outcomes

- **SC-001**: 100 % des modifications acceptées conservent le numéro et la salle de la réservation, et la consultation reflète immédiatement les nouvelles valeurs, sans doublon ni trace de l'ancien créneau.
- **SC-002**: Pour toute réservation non terminée, une modification lisible est acceptée si et seulement si une nouvelle réservation ayant les valeurs résultantes serait acceptée dans la même salle en l'absence de la réservation modifiée.
- **SC-003**: 100 % des modifications refusées laissent toutes les réservations strictement inchangées et indiquent exactement un motif, le premier applicable selon FR-007 ; 100 % des demandes illisibles sont rejetées comme telles.
- **SC-004**: Depuis la vue de la journée, un utilisateur change le créneau d'une réservation en moins de 30 secondes, sans l'annuler ni ressaisir les éléments qu'il ne change pas.
- **SC-005**: Après 100 % des refus et des indisponibilités rencontrés dans l'interface, la saisie de la modification est intacte.
- **SC-006**: 100 % des scénarios d'acceptation et cas limites de 001, 002 et 003 restent satisfaits.

## Assumptions

- **Périmètre** : la fonctionnalité concerne à la fois le système (US1, US2) et l'interface web (US3), pour que celle-ci continue de donner accès à toutes les fonctions existantes (SC-002 de 003).
- **Créneau** : il comprend la date. Une réservation peut donc changer de jour.
- **Salle** : la demande ne porte que sur le créneau et le nombre de participants ; changer de salle est hors périmètre et passe toujours par une annulation puis une nouvelle réservation.
- **Réservation terminée** : elle n'est pas modifiable, par cohérence avec l'annulation (002), ce qui préserve la trace des réunions passées. Une réservation en cours est modifiable.
- Aucun historique des modifications n'est conservé ni consultable, et leur nombre n'est pas limité.
- Aucune authentification n'est requise : le risque qu'un tiers modifie une réservation en devinant son numéro est assumé, comme pour l'annulation (002).
- Le moment de la demande, le fuseau horaire unique, le stockage et l'usage par un seul utilisateur à la fois sont ceux de 001 et 002 ; les modifications simultanées sont hors périmètre.
