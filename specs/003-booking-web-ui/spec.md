# Spécification fonctionnelle : Interface web de réservation de salles

**Feature Branch**: `claude/gifted-shannon-0qwzzh`

**Created**: 2026-12-17

**Status**: Draft

**Input**: Description utilisateur : « Proposer une interface web permettant d'utiliser toutes les fonctions existantes de réservation de salles, sans connaître l'API. L'utilisateur choisit une salle dans la liste des salles disponibles (nom et capacité affichés) et une date (par défaut, la date du jour). Il voit les réservations de cette salle pour cette journée, triées par heure de début, avec leurs horaires, leur nombre de participants et leur numéro de réservation ; une journée sans réservation l'indique clairement. Depuis cette vue, il peut réserver un créneau (heure de début, heure de fin, nombre de participants) et annuler une réservation affichée, après confirmation. Après chaque réservation ou annulation acceptée, la vue de la journée est mise à jour immédiatement et un message confirme l'action, en rappelant le numéro de réservation. Tout refus (créneau déjà réservé, capacité dépassée, horaires non alignés sur 30 minutes, créneau passé, réservation terminée…) est affiché avec le motif fourni par le système, sans perdre la saisie de l'utilisateur. Si le système est injoignable, un message clair l'indique. Les règles métier restent celles des fonctionnalités 001 et 002 : l'interface ne les redéfinit pas, elle affiche les décisions du système. »

