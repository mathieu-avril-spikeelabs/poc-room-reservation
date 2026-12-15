# Specification Quality Checklist: Réservation de salles de réunion

**Purpose**: Validate specification completeness and quality before proceeding to planning
**Created**: 2026-12-14
**Updated**: 2026-12-15 (révision 3)
**Feature**: [spec.md](../spec.md)

## Content Quality

- [x] No implementation details (languages, frameworks, APIs)
- [x] Focused on user value and business needs
- [x] Written for non-technical stakeholders
- [x] All mandatory sections completed

## Requirement Completeness

- [x] No [NEEDS CLARIFICATION] markers remain
- [x] Requirements are testable and unambiguous
- [x] Success criteria are measurable
- [x] Success criteria are technology-agnostic (no implementation details)
- [x] All acceptance scenarios are defined
- [x] Edge cases are identified
- [x] Scope is clearly bounded
- [x] Dependencies and assumptions identified

## Feature Readiness

- [x] All functional requirements have clear acceptance criteria
- [x] User scenarios cover primary flows
- [x] Feature meets measurable outcomes defined in Success Criteria
- [x] No implementation details leak into specification

## Notes

### Révision 2 (2026-12-15) : modifications

1. **Ordre des motifs de refus** : FR-007 impose désormais un motif unique, le premier applicable dans l'ordre salle inconnue > créneau invalide > horaires non alignés > nombre de participants invalide > créneau dans le passé > capacité dépassée > créneau déjà réservé. Le cas limite « au moins un motif est indiqué » est remplacé par cette règle, avec des exemples. Le scénario US2-9 illustre la priorité (capacité dépassée l'emporte sur le chevauchement). SC-003 est reformulé pour être vérifiable : exactement un motif, celui de plus haute priorité.
2. **SC-004 supprimé** (« moins d'une minute », non vérifiable sans interface définie). L'ancien SC-005 devient SC-004.
3. **Concurrence retirée** : l'ancien FR-010 est supprimé, ainsi que le cas limite sur les demandes concurrentes. Ils sont remplacés par l'hypothèse « Le POC fonctionne avec un seul utilisateur à la fois ; la gestion des demandes simultanées est hors périmètre. » L'ancienne hypothèse qui citait FR-010 est retirée. Renumérotation : l'ancien FR-011 (même jour calendaire) devient FR-010, et la référence de l'hypothèse sur la durée est mise à jour.
4. **Tranches de 30 minutes** : la nouvelle exigence FR-011 ajoute le motif « horaires non alignés » à FR-007. Elle s'accompagne de nouveaux scénarios (US1-5 : 14:30–16:00 accepté ; US1-6 : 10:00–10:30, durée minimale, accepté ; US2-7 : 14:20–16:00 refusé ; US2-8 : 10:00–10:45 refusé), de nouveaux cas limites (début ou fin non alignés, durée minimale, fin à 00:00) et de l'attribut « aligné » dans l'entité Réservation. L'hypothèse « à la minute près » est corrigée et SC-001 et SC-002 sont mis à jour (SC-002 définit explicitement une demande valide).
5. **Exemples vérifiés** : tous les horaires cités respectent la règle des 30 minutes, sauf les contre-exemples volontaires (14:20, 10:45). Le scénario « créneau inclus » 10:15–10:45 est remplacé par une réservation existante 10:00–12:00 et une demande 10:30–11:30. Les horaires de fin sont précisés dans le scénario de consultation US3-1.

### Révision 3 (2026-12-15) : demande illisible

- Ajout de **FR-012** (demande illisible rejetée avant tout motif de FR-007), du scénario
  **US2-12** (date inexistante 2027-02-30), d'un cas limite « Demande illisible » et d'une entrée
  dans la section Clarifications. FR-007 précise qu'il s'applique aux demandes lisibles ;
  SC-003 couvre aussi le rejet des demandes illisibles. Pas de renumérotation : FR-012 est
  ajoutée à la suite. Origine : point remonté par le plan (principe III).

### Vérification critique

- Références croisées contrôlées : FR-001 à FR-012 et SC-001 à SC-004 sont numérotés sans trou. Plus aucune mention de l'ancien FR-010 (concurrence) ni de l'ancien SC-005.
- Il n'existe pas de scénario d'acceptation dédié pour « créneau dans le passé » (FR-006) ni pour « nombre de participants invalide ». Ces règles sont couvertes uniquement par les cas limites, ce que nous jugeons suffisant à ce stade. À compléter si `/speckit-clarify` le juge utile.
- Points pouvant encore être revus via `/speckit-clarify` : refus des réservations dans le passé (FR-006), restriction à une même journée (FR-010, avec une fin au plus tard à 23:30), absence d'horaires d'ouverture.
