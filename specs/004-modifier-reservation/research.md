# Recherche (Phase 0) : Modification d'une réservation

**Fonctionnalité** : `specs/004-modifier-reservation` | **Date** : 2026-12-29 | **Plan** : [plan.md](./plan.md)

Ce qui est acquis n'est **pas** rediscuté : stack, stockage en mémoire, horloge injectée, domaine
pur et erreurs `{code, message}` ([001](../001-room-booking/research.md), R1 à R13) ; numéro,
`Store` et écriture canonique du numéro ([002](../002-booking-cancellation/research.md), N1 à N8) ;
outillage du front-end, réducteur pur, `Api` injectée, classement des réponses, saisies transmises
sans règle client et relecture de la journée ([003](../003-booking-web-ui/research.md), W1 à W10).
**Aucune dépendance n'est ajoutée**, ni en Rust ni en TypeScript.

Seuls les choix nouveaux figurent ci-dessous.

---

## M1. Opération : `PATCH /reservations/{number}` avec un corps partiel

- **Décision** : `PATCH /reservations/{number}`, corps JSON contenant un à quatre des champs `date`,
  `start`, `end`, `participants`. Succès : `200` et la réservation résultante (schéma `Reservation`
  existant). Contrat : version `1.3.0` (ajout compatible).
- **Justification** : FR-001 demande que tout élément non indiqué soit conservé, ce qui est la
  sémantique de `PATCH`. Le chemin est celui de l'annulation (002) : le numéro suffit. Les champs
  portent les mêmes noms et formats que `BookingRequest`.
- **Alternatives envisagées** :
  - `PUT` : exige une représentation complète, contraire à FR-001. Rejeté.
  - `POST /reservations/{number}/modification` : chemin propre à une action, sans gain. Rejeté.
  - Format JSON Merge Patch (`application/merge-patch+json`) : `null` y signifie « supprimer », alors
    qu'ici un élément vide est illisible (FR-008). Le type reste `application/json`. Rejeté.

## M2. Réutiliser `validate_booking` sur la réservation résultante

- **Décision** : une fonction pure `validate_modification` cherche la réservation, vérifie qu'elle
  n'est pas terminée, compose la réservation résultante (éléments indiqués, sinon valeurs actuelles),
  puis appelle `validate_booking` **sans la modifier**, avec les réservations existantes privées de
  celle qu'on modifie (copie filtrée) et avec le numéro actuel.
- **Justification** : SC-002 définit la modification par équivalence avec une nouvelle réservation.
  Réutiliser la fonction garantit cette équivalence, l'ordre des motifs 3 à 8 de FR-007 et
  l'exclusion de FR-004 sans dupliquer une seule règle. La copie est négligeable à l'échelle du POC.
- **Alternatives envisagées** :
  - Paramètre « numéro à ignorer » dans `validate_booking` : modifie une signature et ses appels dans
    toute la suite de 001, sans bénéfice observable. Rejeté.
  - Annuler puis réserver de nouveau dans le gestionnaire : état intermédiaire à restaurer en cas de
    refus, contraire à l'esprit de FR-007. Rejeté.
  - Extraire chaque règle dans sa propre fonction : abstraction sans second besoin. Rejeté.

## M3. Motifs de refus : une énumération qui enveloppe `Refusal`

- **Décision** : `ModificationRefusal { UnknownReservation, ReservationEnded, Rule(Refusal) }`.
  Aucun code nouveau : `RESERVATION_NOT_FOUND` (404), `RESERVATION_ENDED` (422), puis la
  correspondance existante de `Refusal`. Seul le message de `RESERVATION_ENDED` diffère : « Réservation
  terminée : une réservation déjà terminée ne peut plus être modifiée. »
- **Justification** : le code identifie le motif, le message l'explique ; celui de 002 (« ne peut plus
  être annulée ») serait faux ici. `Rule` conserve la correspondance unique motif → code de 001.
- **Alternatives envisagées** :
  - Réutiliser `CancellationRefusal` : son message parle d'annulation. Rejeté.
  - Code `RESERVATION_NOT_MODIFIABLE` : doublon de `RESERVATION_ENDED`. Rejeté.
