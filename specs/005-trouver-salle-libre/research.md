# Recherche (Phase 0) : Trouver une salle libre

**Fonctionnalité** : `specs/005-trouver-salle-libre` | **Date** : 2026-12-29 | **Plan** : [plan.md](./plan.md)

Les choix de [001](../001-room-booking/research.md) (R1 à R13),
[002](../002-booking-cancellation/research.md) (N1 à N8) et
[003](../003-booking-web-ui/research.md) (W1 à W10) sont repris sans être rediscutés : domaine pur,
horloge injectée, stockage en mémoire sous un verrou unique, erreurs `{code, message}`, réducteur
pur, `Api` et date du jour injectées, délai de 10 s, proxy Vite. **Aucune dépendance n'est
ajoutée**, ni en Rust ni en npm.

Chaque section suit le format **Décision / Justification / Alternatives envisagées**.

---

## S1. Opération : `GET /available-rooms`

- **Décision** : `GET /available-rooms?date=…&start=…&end=…&participants=…`, quatre paramètres de
  requête obligatoires.
- **Justification** : la recherche ne modifie rien (FR-001), donc `GET`, comme les consultations
  existantes. Un chemin de premier niveau reste hors de `/rooms/{roomName}/…`, où le segment qui
  suit `/rooms/` est un nom de salle.
- **Alternatives envisagées** :
  - `GET /rooms/available` : le segment `available` se confondrait avec un nom de salle. Rejeté.
  - Paramètres facultatifs sur `GET /rooms` : une même opération aurait deux formes de réponse et
    des erreurs que 003 exclut (« aucune erreur métier »). Rejeté.
  - `POST` avec corps JSON : réutiliserait l'analyse de la réservation, mais annonce une création
    alors que rien n'est enregistré. Rejeté.

## S2. Décision : réutiliser `validate_booking` salle par salle

- **Décision** : nouvelle fonction pure `find_available_rooms(search, rooms, existing, now)`. Pour
  chaque salle, elle appelle `validate_booking` **inchangée** avec les critères de la recherche et
  classe le résultat : `Ok` → salle proposée ; `CapacityExceeded` → salle trop petite ;
  `SlotAlreadyBooked` → salle prise ; tout autre refus → refus de la recherche. Le numéro passé en
  paramètre est sans effet : la réservation renvoyée est jetée, le compteur n'est pas lu.
- **Justification** : FR-002 définit une salle proposée par « la même demande de réservation serait
  acceptée ». Appeler la règle elle-même garantit cette équivalence, y compris si la règle évolue.
  L'ordre de FR-004 en découle aussi : les règles 2 à 5 de `validate_booking` ne dépendent pas de
  la salle et précèdent la capacité et le chevauchement ; la première salle suffit donc à produire
  le refus attendu.
- **Alternatives envisagées** :
  - Recopier les règles dans la recherche : deux versions à maintenir d'accord. Rejeté.
  - Extraire de `validate_booking` des fonctions communes (créneau, chevauchement) : aussi correct,
    mais remanie sans nécessité une fonction que 004 (modification, en cours) doit aussi utiliser ;
    risque de conflit pour aucun gain. Rejeté.

**Limite connue** : sans aucune salle configurée, aucun refus ne serait produit. Ce cas est exclu
par `default_rooms()`, comme dans 001.

## S3. Analyse des paramètres de requête

- **Décision** :
  - extraction par `Query<HashMap<String, String>>` ;
  - date et heures par `parse_date` et `parse_time`, au moyen d'une analyse commune avec la
    réservation (mêmes messages, même ordre) ;
  - participants : le texte est lu comme un **nombre JSON** (`serde_json::Number`), puis converti
    par `participants_to_i64`.
- **Justification** : un paramètre de requête est toujours du texte. Le lire comme un nombre JSON
  donne exactement la frontière de la réservation entre illisible et invalide : `0`, `-3` et `2.5`
  sont lisibles (`INVALID_PARTICIPANTS`) ; vide, `abc` et `"3"` sont illisibles
  (`INVALID_REQUEST`). Avec une `HashMap`, l'extraction n'échoue pas : le message désigne toujours
  un champ, comme l'exige FR-004.
- **Vérifié** le 2026-12-29 par un essai jetable avec les versions de `Cargo.lock` (axum 0.8.9) :

  | Paramètre reçu | Lecture |
  |----------------|---------|
  | absent, `p`, `p=`, `p=abc`, `p=%223%22`, `p=007`, `p=1e400`, `p=%FF`, `p=%` | illisible |
  | `p=3`, `p=0`, `p=-3`, `p=2.5`, `p=1e%2B30`, `p=%203` | nombre lisible |
  | `p=1&p=2` | dernière valeur retenue (`2`) |