**Fonctionnalités utilisées** : [001 - Réservation de salles de réunion](../001-room-booking/spec.md)
et [002 - Annulation d'une réservation](../002-booking-cancellation/spec.md). Cette spécification
ne modifie aucune de leurs règles (motifs de refus, ordre de priorité, alignement sur 30 minutes,
créneau passé, réservation terminée, numérotation). Elle ajoute au système une seule capacité :
la consultation de la liste des salles avec leur nom et leur capacité (FR-001), nécessaire pour que
l'utilisateur puisse choisir une salle sans connaître son nom à l'avance.

## Clarifications

### Session 2026-12-17

- Q: Comment l'utilisateur saisit-il l'heure de début et l'heure de fin dans le formulaire de réservation ? → A: Par une liste d'heures par tranches de 30 minutes (00:00, 00:30… 23:30), sans saisie libre ; le refus « horaires non alignés » ne peut donc pas être provoqué depuis l'interface.
- Q: Au-delà de combien de temps sans réponse le système est-il considéré comme injoignable ? → A: 10 secondes ; passé ce délai, l'interface affiche le message d'indisponibilité et permet de réessayer.
- Q: À l'ouverture de l'interface, quelle salle est sélectionnée avant tout choix de l'utilisateur ? → A: La première salle de la liste fournie par le système ; sa journée du jour s'affiche dès l'ouverture.
- Q: Après une réservation acceptée, que deviennent les heures et le nombre de participants du formulaire ? → A: Ils sont remis à vide (« non choisi ») ; la salle et la date sont conservées.
- Q: Comment l'interface présente-t-elle un refus de la consultation d'une journée (par exemple date vidée) ? → A: Le motif fourni par le système est affiché dans la zone de la journée, comme tout autre refus.
- Q: Que recouvre « système injoignable » ? → A: Une erreur réseau, l'absence de réponse en 10 secondes, une réponse d'erreur serveur (5xx) ou une réponse hors contrat.
- Q: Que peut faire l'utilisateur pendant le traitement d'une réservation ou d'une annulation ? → A: Rien : tous les contrôles sont désactivés jusqu'à la réponse ou au délai de 10 secondes.
- Q: Comment réessayer après une indisponibilité de la liste des salles ou de la journée ? → A: Par un bouton « Réessayer » affiché avec le message d'indisponibilité.

### Session 2026-12-28 (parcours du relecteur)

- Q: Les motifs de refus affichés peuvent-ils être techniques ? → A: Non. Tout motif fourni par le système et affiché à l'utilisateur DOIT être compréhensible sans connaissance technique (aucune mention de JSON, de corps de requête, de paramètre ni de format informatique). Une demande illisible garde son code et indique en langage courant le champ à corriger (par exemple « Indiquez le nombre de participants (un nombre entier). »).

## Scénarios utilisateur et tests *(obligatoire)*

Les exemples ci-dessous utilisent les salles prédéfinies du système : « Atlas » (capacité 8) et
« Borée » (capacité 4). Les motifs cités entre guillemets sont ceux de 001 et 002 ; le texte exact
affiché est celui que fournit le système.

### User Story 1 - Consulter la journée d'une salle (Priority: P1)

L'utilisateur ouvre l'interface, choisit une salle dans la liste des salles (chacune affichée avec
son nom et sa capacité) et une date, proposée par défaut à la date du jour. Il voit les
réservations de cette salle ce jour-là, triées par heure de début, avec pour chacune ses horaires,
son nombre de participants et son numéro de réservation. Une journée sans réservation l'indique
clairement.

**Why this priority**: c'est la vue à partir de laquelle se font toutes les autres actions ; elle
apporte à elle seule de la valeur (savoir quand une salle est libre) sans aucune connaissance de
l'API.

**Independent Test**: avec trois réservations d'Atlas le 2027-01-15 créées dans le désordre et une
le 2027-01-16, ouvrir l'interface, choisir Atlas et le 2027-01-15 : les trois réservations du jour
apparaissent dans l'ordre chronologique avec leurs horaires, participants et numéros ; choisir
ensuite le 2027-01-20 : la vue indique qu'il n'y a aucune réservation ce jour-là.

**Acceptance Scenarios**:

1. **Given** les salles Atlas (capacité 8) et Borée (capacité 4), **When** l'utilisateur ouvre l'interface, **Then** il peut choisir une salle parmi exactement ces deux salles, chacune présentée avec son nom et sa capacité.
2. **Given** l'utilisateur ouvre l'interface le 2027-01-15 et le système fournit les salles dans l'ordre Atlas, Borée, **When** il n'a encore rien choisi, **Then** Atlas et le 2027-01-15 sont sélectionnés et la journée d'Atlas pour le 2027-01-15 est affichée sans autre action.
3. **Given** des réservations d'Atlas le 2027-01-15 de 14:00 à 15:00 (n° 1), de 09:00 à 10:00 (n° 2) et de 11:00 à 12:30 (n° 3), et une le 2027-01-16, **When** l'utilisateur choisit Atlas et le 2027-01-15, **Then** il voit exactement trois réservations, dans l'ordre 09:00, 11:00, 14:00, chacune avec son heure de début, son heure de fin, son nombre de participants et son numéro.
4. **Given** aucune réservation d'Atlas le 2027-01-20, **When** l'utilisateur choisit Atlas et le 2027-01-20, **Then** la vue indique explicitement qu'aucune réservation n'existe pour cette salle ce jour-là.
5. **Given** la vue d'Atlas pour le 2027-01-15 est affichée et des réservations de Borée existent ce jour-là, **When** l'utilisateur choisit Borée sans changer la date, **Then** la vue affiche les réservations de Borée pour le 2027-01-15 et plus aucune réservation d'Atlas.
6. **Given** une réservation d'Atlas le 2027-01-14 déjà terminée, **When** l'utilisateur choisit Atlas et le 2027-01-14, **Then** cette réservation est affichée (une date passée peut être consultée).

---

### User Story 2 - Réserver un créneau depuis la vue de la journée (Priority: P1)

Depuis la vue d'une salle et d'une date, l'utilisateur choisit une heure de début et une heure de
fin dans une liste d'heures par tranches de 30 minutes, saisit un nombre de participants, puis demande la réservation. La réservation porte sur la salle et la
date affichées. Si le système l'accepte, un message confirme la réservation en rappelant son
numéro, et la réservation apparaît aussitôt dans la vue, à sa place chronologique.

**Why this priority**: réserver est la raison d'être du produit ; c'est la première action que
l'interface doit rendre accessible sans connaître l'API.

**Independent Test**: avec Atlas libre le 2027-01-15, choisir Atlas et cette date, réserver de
10:00 à 11:00 pour 5 participants : un message confirme la réservation avec son numéro, et la vue
affiche cette réservation avec ce même numéro, sans autre action de l'utilisateur.

**Acceptance Scenarios**:

1. **Given** la vue d'Atlas pour le 2027-01-15, sans réservation, **When** l'utilisateur réserve de 10:00 à 11:00 pour 5 participants, **Then** un message confirme la réservation en indiquant la salle, la date, les horaires, le nombre de participants et le numéro attribué par le système, la vue affiche cette réservation sans que l'utilisateur ait à la recharger, et les heures et le nombre de participants du formulaire sont remis à vide, Atlas et le 2027-01-15 restant sélectionnés.
2. **Given** la vue d'Atlas pour le 2027-01-15 avec une réservation de 14:00 à 15:00, **When** l'utilisateur réserve de 09:00 à 10:00 et que le système accepte, **Then** la vue affiche les deux réservations dans l'ordre 09:00, 14:00.
3. **Given** la vue de Borée pour le 2027-01-16, **When** l'utilisateur réserve un créneau accepté par le système, **Then** la réservation est créée pour Borée le 2027-01-16, c'est-à-dire pour la salle et la date affichées.

---

### User Story 3 - Annuler une réservation affichée, après confirmation (Priority: P2)

Pour chaque réservation affichée, l'utilisateur peut demander l'annulation. L'interface lui demande
de confirmer en rappelant la réservation concernée (numéro et horaires). S'il confirme et que le
système accepte, un message confirme l'annulation en rappelant le numéro, et la réservation
disparaît aussitôt de la vue. S'il renonce, rien n'est demandé au système.

**Why this priority**: l'annulation libère des salles, mais la valeur principale (consulter et
réserver) est déjà apportée par US1 et US2.

