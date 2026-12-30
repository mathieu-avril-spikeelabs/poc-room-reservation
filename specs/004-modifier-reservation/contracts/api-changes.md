# Changements du contrat d'API : 1.2.1 → 1.3.0

**Fonctionnalité** : `specs/004-modifier-reservation` | **Contrat de référence** :
[`contracts/openapi.yaml`](../../../contracts/openapi.yaml)

Conformément à `CLAUDE.md`, ce dossier ne décrit que les changements. Le contrat de référence est mis
à jour au début de l'implémentation, avant les tests d'API.

**Numéro de version** : `1.3.0` part de la version `1.2.1` présente sur `main` à la création de la
branche. Si une autre fonctionnalité livre un changement du contrat avant celle-ci, la fusion de `main`
dans la branche reprend la version suivante et ajoute l'entrée d'historique à la suite (`CLAUDE.md`).

## Résumé

| Élément | Changement | Exigence |
|---------|------------|----------|
| `info.version` | `1.2.1` → **`1.3.0`** (ajout compatible) | — |
| Historique de `info.description` | « 1.3.0 : `004-modifier-reservation` (opération `PATCH /reservations/{number}`, schéma `ReservationChanges`). » | `CLAUDE.md` |
| « Erreurs » de `info.description` | ordre des motifs de la modification (ci-dessous) | FR-007 |
| « Numéro de réservation » de `info.description` et `Reservation.number` | mentionnent aussi la modification, sans authentification | FR-002, FR-009 |
| `tags` | nouvelle étiquette `Modification` | — |
| `/reservations/{number}` | nouvelle opération `patch` | FR-001 à FR-009 |
| `/reservations` | nouvelle opération `patch` (demande sans numéro) | FR-008 |
| `components.schemas` | nouveau schéma `ReservationChanges` | FR-001 |
| `Error.code`, autres opérations et schémas | **inchangés** | SC-006 |

Texte à ajouter à la section « Erreurs » :

> Pour la modification, l'ordre est celui de FR-007 de 004 : `RESERVATION_NOT_FOUND` >
> `RESERVATION_ENDED` > `INVALID_SLOT` > `MISALIGNED_TIMES` > `INVALID_PARTICIPANTS` > `SLOT_IN_PAST` >
> `CAPACITY_EXCEEDED` > `SLOT_ALREADY_BOOKED` ; une demande illisible (`INVALID_REQUEST`, FR-008 de
> 004) est rejetée avant ces motifs.

## Fragment à intégrer

