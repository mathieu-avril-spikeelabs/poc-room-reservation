# Changements du contrat d'API : 1.1.0 → 1.2.0

**Fonctionnalité** : `specs/003-booking-web-ui` | **Contrat de référence** :
[`contracts/openapi.yaml`](../../../contracts/openapi.yaml)

Conformément à `CLAUDE.md`, ce dossier ne contient que la **description des changements** ; le
contrat de référence est mis à jour à l'implémentation (première tâche de `tasks.md`, avant les
tests), pas à l'étape de plan, pour qu'il ne décrive jamais une opération absente de `main`.

## Résumé

| Élément | Changement | Exigence |
|---------|------------|----------|
| `info.version` | `1.1.0` → **`1.2.0`** (ajout compatible : aucune opération, aucun champ, statut ni code existant ne change) | — |
| Historique de `info.description` | nouvelle entrée : « 1.2.0 : `003-booking-web-ui` (opération `GET /rooms`, schéma `Room`) » | `CLAUDE.md` |
| `tags` | nouvelle étiquette `Salles` | — |
| `paths` | nouvelle opération `GET /rooms` | FR-001 de 003 |
| `components.schemas` | nouveau schéma `Room` | FR-001 de 003 |
| `servers`, autres opérations, `Error.code` | **inchangés** | — |

Le préfixe `/api` utilisé par le navigateur (research.md W2) est propre au serveur de
développement du front-end : il **n'apparaît pas** dans le contrat, qui décrit l'API servie sur
`http://127.0.0.1:3000`.

## Fragment à intégrer

```yaml
tags:
  # … étiquettes existantes …
  - name: Salles

paths:
  /rooms:
    get:
      tags: [Salles]
      operationId: listRooms
      summary: Consulter la liste des salles avec leur capacité (FR-001 de 003)
      description: |
        Toutes les salles existantes, dans un ordre stable fixé par le système (celui dans
        lequel l'interface les propose, FR-002 de 003). Aucun paramètre ; aucune erreur métier.
      responses:
        '200':
          description: Liste des salles, chacune avec son nom et sa capacité.
          content:
            application/json:
              schema:
                type: array
                items:
                  $ref: '#/components/schemas/Room'
              example:
                - { name: Atlas, capacity: 8 }
                - { name: Borée, capacity: 4 }

components:
  schemas:
    Room:
      type: object
      required: [name, capacity]
      properties:
        name:
          type: string
          minLength: 1
          description: |
            Nom exact de la salle, unique ; à encoder en pourcentage pour l'utiliser comme
            `roomName` dans `/rooms/{roomName}/reservations`.
        capacity:
          type: integer
          minimum: 1
          description: Nombre maximal de participants (FR-004 de 001).
```

## Vérification

- Le contrat mis à jour reste un document OpenAPI 3.1 valide (même outil de validation qu'en 002 :
  `openapi-spec-validator`, lancé à la main, hors `./check.sh`).
- Test d'intégration `get_rooms_liste_ordonnee` (plan.md) : `GET /rooms` → `200`, corps exactement
  égal à l'exemple ci-dessus.

## Révision 1.2.0 → 1.2.1 (clarification du 2026-12-28)

Changement de **texte** uniquement : statuts, codes et schémas inchangés (version corrective).
Les messages `INVALID_REQUEST` sont en langage courant et désignent le premier champ en cause,
dans l'ordre date, début, fin, participants (plan.md P5) :

| Cas | Message |
|-----|---------|
| Date absente ou invalide (réservation et consultation) | « Indiquez une date valide. » |
| Heure de début absente ou invalide | « Choisissez une heure de début. » |
| Heure de fin absente ou invalide | « Choisissez une heure de fin. » |
| Participants absent, vide ou non numérique | « Indiquez le nombre de participants (un nombre entier). » |
| Numéro d'annulation absent | « Indiquez le numéro de la réservation à annuler. » |
| Corps illisible (pas un objet JSON) | « La demande n'a pas pu être lue. Vérifiez votre saisie et réessayez. » |

Changement de comportement associé : un champ absent ou du mauvais type (par exemple
`participants: ""`) reçoit désormais le message de ce champ, et non plus le message générique du
corps illisible. Vérification : tests `f003::post_invalid_request_message_du_champ`,
`f003::get_invalid_request_message_date`, `f003::delete_invalid_request_message_numero`.