- **Remarque** : `Rule(RoomNotFound)` ne peut pas se produire (la salle est conservée, FR-007). La
  correspondance existante s'applique si un défaut le provoquait, plutôt qu'une panique.

## M4. Demandes illisibles : distinguer « absent » de « vide »

- **Décision** : l'analyse du corps se fait champ par champ sur l'objet JSON, comme `parse_booking` :
  - clé absente → élément conservé ;
  - clé présente mais illisible (`null`, `""`, mauvais type, `25:00`, `2027-02-30`) →
    `400 INVALID_REQUEST` avec le message existant du champ, dans l'ordre date, début, fin,
    participants ;
  - aucune des quatre clés (`{}` ou seulement des clés inconnues) → `400` : « Indiquez au moins un
    élément à modifier : la date, l'heure de début, l'heure de fin ou le nombre de participants. » ;
  - corps absent, non JSON, ou JSON qui n'est pas un objet → `400`, message générique existant ;
  - `PATCH /reservations` et `PATCH /reservations/` → `400` : « Indiquez le numéro de la réservation à
    modifier. », sans lire le corps.

  Le corps est analysé **avant** le numéro : une demande illisible sur un numéro inconnu ou mal écrit
  donne `400`. Un numéro mal écrit avec un corps lisible donne `404` (règle de 002, N6).
- **Justification** : FR-008 et cas limites. Une désérialisation vers `Option<T>` confondrait `null` et
  l'absence, et traiterait donc un élément vide comme un élément à conserver.
- **Alternatives envisagées** : `Option<Option<T>>` avec un désérialiseur dédié : plus obscur que la
  lecture directe de l'objet, et sans message par champ. Rejeté.

## M5. Remplacement en place, sous le même verrou

- **Décision** : en cas d'acceptation, `store.reservations[position]` reçoit la réservation résultante
  sous le verrou qui a servi à la décision ; `store.last_number` n'est ni lu ni modifié.
- **Justification** : une seule affectation, donc jamais d'application partielle (FR-007) ni de numéro
  consommé (FR-002). La propriété sur laquelle repose la récupération du verrou empoisonné
  (`lock_store`) est conservée. L'ordre du stockage n'est pas observable : la consultation trie.
- **Alternatives envisagées** : retirer puis ajouter : deux étapes pour le même résultat. Rejeté.

## M6. L'interface envoie toujours les quatre éléments

- **Décision** : l'enregistrement transmet `date`, `start`, `end` et `participants` tels qu'affichés
  dans la modification, même inchangés (`participants` passe par `toParticipants`, W7).
- **Justification** :
  - enregistrer sans rien changer doit être accepté (cas limite « valeurs identiques ») ; n'envoyer
    que les différences produirait une demande vide, donc illisible ;
  - une date vidée est envoyée `""` et refusée par le système, jamais remplacée en silence ;
  - la demande porte des valeurs absolues : la renvoyer après une indisponibilité est sans danger,
    même si la première a été appliquée.
- **Alternatives envisagées** : n'envoyer que les champs modifiés : cas particulier à traiter côté
  client, contraire à FR-010 de 003. Rejeté.

## M7. Formulaire de modification distinct, état séparé

- **Décision** : l'état de l'écran reçoit un champ `edit` (réservation d'origine et saisie), distinct de
  `form`. La modification s'affiche dans un second `<form>` nommé, entre la journée et les messages. Les
  champs « Heure de début », « Heure de fin » et « Nombre de participants » sont extraits de
  `BookingForm` dans un composant commun `SlotFields`, utilisé par les deux formulaires.
- **Justification** : FR-014 interdit d'effacer la saisie de nouvelle réservation. Un état séparé le
  garantit par construction. `SlotFields` a deux usages réels dès cette fonctionnalité.
- **Alternatives envisagées** :
  - Réutiliser le formulaire « Nouvelle réservation » dans un mode « modification » : écrase la saisie
    en cours. Rejeté.
  - Édition dans la ligne du tableau : la ligne disparaît quand la journée est relue, la saisie avec
    elle. Rejeté.
- **Clavier** : à l'ouverture, le focus va sur le champ « Date » de la modification. `Échap` n'abandonne
  **pas** : cette touche ferme aussi les listes et calendriers natifs, et ferait perdre la saisie.
