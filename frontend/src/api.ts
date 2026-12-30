/**
 * Client de l'API de réservation (research.md W2, W5, W6, W7 ; data-model.md §2).
 *
 * Chaque appel produit un résultat unique, sans jamais rejeter sa promesse :
 * - `ok` : statut 2xx et corps conforme au contrat ;
 * - `refused` : statut 4xx et corps `{code, message}` (le message est affiché tel quel, FR-009) ;
 * - `unreachable` : tout le reste — erreur réseau, délai de 10 s dépassé, statut 5xx (réponse du
 *   proxy quand l'API est arrêtée), JSON illisible ou corps hors contrat (FR-011, SC-005, P2).
 */

/** Salle (schéma `Room` du contrat). */
export type Room = { name: string; capacity: number };

/** Réservation (schéma `Reservation` du contrat), affichée telle que fournie. */
export type Reservation = {
  number: number;
  room: string;
  date: string;
  start: string;
  end: string;
  participants: number;
};

/**
 * Résultat d'une recherche (schéma `AvailableRooms` du contrat, 005) : `message` donne la raison
 * d'une liste vide.
 */
export type AvailableRooms = { rooms: Room[]; message?: string };

/** Corps d'une demande de réservation ou de modification (004, M6) ; `participants` voir data-model.md §4. */
export type BookingPayload = {
  date: string;
  start: string;
  end: string;
  participants: number | string;
};

/** Décision du système, ou son absence (research.md W6). */
export type ApiResult<T> =
  | { kind: "ok"; value: T }
  | { kind: "refused"; code: string; message: string }
  | { kind: "unreachable" };

/** Les cinq opérations utilisées par l'interface (injectées dans `App`, research.md W5). */
export interface Api {
  listRooms(): Promise<ApiResult<Room[]>>;
  listDay(room: string, date: string): Promise<ApiResult<Reservation[]>>;
  book(room: string, payload: BookingPayload): Promise<ApiResult<Reservation>>;
  cancel(number: number): Promise<ApiResult<Reservation>>;
  /** Modification par le numéro ; les quatre éléments sont toujours envoyés (004, FR-013, M1, M6). */
  modify(number: number, payload: BookingPayload): Promise<ApiResult<Reservation>>;
  /** Salles libres et assez grandes pour ces critères (005, FR-001). */
  searchRooms(criteria: BookingPayload): Promise<ApiResult<AvailableRooms>>;
}

/** Délai au-delà duquel le système est considéré injoignable (FR-011, clarification). */
export const REQUEST_TIMEOUT_MS = 10_000;

type Json = unknown;

function isObject(v: Json): v is Record<string, Json> {
  return typeof v === "object" && v !== null && !Array.isArray(v);
}

/** Présence et type JSON des champs requis uniquement (aucune règle métier, W6). */
function isRoom(v: Json): v is Room {
  return isObject(v) && typeof v.name === "string" && typeof v.capacity === "number";
}

function isReservation(v: Json): v is Reservation {
  return (
    isObject(v) &&
    typeof v.number === "number" &&
    typeof v.room === "string" &&
    typeof v.date === "string" &&
    typeof v.start === "string" &&
    typeof v.end === "string" &&
    typeof v.participants === "number"
  );
}

function roomList(v: Json): Room[] | undefined {
  return Array.isArray(v) && v.every(isRoom) ? v : undefined;
}

/** Journée : seul le champ `reservations` est rendu (data-model.md §2). */
function dayReservations(v: Json): Reservation[] | undefined {
  return isObject(v) && Array.isArray(v.reservations) && v.reservations.every(isReservation)
    ? v.reservations
    : undefined;
}

/** Une liste vide sans raison est hors contrat : jamais d'absence de salle muette (005, SC-005). */
function availableRooms(v: Json): AvailableRooms | undefined {
  if (!isObject(v)) return undefined;
  const rooms = roomList(v.rooms);
  if (rooms === undefined) return undefined;
  if (typeof v.message === "string") return { rooms, message: v.message };
  return rooms.length > 0 ? { rooms } : undefined;
}

function reservation(v: Json): Reservation | undefined {
  return isReservation(v) ? v : undefined;
}

/** Fabrique le client HTTP à partir d'une fonction `fetch` (celle du navigateur en production). */
export function createHttpApi(fetchFn: typeof fetch): Api {
  /** Envoie la requête et classe la réponse ; `parse` renvoie `undefined` si le corps est hors contrat. */
  async function call<T>(
    url: string,
    init: RequestInit,
    parse: (body: Json) => T | undefined,
  ): Promise<ApiResult<T>> {
    const controller = new AbortController();
    let timer: ReturnType<typeof setTimeout> | undefined;
    // Délai : la requête est annulée, une réponse tardive ne peut plus être traitée (W6).
    const timeout = new Promise<ApiResult<T>>((resolve) => {
      timer = setTimeout(() => {
        controller.abort();
        resolve({ kind: "unreachable" });
      }, REQUEST_TIMEOUT_MS);
    });
    const exchange = (async (): Promise<ApiResult<T>> => {
      try {
        const res = await fetchFn(url, { ...init, signal: controller.signal });
        const body: Json = JSON.parse(await res.text());
        if (res.status >= 200 && res.status < 300) {
          const value = parse(body);
          return value === undefined ? { kind: "unreachable" } : { kind: "ok", value };
        }
        if (
          res.status >= 400 &&
          res.status < 500 &&
          isObject(body) &&
          typeof body.code === "string" &&
          typeof body.message === "string"
        ) {
          return { kind: "refused", code: body.code, message: body.message };
        }
        return { kind: "unreachable" };
      } catch {
        // Réseau, annulation ou JSON illisible.
        return { kind: "unreachable" };
      }
    })();
    try {
      return await Promise.race([exchange, timeout]);
    } finally {
      clearTimeout(timer);
    }
  }

  const roomPath = (room: string) => `/api/rooms/${encodeURIComponent(room)}/reservations`;

  return {
    listRooms: () => call("/api/rooms", { method: "GET" }, roomList),
    listDay: (room, date) =>
      call(
        `${roomPath(room)}?date=${encodeURIComponent(date)}`,
        { method: "GET" },
        dayReservations,
      ),
    book: (room, payload) =>
      call(
        roomPath(room),
        {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(payload),
        },
        reservation,
      ),
    cancel: (number) => call(`/api/reservations/${number}`, { method: "DELETE" }, reservation),
    modify: (number, payload) =>
      call(
        `/api/reservations/${number}`,
        {
          method: "PATCH",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(payload),
        },
        reservation,
      ),
    searchRooms: ({ date, start, end, participants }) => {
      const query = new URLSearchParams({ date, start, end, participants: String(participants) });
      return call(`/api/available-rooms?${query}`, { method: "GET" }, availableRooms);
    },
  };
}
