# Recherche (Phase 0) : Annulation d'une réservation

**Fonctionnalité** : `specs/002-booking-cancellation` | **Date** : 2026-12-16 | **Plan** : [plan.md](./plan.md)

La stack est celle de la fonctionnalité 001 et n'est **pas** rediscutée ici : Rust 2024, axum 0.8,
tokio, serde/serde_json, chrono, tower en test, stockage en mémoire, horloge injectée, domaine pur,
erreurs `{code, message}` en français (voir [research.md de 001](../001-room-booking/research.md),
R1 à R13). **Aucune dépendance n'est ajoutée.**

Ce document ne justifie que les décisions nouvelles. Chaque section suit le format
**Décision / Justification / Alternatives envisagées**.

---

## N1. Format du numéro de réservation

- **Décision** : entier non signé sur 64 bits (`u64`), attribué en ordre croissant à partir de `1`,
  jamais réutilisé. Représenté dans le JSON par un nombre entier (`"number": 3`) et dans l'URL par
  son écriture décimale (`/reservations/3`).
- **Justification** :
  - La spec accepte explicitement un numéro prévisible (clarification du 2026-12-16, hypothèses) ;
    il doit seulement pouvoir être « lu, noté et ressaisi ». Un petit entier est le format le plus
    simple pour cela.
  - Un compteur strictement croissant garantit par construction l'unicité toutes salles confondues
    et la non-réattribution (FR-001), y compris après annulation.
  - `u64` : aucun débordement atteignable dans un POC ; pas de cas d'erreur à spécifier.
- **Alternatives envisagées** :
  - UUID : illisible et difficile à ressaisir, et demande une crate (`uuid`) ou du code aléatoire.
    Rejeté (principe I ; la spec n'exige pas l'imprévisibilité).
  - Code court aléatoire (ex. `K7P2QX`) : demande une source d'aléa (`rand` ou équivalent) et une
    gestion des collisions, pour une propriété que la spec ne demande pas. Rejeté.
  - « Plus grand numéro existant + 1 » : après annulation de la dernière réservation, son numéro
    serait réattribué, ce qui viole FR-001. Rejeté.

## N2. Emplacement du compteur et atomicité

- **Décision** :
  - Le domaine reste pur : `validate_booking` reçoit le numéro à attribuer en paramètre
    (`number: u64`) et le recopie dans la réservation acceptée. Il ne connaît pas le compteur.
  - Côté API, le stockage devient une structure `Store { reservations: Vec<Reservation>,
    last_number: u64 }` (valeur initiale `0`), protégée par **un seul** `Mutex` dans `AppState`
    (champ `store`, qui remplace `reservations`).
  - Le gestionnaire `POST` prend le verrou, appelle `validate_booking(…, store.last_number + 1)`, et
    **seulement en cas d'acceptation** enregistre la réservation et pose
    `last_number = number`. Un refus ne consomme donc aucun numéro (US1-5).
- **Justification** : un seul verrou couvre « lire l'état, décider, enregistrer, incrémenter »,
  comme en 001 (R7) ; aucune question d'ordre entre deux verrous. Le domaine reste testable sans
  état partagé : un test fixe le numéro qu'il veut voir attribué.
- **Alternatives envisagées** :
  - `AtomicU64` séparé du `Mutex<Vec<_>>` : deux mécanismes de synchronisation pour une seule
    opération logique, et un risque de consommer un numéro sur un refus si l'incrément est mal
    placé. Rejeté.
  - Compteur global (`static`) dans le domaine : le domaine ne serait plus pur et les tests,
    exécutés en parallèle, partageraient le compteur. Rejeté.
  - Trait « générateur de numéros » injecté : abstraction « au cas où » (principe I). Rejeté.

## N3. Fonction de décision de l'annulation