```yaml
tags:
  # … étiquettes existantes …
  - name: Modification

paths:
  /reservations/{number}:
    # … delete inchangé …
    patch:
      tags: [Modification]
      operationId: modifyReservation
      summary: Modifier le créneau ou le nombre de participants (FR-001 à FR-009 de 004)
      description: |
        Seuls les éléments présents dans le corps changent ; les autres gardent leur valeur. Les
        règles s'appliquent à la réservation résultante, comparée aux autres réservations de la
        salle. Le numéro et la salle sont conservés. Une réservation en cours est modifiable.
        Un refus ne modifie rien.
      parameters:
        - name: number
          in: path
          required: true
          description: |
            Numéro de réservation, en écriture décimale canonique, comme pour l'annulation. Toute
            autre écriture (`abc`, `007`, `0`) produit `RESERVATION_NOT_FOUND`.
          schema:
            type: string
            minLength: 1
          example: '1'
      requestBody:
        required: true
        content:
          application/json:
            schema:
              $ref: '#/components/schemas/ReservationChanges'
            examples:
              creneau:
                summary: US1-1 de 004
                value: { start: '14:00', end: '15:00' }
              participants:
                summary: US1-2 de 004
                value: { participants: 8 }
      responses:
        '200':
          description: Modification enregistrée ; réservation résultante (FR-005 de 004).
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/Reservation'
              example: { number: 1, room: Atlas, date: '2027-01-15', start: '14:00', end: '15:00', participants: 5 }
        '400':
          description: |
            `INVALID_REQUEST` — corps illisible, élément présent mais vide (`null` compris) ou
            illisible, ou aucun élément à modifier (FR-008 de 004). Rejetée avant tout autre motif,
            numéro inconnu compris. Les messages par champ sont ceux de la réservation.
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/Error'
              examples:
                rienAModifier:
                  summary: US2-10 de 004
                  value:
                    code: INVALID_REQUEST
                    message: "Indiquez au moins un élément à modifier : la date, l'heure de début, l'heure de fin ou le nombre de participants."
                date:
                  summary: US2-10 de 004
                  value:
                    code: INVALID_REQUEST
                    message: "Indiquez une date valide."
        '404':
          description: |
            `RESERVATION_NOT_FOUND` — aucune réservation existante ne porte ce numéro (US2-7 de 004).
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/Error'
              example:
                code: RESERVATION_NOT_FOUND
                message: 'Réservation inconnue : aucune réservation ne porte ce numéro.'
        '409':
          description: |
            `SLOT_ALREADY_BOOKED` — le nouveau créneau chevauche une autre réservation de la salle
            (FR-004 de 004, US2-1 de 004).
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/Error'
              example:
                code: SLOT_ALREADY_BOOKED
                message: 'Créneau déjà réservé : la salle est déjà réservée sur une partie du créneau demandé.'
        '422':
          description: |
            Demande lisible refusée par une règle : `RESERVATION_ENDED` (fin actuelle égale ou
            antérieure au moment de la demande), `INVALID_SLOT`, `MISALIGNED_TIMES`,
            `INVALID_PARTICIPANTS`, `SLOT_IN_PAST` ou `CAPACITY_EXCEEDED`, avec le même sens et le
            même message que pour une réservation.
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/Error'
              examples:
                reservationTerminee:
                  summary: US2-8 de 004
                  value:
                    code: RESERVATION_ENDED
                    message: 'Réservation terminée : une réservation déjà terminée ne peut plus être modifiée.'
                capaciteDepassee:
                  summary: US2-2 de 004
                  value:
                    code: CAPACITY_EXCEEDED
                    message: 'Capacité dépassée : la salle accueille au maximum 8 participants.'
  /reservations:
    # … delete inchangé …
    patch:
      tags: [Modification]
      operationId: modifyReservationWithoutNumber
      summary: Demande de modification sans numéro (FR-008 de 004)
      description: |
        `PATCH /reservations` ou `PATCH /reservations/` : demande illisible, rejetée quel que soit
        son corps ; rien n'est modifié.
      responses:
        '400':
          description: '`INVALID_REQUEST` — numéro de réservation absent.'
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/Error'
              example:
                code: INVALID_REQUEST
                message: "Indiquez le numéro de la réservation à modifier."

components:
  schemas:
    ReservationChanges:
      type: object
      description: |
        Éléments à modifier (FR-001 de 004), au moins un. Un élément absent est conservé ; un élément
        présent mais vide est illisible. Toute autre propriété, dont `room`, est ignorée.
      anyOf:
        - required: [date]
        - required: [start]
        - required: [end]
        - required: [participants]
      properties:
        date:
          $ref: '#/components/schemas/Date'
        start:
          $ref: '#/components/schemas/Time'
        end:
          $ref: '#/components/schemas/Time'
        participants:
          type: number
          description: Mêmes règles que `BookingRequest.participants`.
          examples: [6]
```

## Vérification

- Le contrat mis à jour reste un document OpenAPI 3.1 valide (`openapi-spec-validator`, lancé à la
  main, hors `./check.sh`, comme en 002 et 003).
- Chaque statut, code et message ci-dessus est vérifié par un test d'API du plan.
- Pendant le développement, un cas pas encore implémenté répond `501` avec le code
  `NOT_IMPLEMENTED` (`CLAUDE.md`). Cet état est transitoire : il n'entre pas dans le contrat et ne doit
  plus exister à la dernière phase.