- **Alternatives envisagées** :
  - Structure typée `participants: i64` : axum rejetterait `2.5` et `abc` de la même façon, avec
    son propre message. Rejeté.
  - Structure de champs `Option<String>` : un paramètre répété fait échouer toute l'extraction,
    sans désigner de champ. Rejeté.
  - `str::parse::<f64>` : accepte `inf` et `NaN`, que la réservation ne peut pas recevoir. Rejeté.

## S4. Forme du résultat et absence de salle

- **Décision** : `200` avec `{ "rooms": [Room…], "message"?: "…" }`. `message` est présent si et
  seulement si `rooms` est vide. Le domaine distingue les deux causes par une énumération ; la
  couche API écrit le texte français.
- **Justification** : FR-005 interdit de traiter l'absence de salle comme un refus, donc ni statut
  4xx ni code d'erreur. La forme est celle de `DayReservations` (`message` si la liste est vide).
- **Alternatives envisagées** :
  - Tableau nu comme `GET /rooms` : pas de place pour le message. Rejeté.
  - Champ `reason` stable en plus du message : aucun client ne s'en servirait, l'interface affiche
    le texte tel quel (FR-007). Rejeté (YAGNI).
  - Rappeler les critères dans la réponse : l'interface les a déjà et les garde inchangés tant que
    le résultat est affiché (FR-010). Rejeté.

## S5. État de la recherche : un réducteur qui enveloppe celui de 003

- **Décision** : nouveau module `frontend/src/search.ts`. L'état de l'application devient
  `{ screen: ScreenState, search: SearchState }`. Le réducteur pur `reduceApp` traite les
  événements de la recherche et délègue les autres à `reduce` (003), avant d'appliquer les règles
  croisées (FR-010). Dans `state.ts`, seule la fonction `requestDay` devient exportée.
- **Justification** : FR-006 demande des critères indépendants de la vue de la journée. Les tests
  de 003 comparent l'état initial **complet** (`state.test.ts`, `initial(…)` avec `toEqual`) : un
  champ de plus dans `ScreenState` obligerait à les modifier. Enfin 004 modifie `state.ts` en
  parallèle : les deux branches se croisent ainsi le moins possible.
- **Alternatives envisagées** :
  - Étendre `ScreenState` et `reduce` : modifie un test de 003 et augmente les conflits avec 004.
    Rejeté.
  - Un second `useReducer` indépendant : une réservation issue de la recherche change les deux
    états à la fois (FR-009) ; il faudrait les synchroniser par des effets. Rejeté.

## S6. Deux emplacements de messages

- **Décision** : refus et pannes de la recherche, ou d'une réservation qui en est issue,
  s'affichent dans la zone de recherche. La confirmation d'une réservation issue de la recherche
  utilise l'emplacement de message de 003, à côté de la journée qu'elle a mise à jour. Règles
  d'effacement : [data-model.md](./data-model.md) §3.
- **Justification** : après une réservation sans réponse, l'utilisateur est invité à vérifier la
  journée de la salle. Il change donc la salle de la vue, ce qui efface le message de 003 (FR-012
  de 003) : dans la zone de recherche, la consigne reste lisible. À l'inverse, la confirmation
  devient caduque dès que la vue change ou qu'une autre action part ; l'emplacement de 003 applique
  déjà ces règles.
- **Alternatives envisagées** :
  - Un seul emplacement : modifier un critère effacerait un message de la vue de la journée, et
    changer la vue effacerait un refus de recherche. Rejeté.
  - Confirmation dans la zone de recherche : « n° 5 confirmée » pourrait rester affiché à côté de
    « n° 5 annulée ». Rejeté.

## S7. Libellés propres à la recherche

- **Décision** : les champs de recherche portent des libellés visibles différents de ceux du
  formulaire de 003 ([contracts/ui.md](./contracts/ui.md) §1). Le bouton de chaque salle affiche
  « Réserver » et a pour nom accessible « Réserver la salle {nom} ».
- **Justification** : deux champs « Date » ou « Heure de début » sur le même écran seraient ambigus
  pour l'utilisateur, surtout avec un lecteur d'écran. Les tests de 003 cherchent aussi ces
  libellés comme uniques et restent ainsi valables (SC-006).
- **Alternative envisagée** : mêmes libellés, distingués par la zone : obligerait à réécrire les
  recherches des tests de 003. Rejeté.