- **Décision** : nouvelle fonction pure
  `validate_cancellation(number, existing, now) -> Result<usize, CancellationRefusal>` qui renvoie
  la **position** de la réservation à supprimer dans `existing`, ou un seul motif. Nouvelle
  énumération fermée `CancellationRefusal { UnknownReservation, ReservationEnded }`, déclarée dans
  l'ordre de priorité de FR-008. Le gestionnaire HTTP supprime l'élément à cette position, sous le
  même verrou, et renvoie la réservation retirée comme confirmation (FR-006).
- **Justification** : même schéma que `validate_booking` (décision pure, effet appliqué par
  l'appelant seulement en cas de succès) ; un refus ne modifie rien par construction (FR-008).
  Renvoyer la position évite une seconde recherche et toute ambiguïté.
- **Alternatives envisagées** :
  - Ajouter les deux motifs à l'énumération `Refusal` de 001 : mélangerait deux listes de priorité
    indépendantes (FR-007 de 001, FR-008 de 002) et obligerait chaque `match` à traiter des cas
    impossibles. Rejeté.
  - Fonction qui prend `&mut Vec<Reservation>` et supprime elle-même : mélange décision et effet,
    moins lisible dans les tests. Rejeté.

## N4. Forme de l'endpoint d'annulation

- **Décision** : `DELETE /reservations/{number}`.
  - Succès : `200 OK` avec la réservation annulée (schéma `Reservation`, numéro compris) — FR-006.
  - La salle n'apparaît pas dans le chemin : l'annulation se fait « en indiquant uniquement son
    numéro » (FR-004), et le numéro est unique toutes salles confondues (FR-001).
- **Justification** : la réservation devient une ressource identifiée par son numéro ; `DELETE` en
  exprime exactement la suppression. `200` plutôt que `204` car FR-006 exige une confirmation qui
  reprend le contenu de la réservation annulée.
- **Alternatives envisagées** :
  - `DELETE /rooms/{roomName}/reservations/{number}` : obligerait à fournir la salle, contraire à
    FR-004, et créerait des cas d'erreur sans exigence (numéro existant mais autre salle). Rejeté.
  - `POST /cancellations` avec un corps `{"number": …}` : rendrait FR-009 (« champ absent ou vide »)
    littéral, mais crée une pseudo-ressource « annulation » que rien ne permet de consulter.
    Rejeté au profit de la sémantique HTTP standard (voir N6 pour FR-009).
  - `204 No Content` : aucune confirmation lisible, contraire à FR-006. Rejeté.
  - Exposer aussi `GET /reservations/{number}` : aucune exigence ne le demande (principe I).
    Exclu.

## N5. Codes d'erreur et statuts HTTP de l'annulation

- **Décision** : même corps `{"code", "message"}` qu'en 001 (R11), messages en français.

  | Code | Motif | HTTP | Justification |
  |------|-------|------|---------------|
  | `INVALID_REQUEST` | demande sans numéro (FR-009, avant FR-008) | **400** | Code existant de 001, même sens : la demande ne peut pas être lue. |
  | `RESERVATION_NOT_FOUND` | 1. réservation inconnue (FR-008) | **404** | La ressource désignée par le chemin n'existe pas (jamais attribuée, mal recopiée ou déjà annulée). Même message dans tous ces cas : le système ne révèle pas si le numéro a existé (cas limite de la spec). |
  | `RESERVATION_ENDED` | 2. réservation terminée (FR-008) | **422** | Règle métier sur une ressource existante ; réessayer échouera toujours. Même raisonnement que `SLOT_IN_PAST` en 001 (R11). |

- **Justification** : cohérence avec la grille de 001 (404 ressource introuvable, 422 règle métier,
  400 illisible). Les codes sont nouveaux et stables ; ceux de 001 sont inchangés.
- **Alternatives envisagées** : `410 Gone` pour une réservation annulée : révélerait qu'elle a
  existé, contraire au cas limite « le système ne révèle pas si le numéro a existé », et exigerait
  de conserver les numéros annulés. Rejeté. `409 Conflict` pour une réservation terminée : aucun
  changement d'état du serveur ne rendrait la demande acceptable. Rejeté.

## N6. Lecture du numéro dans le chemin (FR-008, FR-009)

- **Décision** :
  - **Numéro absent ou vide** (`DELETE /reservations` ou `DELETE /reservations/`) : `400
    INVALID_REQUEST` (FR-009). Ces deux chemins sont déclarés explicitement dans le routeur pour
    la méthode `DELETE`, afin de renvoyer l'erreur du contrat plutôt que le 404 générique d'axum.
  - **Tout autre segment** est comparé à l'écriture décimale canonique d'un numéro attribué : un
    segment qui n'est pas composé uniquement de chiffres, qui commence par `0` (`0`, `007`), qui
    contient un signe ou une espace, ou qui dépasse `u64`, ne désigne aucune réservation et donne
    `404 RESERVATION_NOT_FOUND`. Concrètement, la couche API tente `u64::from_str` puis vérifie que
    la valeur réécrite en décimal est identique au segment ; à défaut, elle produit directement le
    motif « réservation inconnue », qui est de toute façon le premier dans l'ordre de FR-008.
- **Justification** : la spec range explicitement un numéro « mal recopié » parmi les réservations
  inconnues (cas limite) et réserve la demande illisible au seul numéro absent ou vide (FR-009).
  La comparaison canonique garantit qu'un numéro et une seule écriture désignent une réservation.
- **Alternatives envisagées** :
  - Rejeter un segment non numérique (`abc`) en `400 INVALID_REQUEST`, comme une date mal formée
    en 001 : contredirait le cas limite « mal recopié → réservation inconnue ». Rejeté.
  - Accepter `007` ou `+7` comme le numéro 7 : plusieurs écritures pour un même numéro, sans
    exigence. Rejeté (point signalé au relecteur dans le plan).

## N7. Évolution du contrat d'API

- **Décision** : le contrat de 002 ([contracts/openapi.yaml](./contracts/openapi.yaml), version
  `1.1.0`) est le contrat **complet et à jour** de l'API ; il remplace celui de 001, qui reste en
  l'état comme trace historique. Changements par rapport à 1.0.0 :
  - champ `number` (entier ≥ 1) **requis** dans le schéma `Reservation`, donc dans la réponse `201`
    du `POST` (FR-002) et dans chaque élément de la consultation (FR-003) ;
  - nouvelle opération `DELETE /reservations/{number}` ;
  - nouveaux codes `RESERVATION_NOT_FOUND` et `RESERVATION_ENDED`.
- **Justification** : l'ajout d'un champ en réponse est compatible pour un client existant ; aucun
  champ, statut ou code de 001 ne change (SC-004), d'où une version mineure.
- **Alternatives envisagées** : un contrat 002 ne décrivant que les ajouts : obligerait à lire deux
  fichiers pour connaître l'API. Rejeté.

## N8. Tests d'intégration nécessitant une réservation déjà terminée

- **Décision** : les tests d'intégration qui ont besoin d'une réservation terminée (US3-3, US3-4)
  construisent l'`AppState` avec un `Store` **pré-rempli** (champs publics, comme ceux de
  `AppState` en 001), puis appellent `DELETE` avec une horloge fixée après la fin du créneau.
- **Justification** : l'horloge est un pointeur de fonction fixe par état (R9 de 001) ; une
  réservation ne peut pas être créée par `POST` puis devenir « terminée » dans le même test sans
  rendre l'horloge mutable. Pré-remplir le stockage est plus simple et reste sans réseau.
- **Alternatives envisagées** : horloge réglable (fermeture lisant un `static` atomique) : ajoute un
  état global aux tests, exécutés en parallèle. Rejeté. Changer le type de l'horloge en
  `Box<dyn Fn>` : modification de 001 sans exigence. Rejeté.