**Independent Test**: réserver Atlas le 2027-01-15 de 10:00 à 11:00, puis l'annuler depuis la vue
en renonçant une première fois (la réservation reste), puis en confirmant (un message rappelle son
numéro et elle disparaît de la vue).

**Acceptance Scenarios**:

1. **Given** la vue d'Atlas pour le 2027-01-15 affichant la réservation n° 7 de 10:00 à 11:00, non terminée, **When** l'utilisateur demande son annulation, **Then** l'interface lui demande de confirmer en rappelant le numéro 7 et les horaires 10:00–11:00, et rien n'est encore annulé.
2. **Given** la demande de confirmation de l'annulation de la réservation n° 7, **When** l'utilisateur renonce, **Then** aucune demande n'est envoyée au système et la réservation n° 7 reste affichée.
3. **Given** la demande de confirmation de l'annulation de la réservation n° 7, **When** l'utilisateur confirme et que le système accepte, **Then** un message confirme l'annulation en rappelant le numéro 7 et les éléments de la réservation annulée, et la réservation n° 7 n'apparaît plus dans la vue, sans que l'utilisateur ait à la recharger.
4. **Given** des réservations d'Atlas le 2027-01-15 de 09:00 à 10:00 et de 10:00 à 11:00, **When** l'utilisateur annule celle de 10:00 à 11:00 et que le système accepte, **Then** la vue n'affiche plus que la réservation de 09:00 à 10:00.

---

### User Story 4 - Comprendre un refus ou une panne sans perdre sa saisie (Priority: P1)

Lorsque le système refuse une réservation ou une annulation, l'interface affiche le motif fourni
par le système et conserve tout ce que l'utilisateur a saisi, pour qu'il corrige seulement
l'élément en cause. Lorsque le système est injoignable, l'interface l'indique clairement, sans le
confondre avec un refus, et sans perdre la saisie.

**Why this priority**: les règles métier de 001 et 002 refusent de nombreuses demandes ; sans motif
lisible et sans conservation de la saisie, l'interface serait inutilisable dès la première erreur.

**Independent Test**: avec une réservation d'Atlas le 2027-01-15 de 10:00 à 11:00, tenter de
réserver de 10:30 à 11:30 pour 3 participants : le motif « créneau déjà réservé » fourni par le
système s'affiche et les champs contiennent toujours 10:30, 11:30 et 3 ; arrêter le système puis
renvoyer la demande : un message indique que le système est injoignable et la saisie est toujours
là.

**Acceptance Scenarios**:

1. **Given** une réservation d'Atlas le 2027-01-15 de 10:00 à 11:00 et la vue d'Atlas pour cette date, **When** l'utilisateur demande une réservation de 10:30 à 11:30 pour 3 participants, **Then** le motif « créneau déjà réservé » fourni par le système est affiché, aucune réservation n'est ajoutée à la vue et les champs contiennent toujours 10:30, 11:30 et 3.
2. **Given** la vue d'Atlas (capacité 8) pour une date future, **When** l'utilisateur demande une réservation sur un créneau libre pour 9 participants, **Then** le motif « capacité dépassée » fourni par le système est affiché (il indique la capacité de la salle) et la saisie est conservée.
3. **Given** la vue d'Atlas pour une date future, **When** l'utilisateur ouvre la liste des heures de début ou de fin, **Then** elle propose exactement les 48 heures de 00:00 à 23:30 par pas de 30 minutes, et aucune autre heure (par exemple 14:20) ne peut être saisie.
4. **Given** le moment présent est le 2027-01-15 à 10:12 et la vue d'Atlas pour cette date, **When** l'utilisateur demande une réservation de 09:00 à 10:00, **Then** le motif « créneau dans le passé » fourni par le système est affiché et la saisie est conservée.
5. **Given** une demande dont l'heure de fin précède l'heure de début ou dont le nombre de participants vaut 0, **When** l'utilisateur la soumet, **Then** l'interface la transmet au système et affiche le motif qu'il fournit (« créneau invalide » ou « nombre de participants invalide »), sans l'avoir bloquée elle-même au nom d'une règle métier.
6. **Given** le moment présent est le 2027-01-15 à 11:20 et la vue d'Atlas pour cette date affichant une réservation de 10:00 à 11:00, **When** l'utilisateur en demande et en confirme l'annulation, **Then** le motif « réservation terminée » fourni par le système est affiché et la réservation reste affichée.
7. **Given** la vue affiche une réservation qui a entre-temps cessé d'exister dans le système, **When** l'utilisateur en confirme l'annulation, **Then** le motif « réservation inconnue » fourni par le système est affiché.
8. **Given** le système est injoignable, **When** l'utilisateur demande une réservation, **Then** un message indique clairement que le système est injoignable et qu'aucune réservation n'a pu être faite, distinct de tout motif de refus, et la saisie est conservée.
9. **Given** le système est injoignable, **When** l'utilisateur ouvre l'interface ou change de salle ou de date, **Then** un message indique clairement que le système est injoignable, et l'interface n'affiche ni liste de salles vide ni journée « sans réservation » trompeuses.
10. **Given** un refus vient d'être affiché, **When** l'utilisateur corrige sa saisie et que le système accepte la nouvelle demande, **Then** le motif de refus n'est plus affiché et le message de confirmation le remplace.

---

### Edge Cases

- Journée sans réservation : la vue l'indique explicitement (US1-4), ce qui la distingue d'une vue en cours de chargement ou en échec (système injoignable).
- Changement de salle ou de date : la vue affiche uniquement les réservations de la salle et de la date choisies en dernier ; une réponse arrivée pour un choix précédent n'est jamais affichée à la place de celle du choix courant.
- Demande en cours : tant que le système n'a pas répondu à une demande de réservation ou d'annulation, l'utilisateur voit qu'elle est en cours et ne peut pas la soumettre une seconde fois par un double clic.
- Champ vide ou valeur que le système ne peut pas lire (heure non choisie, nombre absent) : la demande est transmise et le rejet « demande illisible » du système est affiché comme tout autre refus, saisie conservée. En dehors du choix des heures dans la liste par 30 minutes (FR-015), l'interface ne refuse elle-même aucune demande au nom d'une règle métier.
- Heure de fin choisie égale ou antérieure à l'heure de début (par exemple 14:00 → 13:00, ou fin à 00:00) : les deux listes proposent les mêmes heures sans filtrer l'une selon l'autre ; la demande est transmise et le refus « créneau invalide » du système est affiché.
- Refus « horaires non alignés » : il ne peut pas être provoqué depuis l'interface (FR-015) ; s'il était néanmoins renvoyé par le système, il serait affiché comme tout autre refus (FR-009).
- Réservation acceptée mais vue impossible à mettre à jour (système devenu injoignable juste après) : le message de confirmation avec le numéro reste affiché, et un message indique que la vue n'a pas pu être mise à jour.
- Annulation d'une réservation terminée ou en cours : le bouton d'annulation est proposé pour toute réservation affichée ; c'est le système qui accepte (réservation en cours) ou refuse (« réservation terminée »).
- Système qui ne répond pas dans les 10 secondes (FR-011) : la demande cesse d'être « en cours », le message d'indisponibilité s'affiche et l'utilisateur peut réessayer. Pour une réservation ou une annulation, le message précise que son résultat n'a pas pu être confirmé et invite à vérifier la vue de la journée, puisque le système a pu la traiter malgré tout ; une réponse arrivée après ce délai est ignorée.
- Le système revient après avoir été injoignable : l'utilisateur peut relancer sa demande ou changer de salle ou de date sans recharger l'interface ni ressaisir ce qu'il avait saisi.
- Date passée choisie : la consultation est possible ; une demande de réservation sur cette date est transmise et refusée par le système (« créneau dans le passé »).

