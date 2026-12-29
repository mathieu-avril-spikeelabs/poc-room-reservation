# Constitution du POC Réservation de Salles

Projet POC (preuve de concept) de réservation de salles de réunion, à but pédagogique.
La documentation et la présente constitution sont rédigées en français.

## Core Principles

### I. Simplicité d'abord

- Le projet DOIT utiliser le moins de dépendances possible : toute dépendance externe
  (bibliothèque, framework, service) DOIT être justifiée dans le plan de la fonctionnalité
  par un besoin que la bibliothèque standard ne couvre pas raisonnablement.
- Aucune couche, abstraction ou architecture ne DOIT être introduite « au cas où » (YAGNI) :
  seul ce qu'exige une exigence de la spec en cours est construit.
- Plusieurs fonctionnalités PEUVENT avancer en parallèle. Chaque PR NE DOIT concerner qu'une
  seule fonctionnalité, et main DOIT rester livrable après chaque fusion, quel que soit
  l'ordre dans lequel les fonctionnalités sont fusionnées.

**Justification** : un POC pédagogique doit rester lisible de bout en bout ; chaque élément
superflu augmente le coût de compréhension sans valeur d'apprentissage. Le POC sert aussi à
apprendre à faire travailler plusieurs agents en parallèle sur un même dépôt.

### II. Tests obligatoires, écrits avant le code (NON NÉGOCIABLE)

- Chaque règle métier — notamment le conflit de créneaux, la capacité des salles et
  l'annulation — DOIT être couverte par des tests automatisés.
- Ces tests DOIVENT être écrits avant le code qui les satisfait et constatés en échec
  avant implémentation (cycle Rouge → Vert → Refactorisation).
- La suite de tests complète DOIT passer avant tout merge ; un test ne DOIT jamais être
  désactivé, ignoré ou supprimé pour obtenir une suite verte.

**Justification** : les règles de réservation sont le cœur du domaine ; les tests en
constituent la spécification exécutable et protègent contre les régressions.

### III. La spec comme source de vérité

- Tout changement de comportement observable DOIT d'abord être décrit dans la spec de la
  fonctionnalité concernée, puis répercuté dans le plan, les tâches, les tests et le code.
- Un changement de comportement introduit uniquement dans le code (sans mise à jour
  préalable de la spec) est non conforme et DOIT être refusé en revue.
- En cas de divergence entre spec et code, la spec fait foi : on corrige le code, ou on
  amende explicitement la spec.

**Justification** : le projet sert à apprendre le développement piloté par la spec ; la
spec n'a de valeur que si elle reste exacte.

### IV. Traçabilité

- Chaque tâche (`tasks.md`) DOIT référencer l'identifiant de l'exigence de la spec qu'elle
  implémente (par ex. `FR-003`, `US1`).
- Chaque commit DOIT respecter le format Conventional Commits
  (`type(portée): description`, types usuels : `feat`, `fix`, `test`, `docs`, `refactor`,
  `chore`) et DEVRAIT mentionner l'exigence ou la tâche concernée.

**Justification** : pouvoir remonter de n'importe quelle ligne de code à l'exigence qui la
motive est l'objectif pédagogique central de la démarche.

### V. Exécutable partout

- Le projet DOIT s'installer et passer ses vérifications sous Linux, y compris dans des
  sessions cloud éphémères, sans configuration manuelle préalable.
- Le projet comporte plusieurs parties (back-end Rust, front-end TypeScript/React à venir).
  L'installation et toutes les vérifications de chaque partie (formatage, lint, tests)
  DOIVENT se lancer avec une seule commande à la racine du dépôt, `./check.sh`, documentée
  dans le README ; la commande échoue dès qu'une vérification échoue.
- La CI DOIT exécuter cette même commande `./check.sh`, et non une liste de vérifications
  dupliquée qui pourrait diverger.
- Chaque partie PEUT aussi avoir ses commandes propres (tests ciblés, serveur de
  développement…), documentées dans `CLAUDE.md` ; `./check.sh` reste la référence avant
  tout merge.
- Aucune étape ne DOIT dépendre d'un service externe non disponible localement (base de
  données distante, API tierce) pour exécuter les vérifications.

**Justification** : un environnement neuf doit pouvoir reproduire le projet en quelques
secondes, pour les apprenants comme pour les agents automatisés ; une commande unique,
partagée par les développeurs et la CI, garantit que « vert en local » signifie « vert en CI »
quelle que soit la partie modifiée.

## Contraintes du projet

- **Périmètre** : POC pédagogique ; la robustesse de production (haute disponibilité,
  montée en charge, sécurité avancée) est hors périmètre sauf exigence explicite d'une spec.
- **Langue** : la documentation (README, specs, plans, tâches) et la constitution sont
  rédigées en français. Les identifiants de code PEUVENT rester en anglais.
- **Persistance** : privilégier la solution la plus simple compatible avec le principe V
  (mémoire, fichier local ou base embarquée), sauf exigence contraire de la spec.

## Flux de développement et contrôles qualité

1. **Spécifier** (`/speckit-specify`, `/speckit-clarify`) : décrire le comportement attendu
   avec des exigences identifiées.
2. **Planifier** (`/speckit-plan`) : le plan DOIT contenir une vérification de conformité à
   cette constitution et justifier toute complexité ou dépendance ajoutée.
3. **Découper** (`/speckit-tasks`) : chaque tâche référence une exigence ; les tâches de
   test précèdent les tâches d'implémentation correspondantes.
4. **Implémenter** (`/speckit-implement`) : tests d'abord, constatés en échec, puis code.
5. **Valider avant merge** : `./check.sh` passe à la racine (formatage, lint et tests de
   chaque partie), les commits respectent Conventional Commits, et la spec reflète le
   comportement livré.

## Governance

- Cette constitution prévaut sur toute autre pratique du projet. Les plans et revues
  DOIVENT vérifier leur conformité à ses principes.
- **Amendement** : toute modification passe par `/speckit-constitution`, est décrite dans un
  commit dédié (`docs: amend constitution to vX.Y.Z ...`) et, si elle change des règles,
  s'accompagne de la mise à jour des artefacts concernés.
- **Versionnage sémantique** :
  - MAJEURE : suppression ou redéfinition incompatible d'un principe ou d'une règle de
    gouvernance ;
  - MINEURE : ajout d'un principe ou d'une section, ou extension notable des règles ;
  - CORRECTIF : clarification, reformulation, correction sans effet sur le fond.
- **Contrôle de conformité** : chaque revue de merge vérifie au minimum les principes II
  (tests), III (spec à jour) et IV (traçabilité) ; toute dérogation DOIT être justifiée par
  écrit dans le plan de la fonctionnalité.

**Version**: 1.2.0 | **Ratified**: 2026-12-14 | **Last Amended**: 2026-12-29
