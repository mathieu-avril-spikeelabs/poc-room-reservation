# Changements du contrat d'API : 1.3.0 → 1.4.0

**Fonctionnalité** : `specs/005-trouver-salle-libre` | **Contrat de référence** :
[`contracts/openapi.yaml`](../../../contracts/openapi.yaml)

Ce dossier ne contient que la **description des changements**. Le contrat de référence est mis à
jour par la première tâche de l'implémentation, pas à l'étape de plan.

## Résumé

| Élément | Changement | Exigence |
|---------|------------|----------|
| `info.version` | `1.3.0` → **`1.4.0`** (ajout compatible) | `CLAUDE.md` |
| Historique de `info.description` | « 1.4.0 : `005-trouver-salle-libre` (opération `GET /available-rooms`, schéma `AvailableRooms`). » | `CLAUDE.md` |
| « Erreurs » de `info.description` | ordre des motifs de la recherche (ci-dessous) | FR-004 |
| `paths` | nouvelle opération `GET /available-rooms`, étiquette `Salles` | FR-001 |
| `components.schemas` | nouveau schéma `AvailableRooms` | FR-003, FR-005 |
| `components.responses.InvalidRequest` | description : la recherche suit les mêmes messages et le même ordre | FR-004 |
| `Error.code`, autres opérations et schémas | **inchangés** | SC-006 |

**Livraison en parallèle de 004** : 004 a été livrée la première avec la version `1.3.0`. À la fusion de
`main` dans la branche, 005 a pris la version suivante, `1.4.0`, et son entrée suit celle de 004 dans
l'historique (`CLAUDE.md`, Contrat d'API). Avant cette fusion, 005 portait la version `1.3.0`.

## Texte à ajouter à la section « Erreurs »

```text
Pour la recherche de salles libres, l'ordre est celui de FR-004 de 005 :
`INVALID_SLOT` > `MISALIGNED_TIMES` > `INVALID_PARTICIPANTS` > `SLOT_IN_PAST` ; une
recherche illisible (`INVALID_REQUEST`) est rejetée avant ces motifs. L'absence de salle
n'est pas une erreur : `200`, liste vide et `message`.
```

## Fragment à intégrer

```yaml
paths:
  /available-rooms:
    get:
      tags: [Salles]
      operationId: searchAvailableRooms
      summary: Rechercher les salles libres et assez grandes (FR-001 à FR-005 de 005)
      description: |
        Renvoie les salles pour lesquelles la même demande de réservation serait acceptée au
        même moment (FR-002 de 005). N'enregistre et ne bloque rien.
      parameters:
        - name: date
          in: query
          required: true
          schema:
            $ref: '#/components/schemas/Date'
          example: '2027-01-15'
        - name: start
          in: query
          required: true
          schema:
            $ref: '#/components/schemas/Time'
          example: '10:00'
        - name: end
          in: query
          required: true
          schema:
            $ref: '#/components/schemas/Time'
          example: '11:00'
        - name: participants
          in: query
          required: true
          description: |
            Nombre de participants, écrit comme un nombre JSON. Un nombre non entier, nul ou
            négatif produit `INVALID_PARTICIPANTS` (422) ; toute autre valeur produit
            `INVALID_REQUEST` (400).
          schema:
            type: number
          example: 3
      responses:
        '200':
          description: |
            Recherche recevable : salles par capacité croissante puis, à capacité égale, dans
            l'ordre de `GET /rooms`. Si aucune salle ne convient, `rooms` est vide et `message`
            en donne la raison (FR-005 de 005).
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/AvailableRooms'
              examples:
                plusieurs:
                  summary: US1-1
                  value:
                    rooms:
                      - { name: Borée, capacity: 4 }
                      - { name: Atlas, capacity: 8 }
                aucuneAssezGrande:
                  summary: US3-1
                  value:
                    rooms: []
                    message: 'Aucune salle ne peut accueillir 9 personnes : la plus grande en accueille 8.'
                toutesReservees:
                  summary: US3-2
                  value:
                    rooms: []
                    message: 'Toutes les salles assez grandes sont déjà réservées sur tout ou partie de ce créneau.'
        '400':
          $ref: '#/components/responses/InvalidRequest'
        '422':
          description: |
            Recherche lisible mais refusée, un seul motif : `INVALID_SLOT`, `MISALIGNED_TIMES`,
            `INVALID_PARTICIPANTS` ou `SLOT_IN_PAST`, dans cet ordre (FR-004 de 005).
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/Error'
              example:
                code: SLOT_IN_PAST
                message: 'Créneau dans le passé : le créneau demandé est déjà terminé.'

components:
  schemas:
    AvailableRooms:
      type: object
      required: [rooms]
      properties:
        rooms:
          type: array
          description: Salles libres et assez grandes, par capacité croissante.
          items:
            $ref: '#/components/schemas/Room'
        message:
          type: string
          description: Présent si et seulement si `rooms` est vide ; en donne la raison en français.
```

## Vérification

Le contrat mis à jour reste un document OpenAPI 3.1 valide : `openapi-spec-validator`, lancé à la
main hors de `./check.sh`, comme en 002 et 003.