## Exigences *(obligatoire)*

### Functional Requirements

- **FR-001**: Le système DOIT permettre de consulter la liste de toutes les salles, avec pour chacune son nom et sa capacité. C'est la seule capacité ajoutée au système par cette fonctionnalité ; elle ne modifie aucune règle de 001 ni de 002.
- **FR-002**: L'interface DOIT permettre à l'utilisateur de choisir une salle parmi la liste des salles fournie par le système (FR-001), dans l'ordre où le système la fournit, en présentant pour chacune son nom et sa capacité, sans qu'il ait à saisir ni à connaître le nom d'une salle. À l'ouverture, la première salle de la liste est sélectionnée, si bien que la journée du jour de cette salle s'affiche sans action de l'utilisateur.
- **FR-003**: L'interface DOIT permettre de choisir une date quelconque, passée ou future, et DOIT proposer par défaut la date du jour.
- **FR-004**: Pour la salle et la date choisies, l'interface DOIT afficher les réservations fournies par la consultation du système (FR-009 de 001, FR-003 de 002), triées par heure de début croissante, avec pour chacune l'heure de début, l'heure de fin, le nombre de participants et le numéro de réservation. Tout changement de salle ou de date DOIT mettre la vue à jour sans autre action de l'utilisateur.
- **FR-005**: Lorsque la journée choisie ne compte aucune réservation, l'interface DOIT l'indiquer par un message explicite, distinct de l'état « chargement en cours » et de l'état « système injoignable ».
- **FR-006**: Depuis la vue d'une salle et d'une date, l'interface DOIT permettre de demander la réservation de cette salle à cette date en indiquant l'heure de début, l'heure de fin (choisies selon FR-015) et le nombre de participants.
- **FR-007**: Pour chaque réservation affichée, l'interface DOIT permettre d'en demander l'annulation. Avant toute transmission au système, elle DOIT demander une confirmation qui rappelle le numéro et les horaires de la réservation ; si l'utilisateur renonce, rien n'est transmis.
- **FR-008**: Après chaque réservation ou annulation acceptée par le système, l'interface DOIT mettre à jour la vue de la journée sans action de l'utilisateur et afficher un message de confirmation qui rappelle le numéro de réservation ainsi que la salle, la date, les horaires et le nombre de participants fournis par le système. Après une réservation acceptée, l'heure de début, l'heure de fin et le nombre de participants DOIVENT être remis à vide ; la salle et la date choisies sont conservées.
- **FR-009**: Lorsque le système refuse une demande (motifs de FR-007 et FR-012 de 001, motifs de FR-008 et FR-009 de 002), l'interface DOIT afficher le motif tel que le système le fournit, DOIT conserver intégralement la saisie de l'utilisateur (salle, date, heures, nombre de participants) et NE DOIT pas modifier la vue de la journée.
- **FR-010**: L'interface NE DOIT ni redéfinir, ni anticiper, ni contredire les règles métier de 001 et 002 : elle ne refuse elle-même aucune demande au nom de ces règles, transmet chaque demande confirmée au système et affiche sa décision. Seule exception : le choix des heures dans une liste par tranches de 30 minutes (FR-015). Aucune autre restriction n'est appliquée (pas de filtrage de l'heure de fin selon l'heure de début, des heures passées, ni du nombre de participants selon la capacité).
- **FR-011**: Lorsque le système est injoignable ou ne répond pas dans un délai de 10 secondes, l'interface DOIT l'indiquer par un message clair, distinct de tout motif de refus, qui précise que l'action n'a pas pu aboutir ; la saisie de l'utilisateur DOIT être conservée et l'utilisateur DOIT pouvoir réessayer sans recharger l'interface.
- **FR-012**: Un message de refus, d'indisponibilité ou de confirmation DOIT rester affiché jusqu'à la prochaine action de l'utilisateur qui le rend caduc (nouvelle demande, changement de salle ou de date) ; il NE DOIT jamais s'afficher en même temps qu'un message contradictoire sur la même action.
- **FR-013**: Pendant le traitement d'une demande de réservation ou d'annulation, l'interface DOIT indiquer que la demande est en cours et NE DOIT pas permettre de la soumettre une seconde fois.
- **FR-014**: L'interface DOIT être rédigée en français, et chacun de ses champs et actions DOIT porter un libellé visible et être utilisable au clavier.
- **FR-015**: L'heure de début et l'heure de fin DOIVENT être choisies dans une liste des 48 heures de 00:00 à 23:30 par pas de 30 minutes, identique pour le début et la fin, et qui comporte en plus un état « non choisi », valeur initiale de chaque liste ; aucune saisie libre d'heure n'est possible. Cette présentation reprend l'alignement sur 30 minutes de FR-011 de 001 sans le redéfinir : le système reste seul juge de la validité de la demande.

