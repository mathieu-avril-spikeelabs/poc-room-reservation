# Recherche (Phase 0) : Réservation de salles de réunion

**Fonctionnalité** : `specs/001-room-booking` | **Date** : 2026-12-15 | **Plan** : [plan.md](./plan.md)

Ce document lève les inconnues du contexte technique et justifie chaque dépendance externe
(constitution, principe I : besoin, alternatives envisagées, raison du choix). Chaque section
suit le format **Décision / Justification / Alternatives envisagées**.

Versions relevées sur crates.io le 2026-12-15 ; le plan fixe la version mineure, Cargo choisit
le dernier correctif compatible.

---

## R1. Langage, édition et toolchain

- **Décision** : Rust, édition 2024, toolchain stable. `rust-version = "1.85"` dans
  `Cargo.toml` (première version stable à supporter l'édition 2024). Pas de fichier
  `rust-toolchain.toml`.
- **Justification** : choix imposé par le contexte technique. Déclarer `rust-version` donne un
  message d'erreur clair sur une toolchain trop ancienne sans imposer une version précise à
  rustup (principe V : aucune configuration manuelle dans une session cloud qui fournit déjà
  `cargo`).
- **Alternatives envisagées** : épingler une version exacte via `rust-toolchain.toml`. Rejeté :
  cela déclencherait un téléchargement de toolchain dans un environnement neuf, ce qui ne sert
  aucune exigence.

## R2. Framework HTTP : `axum` 0.8

- **Besoin** : exposer une API REST JSON (routage, extraction du chemin, de la requête et du
  corps JSON, codes HTTP). La bibliothèque standard n'offre qu'un `TcpListener` : il faudrait
  écrire à la main l'analyse HTTP/1.1, ce qui est hors sujet pour un POC sur des règles de
  réservation.
- **Décision** : `axum = { version = "0.8", default-features = false, features = ["http1", "json", "query", "tokio"] }`.
- **Justification** :
  - Un `Router` axum est un `tower::Service` : les tests d'intégration l'appellent directement
    avec `oneshot(requête)`, **sans ouvrir de port réseau** (exigence de conception n° 6).
  - Les extracteurs (`Path`, `Query`, `Json`) peuvent être reçus sous la forme
    `Result<Json<T>, JsonRejection>` : on transforme alors toute requête illisible en une
    erreur au format du contrat (`INVALID_REQUEST`), au lieu de la réponse texte par défaut.
  - `default-features = false` retire `http2`, `form`, `matched-path`, `original-uri` et
    `tower-log`, qui ne répondent à aucune exigence.
  - `axum::body::to_bytes` permet de lire le corps des réponses dans les tests sans ajouter
    `http-body-util`.
- **Alternatives envisagées** :
  - `actix-web` : runtime propre, macros plus lourdes, tests via `actix_web::test` (sans port,
    lui aussi). Rejeté : plus de dépendances transitives et un modèle moins direct que « un
    routeur = une fonction requête → réponse ».
  - `hyper` seul : routage et (dé)sérialisation à écrire à la main. Rejeté : plus de code à
    maintenir pour aucun gain pédagogique.
  - `tiny_http` (synchrone, sans runtime async) : supprimerait `tokio`, mais n'offre ni routage,
    ni extracteurs, ni appel du serveur en mémoire. Il faudrait ouvrir un port dans les tests
    ou écrire une couche d'adaptation. Rejeté.

## R3. Runtime asynchrone : `tokio` 1

- **Besoin** : axum s'exécute sur un runtime async ; la bibliothèque standard n'en fournit pas.
- **Décision** : `tokio = { version = "1", features = ["macros", "rt-multi-thread", "net"] }`.
  `net` sert à `TcpListener` dans `main.rs`, `macros` à `#[tokio::main]` et `#[tokio::test]`.
- **Justification** : c'est le runtime dont dépend axum (feature `tokio`) ; en choisir un autre
  est impossible. On n'active que les fonctionnalités utilisées (pas de `full`).
- **Alternatives envisagées** : `async-std`, `smol`. Incompatibles avec axum. Rejetés.

## R4. Sérialisation JSON : `serde` 1 + `serde_json` 1

- **Besoin** : lire les corps de requête JSON et produire les réponses JSON.
- **Décision** : `serde = { version = "1", features = ["derive"] }`, `serde_json = "1"`.
- **Justification** : l'extracteur `Json` d'axum repose sur ces crates ; elles sont donc déjà
  dans l'arbre de dépendances. Les déclarer explicitement sert à dériver
  `Deserialize`/`Serialize` sur les structures d'échange (DTO) et à manipuler
  `serde_json::Number` pour le nombre de participants (voir R8).
- **Alternatives envisagées** : écrire le JSON à la main (`format!`). Rejeté : échappement des
  chaînes (noms de salles accentués) et analyse du JSON entrant source d'erreurs, pour aucun
  gain.

## R5. Dates et heures : `chrono` 0.4 (features `std` + `clock` uniquement)

- **Besoin** :
  1. valider une date calendaire (`2027-02-30` invalide, années bissextiles) et des heures ;
  2. comparer un créneau au « moment de la demande » (FR-006) ;
  3. lire l'heure courante **dans le fuseau du lieu des salles** (hypothèse de la spec), et
     non en UTC. La bibliothèque standard ne fournit que `SystemTime` (UTC, sans calendrier
     ni fuseau). La base des fuseaux (heure d'été comprise) ne se réécrit pas raisonnablement
     à la main.
- **Décision** : `chrono = { version = "0.4", default-features = false, features = ["std", "clock"] }`.
  - Le domaine manipule uniquement `NaiveDate`, `NaiveTime` et `NaiveDateTime` : des valeurs
    « murales », sans fuseau. C'est exactement le modèle de la spec (un fuseau unique, implicite).
  - Seul `main.rs` lit l'horloge : `chrono::Local::now().naive_local()`, qui applique le fuseau
    du système (variable `TZ` ou `/etc/localtime`).
  - Pas de feature `serde` : les formats `YYYY-MM-DD` et `HH:MM` sont lus et écrits
    explicitement dans la couche API (`NaiveDate::parse_from_str(s, "%Y-%m-%d")`,
    `NaiveTime::parse_from_str(s, "%H:%M")`, `format("%H:%M")`). La sérialisation serde de
    `NaiveTime` produit `HH:MM:SS`, ce qui contredit le contrat.
- **Alternatives envisagées** :
  - `time` 0.3 : API équivalente pour les dates. Mais l'obtention du décalage local
    (`OffsetDateTime::now_local`) échoue volontairement sous Unix dès que le processus a
    plusieurs threads, ce qui est le cas avec le runtime tokio multi-thread. Rejeté.
  - `jiff` : gestion complète des fuseaux, mais embarque sa propre base de fuseaux et une API
    plus large que le besoin. Rejeté au profit de la crate la plus répandue.
  - Type date maison + UTC : rejeté, car le moment de la demande serait faux d'une à deux
    heures en France (hypothèse « fuseau du lieu des salles »).

## R6. Dépendance de test : `tower` 0.5 (feature `util`, `[dev-dependencies]` uniquement)

- **Besoin** : appeler le routeur axum en mémoire dans les tests (`ServiceExt::oneshot`). axum
  ne réexporte pas ce trait.
- **Décision** : `tower = { version = "0.5", features = ["util"] }` en `[dev-dependencies]`.
- **Justification** : axum dépend déjà de `tower` ; la crate ne coûte donc aucune compilation
  supplémentaire et n'entre pas dans le binaire livré.
- **Alternatives envisagées** : démarrer le serveur sur un port éphémère et l'interroger avec un
  client HTTP (`reqwest`). Rejeté : une dépendance lourde de plus, un port réseau ouvert et des
  tests plus lents et plus fragiles.

## R7. Stockage : en mémoire (`Mutex<Vec<Reservation>>`)

- **Décision** : les réservations vivent dans un `std::sync::Mutex<Vec<Reservation>>` porté par
  l'état partagé de l'application ; elles sont perdues à l'arrêt du serveur.
- **Justification** :
  - La spec n'exige aucune persistance entre deux démarrages ; la constitution (« Persistance »)
    demande la solution la plus simple compatible avec le principe V.
  - Aucune dépendance, aucune migration, aucun fichier : `cargo test` suffit (principe V).
  - Le volume du POC (quelques salles, quelques dizaines de réservations) rend la recherche
    linéaire dans un `Vec` triviale.
  - Le `Mutex` est imposé par axum (état partagé `Send + Sync`). Le verrou est tenu pendant
    « valider puis enregistrer », ce qui rend l'opération atomique sans effort supplémentaire,
    même si la concurrence est hors périmètre.
  - Pas de trait « dépôt » (repository) : une seule implémentation existe, l'abstraction serait
    du « au cas où » (principe I).
- **Alternatives envisagées** :
  - SQLite via `rusqlite` (feature `bundled`) : compile SQLite depuis les sources C, donc exige
    un compilateur C sur la machine (dépendance système) et allonge la première compilation.
    Apporte une persistance que la spec ne demande pas. Rejeté.
  - Fichier JSON local : gestion d'erreurs d'E/S, de chemin et de concurrence d'écriture sans
    exigence associée. Rejeté.
  - Une future spec exigeant la persistance pourra remplacer le `Vec` : le domaine ne dépend
    pas du stockage, il reçoit une tranche `&[Reservation]`.

## R8. Format des dates, heures et nombres dans l'API

- **Décision** :
  - Date : chaîne ISO 8601 calendaire `YYYY-MM-DD` (ex. `2027-01-15`), date réelle obligatoire.
  - Heures : chaîne `HH:MM` sur 24 h, deux chiffres chacun, de `00:00` à `23:59`. `24:00`,
    `9:00` et `10:00:00` sont des formats invalides.
  - Fuseau : unique et implicite, celui du lieu des salles, qui est le fuseau local du serveur.
    Aucune date ou heure de l'API ne porte de décalage (`Z`, `+01:00`).
  - Participants : nombre JSON. Un entier, même nul ou négatif, est transmis au domaine, qui
    renvoie `INVALID_PARTICIPANTS` s'il n'est pas strictement positif. Un nombre non entier
    (`2.5`) produit aussi `INVALID_PARTICIPANTS` (FR-005 : « n'est pas un entier strictement
    positif »). Un entier au-delà des bornes de `i64` est ramené à `i64::MAX`/`i64::MIN`, ce qui
    préserve le motif (capacité dépassée ou participants invalides). Une valeur d'un autre type
    JSON (chaîne, `null`) rend la demande illisible (`INVALID_REQUEST`).
- **Justification** : formats demandés par le contexte technique et fidèles à la spec, qui
  raisonne en « heures et minutes » dans un fuseau unique. Une heure bien formée mais non
  alignée (`10:45`) est **lisible** : elle atteint le domaine, qui renvoie `MISALIGNED_TIMES`.
  Une heure mal formée (`25:00`) ne l'est pas.
- **Alternatives envisagées** : un horodatage complet RFC 3339 pour le début et la fin.
  Rejeté : il permettrait d'exprimer un créneau sur deux jours ou dans un autre fuseau, ce que
  la spec exclut (FR-010, fuseau unique). Le modèle « une date + deux heures » rend FR-010 vrai
  par construction.

## R9. Horloge contrôlable

- **Décision** : la fonction de validation reçoit `now: NaiveDateTime` en paramètre. L'état de
  l'application porte un pointeur de fonction `now: fn() -> NaiveDateTime`, appelé une seule
  fois par requête de réservation dans le gestionnaire HTTP. `main.rs` y place une fonction qui
  lit `chrono::Local::now().naive_local()` ; les tests d'intégration y placent une fermeture
  sans capture qui renvoie une date fixe (ex. 2027-01-15 10:12).
- **Justification** : les scénarios US1-7, US2-10 et US2-11 sont reproductibles quelle que soit
  la date réelle. Un simple pointeur de fonction suffit : pas de trait `Clock`, pas de générique,
  pas de `Box<dyn Fn>` (principe I).
- **Alternatives envisagées** : un trait `Clock` avec une implémentation système et une
  implémentation de test. Rejeté : deux types et un paramètre générique pour ce qu'un pointeur de
  fonction exprime en une ligne. Lire l'horloge dans le domaine : interdit par l'exigence de
  conception n° 2.

## R10. Salles prédéfinies au démarrage

- **Décision** : liste en dur dans le code, `rooms::default_rooms() -> Vec<Room>` :
  « Atlas » (capacité 8) et « Borée » (capacité 4). `main.rs` la passe à l'état de l'application ;
  les tests construisent leurs propres salles.
- **Justification** :
  - La spec fait de la gestion des salles un hors-périmètre et demande seulement qu'elles soient
    « fournies au démarrage ».
  - Aucune dépendance (un fichier TOML ou JSON demanderait une crate d'analyse ou du code
    d'analyse), aucun chemin à configurer, aucun cas d'erreur « fichier absent ou invalide » à
    spécifier et tester.
  - Les noms sont ceux de la spec (Atlas, capacité 8 ; Borée). La capacité de Borée n'est pas
    fixée par la spec : 4 est choisi pour que les deux salles diffèrent en capacité lors d'une
    démonstration.
  - Un test unitaire vérifie FR-001 sur cette liste : noms uniques, capacités strictement
    positives.
- **Alternatives envisagées** : fichier de configuration lu au démarrage. Rejeté (voir
  ci-dessus) ; à reconsidérer seulement si une spec demande de changer les salles sans
  recompiler.

## R11. Codes HTTP et format des erreurs

- **Décision** : toute erreur a pour corps `{"code": "<CODE>", "message": "<texte en français>"}`.
  Le `code` est stable (contrat) ; le `message` est destiné à l'humain et peut évoluer.

  | Code | Motif (FR-007) | HTTP | Justification |
  |------|----------------|------|---------------|
  | `ROOM_NOT_FOUND` | 1. salle inconnue | **404** | La salle est la ressource désignée par le chemin (`/rooms/{roomName}/…`) : elle n'existe pas. Code identique pour la réservation et la consultation (US3-4). |
  | `INVALID_SLOT` | 2. créneau invalide | **422** | La requête est bien formée mais sémantiquement incohérente (fin ≤ début). |
  | `MISALIGNED_TIMES` | 3. horaires non alignés | **422** | Heures lisibles mais contraires à la règle métier FR-011. |
  | `INVALID_PARTICIPANTS` | 4. participants invalides | **422** | Valeur lisible mais hors du domaine admis (FR-005). |
  | `SLOT_IN_PAST` | 5. créneau dans le passé | **422** | Règle métier sur le contenu de la demande (FR-006) ; réessayer la même demande échouera toujours. |
  | `CAPACITY_EXCEEDED` | 6. capacité dépassée | **422** | La capacité est une caractéristique fixe de la salle, pas un état modifiable : ce n'est pas un conflit d'état. |
  | `SLOT_ALREADY_BOOKED` | 7. créneau déjà réservé | **409** | Conflit avec l'état courant de la ressource (une réservation existante) : la demande serait acceptée dans un autre état. Sémantique exacte de 409 Conflict. |
  | `INVALID_REQUEST` | — (hors FR-007) | **400** | La requête ne peut pas être lue : JSON invalide, champ manquant ou de mauvais type, date ou heure mal formée, paramètre `date` absent. |

- **Justification** : 422 (« Unprocessable Content », RFC 9110 §15.5.21) distingue une demande
  comprise mais refusée par une règle métier d'une demande illisible (400). 409 est réservé au
  seul motif qui dépend de l'état des réservations. Le client dispose ainsi du statut pour la
  catégorie et du `code` pour le motif précis.
- **`INVALID_REQUEST` et FR-007** : FR-007 ordonne les motifs de refus d'une demande **lisible**.
  Une requête illisible n'est pas une demande de réservation au sens de la spec : elle est
  rejetée avant toute évaluation métier, y compris avant la vérification de la salle. Ce choix
  relève du protocole et non d'une règle métier. Comme c'est un comportement observable, il est
  signalé dans le plan (section « Points à remonter dans la spec ») pour une mise à jour de la
  spec via `/speckit-clarify` (principe III).
- **Alternatives envisagées** : tout en 400. Rejeté : le client ne distinguerait plus une erreur
  de format d'un refus métier. Tout en 422 y compris le chevauchement : rejeté, car 409 exprime
  mieux le conflit d'état. `application/problem+json` (RFC 9457) : rejeté, car le contrat
  demande seulement un code et un message, et `{code, message}` est plus simple à lire.

## R12. Forme des endpoints

- **Décision** :
  - `POST /rooms/{roomName}/reservations` : corps `{date, start, end, participants}` ;
    `201 Created` avec la réservation confirmée (FR-008).
  - `GET /rooms/{roomName}/reservations?date=YYYY-MM-DD` : `200 OK` avec
    `{room, date, reservations: [...], message?}` (FR-009). `message` n'est présent que si la
    liste est vide (US3-2).
  - `roomName` est le nom exact de la salle (sensible à la casse), encodé en pourcentage dans
    l'URL (`Bor%C3%A9e`).
- **Justification** : la salle est la ressource parente des réservations ; la mettre dans le
  chemin rend `ROOM_NOT_FOUND → 404` cohérent pour les deux endpoints. Pas d'identifiant de
  réservation ni d'en-tête `Location` : aucune exigence ne permet de relire, modifier ou annuler
  une réservation (hors périmètre). Ajouter un champ plus tard ne casse pas le contrat.
- **Alternatives envisagées** :
  - `POST /reservations` avec la salle dans le corps : une salle inconnue y serait un 422 et
    non un 404, ce qui est incohérent avec la consultation. Rejeté.
  - Un endpoint `GET /rooms` listant les salles : utile au futur front-end, mais aucune exigence
    de la spec ne le demande. Exclu (principe I) ; à ajouter via un amendement de la spec
    (principe III).
  - Exposer un identifiant technique de salle (slug ASCII) : la spec identifie la salle par son
    nom unique. Rejeté.

## R13. Organisation du code et des tests

- **Décision** : un seul paquet Cargo (bibliothèque + binaire) à la racine du dépôt :
  - `src/domain.rs` : types et fonctions pures, sans dépendance à axum ni à l'horloge ;
  - `src/api.rs` : DTO, analyse des formats, routeur, correspondance motif → code HTTP et
    message ;
  - `src/rooms.rs` : salles prédéfinies ;
  - `src/main.rs` : horloge système et écoute sur `127.0.0.1:3000`.
  - tests unitaires du domaine dans `src/domain/tests.rs` (module `#[cfg(test)]`), tests
    d'intégration de l'API dans `tests/api.rs`.
- **Justification** : la séparation domaine / API découle directement des exigences n° 1, 2 et
  du principe II. Elle ne tient qu'en deux modules, sans couches « service » ou « dépôt ». La
  bibliothèque permet aux tests d'intégration d'importer le routeur.
- **Alternatives envisagées** : un workspace avec une crate `domain` séparée. Rejeté : la
  frontière de module suffit à garantir que le domaine n'importe pas axum, ce que la revue
  vérifie facilement.
- **Adresse d'écoute** : fixe (`127.0.0.1:3000`). Aucune exigence ne demande de la configurer.