### Key Entities

- **Salle** (entité de 001) : nom et capacité, désormais consultables sous forme de liste (FR-001).
- **Réservation** (entité de 001 enrichie par 002) : numéro, salle, date, heure de début, heure de fin, nombre de participants. L'interface en affiche les éléments tels que le système les fournit.
- **Décision du système** : réponse à une demande de réservation ou d'annulation : acceptation (avec la réservation concernée et son numéro) ou refus (avec un motif unique). L'interface la présente telle quelle.
- **Saisie en cours** : salle et date choisies, heures de début et de fin et nombre de participants saisis ; elle survit à tout refus et à toute indisponibilité du système.

## Success Criteria *(obligatoire)*

### Measurable Outcomes

- **SC-001**: Un utilisateur qui découvre l'interface, sans documentation de l'API, consulte une journée, réserve un créneau libre puis l'annule en moins de 2 minutes au total.
- **SC-002**: 100 % des fonctions existantes de 001 et 002 (réserver, consulter une journée, annuler) sont utilisables depuis l'interface, sans saisir d'adresse, de nom de salle ni de commande technique.
- **SC-003**: Après 100 % des réservations et annulations acceptées, la vue de la journée reflète le changement et le message de confirmation indique le numéro de réservation, en moins de 2 secondes et sans action de l'utilisateur (système local, conditions normales).
- **SC-004**: Pour 100 % des refus prévus par 001 et 002 qui peuvent être provoqués depuis l'interface (tous sauf « horaires non alignés », écarté par FR-015), le motif affiché est celui fourni par le système et la saisie de l'utilisateur est intacte, vérifié par les scénarios d'acceptation de US4.
- **SC-005**: Lorsque le système est injoignable ou ne répond pas dans les 10 secondes, 100 % des tentatives (ouverture, changement de salle ou de date, réservation, annulation) produisent un message d'indisponibilité, jamais une vue vide trompeuse ni un message de succès, et la saisie est conservée.
- **SC-006**: Pour toute salle et toute date, la vue affiche exactement les réservations fournies par le système pour cette salle et cette date, sans omission ni intrus, dans l'ordre chronologique.

## Assumptions

- Les règles de réservation, d'annulation, de consultation et leurs motifs sont ceux de 001 et 002, inchangés ; seule la consultation de la liste des salles (FR-001) est ajoutée au système. Les salles restent prédéfinies : leur création, modification et suppression sont hors périmètre.
- La « date du jour » est celle du fuseau horaire unique des salles (hypothèse de 001) ; l'utilisateur est supposé se trouver dans ce fuseau.
- Le texte exact des motifs de refus est celui fourni par le système, en français ; l'interface ne le traduit ni ne le reformule, et peut seulement le présenter (mise en forme, emplacement).
- Aucune authentification n'est requise (hors périmètre, comme dans 001 et 002) : tout utilisateur de l'interface peut réserver et annuler toute réservation affichée.
- Le POC fonctionne avec un seul utilisateur à la fois (hypothèse de 001) : la mise à jour automatique de la vue lorsqu'une autre personne modifie les réservations est hors périmètre ; la vue est mise à jour à chaque choix de salle ou de date et après chaque action acceptée.
- L'interface vise un navigateur web récent sur ordinateur ; une adaptation spécifique aux mobiles, le fonctionnement hors ligne et la conformité à un niveau d'accessibilité formel sont hors périmètre au-delà de FR-014.
- La modification d'une réservation existante reste hors périmètre, comme dans 001 et 002.
