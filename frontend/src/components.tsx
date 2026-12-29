/**
 * Composants d'affichage de l'écran (contracts/ui.md). Ils ne lisent que leurs propriétés ;
 * les libellés visibles et rôles ARIA sont ceux du contrat de l'interface (FR-014).
 */
import { useEffect, useRef } from "react";
import type { AvailableRooms, Reservation, Room } from "./api";
import {
  formatBooked,
  formatCancelled,
  formatFoundRoomUnreachable,
  SEARCH_UNREACHABLE,
} from "./messages";
import type { SearchField, SearchMessage, SearchState } from "./search";
import { halfHourSlots, toParticipants } from "./slots";
import type {
  ActionMessage as ActionMessageState,
  DayView as DayViewState,
  FormField,
} from "./state";

type RoomDayPickerProps = {
  rooms: Room[];
  room: string | null;
  date: string;
  disabled: boolean;
  onRoom: (name: string) => void;
  onDate: (date: string) => void;
};

/** Choix de la salle et de la date (FR-002, FR-003, contracts/ui.md §1). */
export function RoomDayPicker({ rooms, room, date, disabled, onRoom, onDate }: RoomDayPickerProps) {
  return (
    <section className="picker">
      <label>
        Salle{" "}
        <select
          value={room ?? ""}
          disabled={disabled}
          onChange={(e) => onRoom(e.currentTarget.value)}
        >
          {rooms.map((r) => (
            <option key={r.name} value={r.name}>
              {r.name} ({r.capacity} places)
            </option>
          ))}
        </select>
      </label>
      <label>
        Date{" "}
        <input
          type="date"
          value={date}
          disabled={disabled}
          onChange={(e) => onDate(e.currentTarget.value)}
        />
      </label>
    </section>
  );
}

type DayViewProps = {
  room: string;
  date: string;
  day: DayViewState;
  /** Toute demande en cours désactive les boutons d'annulation (FR-013, plan.md P3). */
  disabled: boolean;
  onCancel: (reservation: Reservation) => void;
  /** « Réessayer » après une journée injoignable (FR-011). */
  onRetry: () => void;
};

/**
 * Journée d'une salle (FR-004, FR-005, contracts/ui.md §1–§2) : réservations dans l'ordre fourni
 * par le système (SC-006), état de chargement distinct de la journée vide.
 */
export function DayView({ room, date, day, disabled, onCancel, onRetry }: DayViewProps) {
  return (
    <section>
      <h2>
        Réservations du {date} — {room}
      </h2>
      <DayContent day={day} disabled={disabled} onCancel={onCancel} onRetry={onRetry} />
    </section>
  );
}

/** Contenu de la journée selon `DayView` : chargement, tableau ou vide, refus, panne (FR-004, FR-005, FR-011, CL1). */
function DayContent({ day, disabled, onCancel, onRetry }: Omit<DayViewProps, "room" | "date">) {
  switch (day.status) {
    case "loading":
      return <p role="status">Chargement…</p>;
    case "loaded":
      if (day.reservations.length === 0) {
        return <p role="status">Aucune réservation pour cette salle ce jour-là.</p>;
      }
      return (
        <table>
          <thead>
            <tr>
              <th scope="col">N°</th>
              <th scope="col">Début</th>
              <th scope="col">Fin</th>
              <th scope="col">Participants</th>
              <th scope="col">Action</th>
            </tr>
          </thead>
          <tbody>
            {day.reservations.map((r) => (
              <tr key={r.number}>
                <td>{r.number}</td>
                <td>{r.start}</td>
                <td>{r.end}</td>
                <td>{r.participants}</td>
                <td>
                  {/* FR-007, CL8 : proposé pour toute réservation affichée, le système décide. */}
                  <button
                    type="button"
                    aria-label={`Annuler la réservation n° ${r.number}`}
                    disabled={disabled}
                    onClick={() => onCancel(r)}
                  >
                    Annuler
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      );
    // P1, FR-010 : refus d'une consultation, motif du système tel quel.
    case "refused":
      return <p role="status">{day.message}</p>;
    // FR-011, CL7 : indisponibilité, jamais une journée vide trompeuse (contracts/ui.md §2).
    case "unreachable":
      return (
        <Unavailable
          text={
            day.afterAction
              ? "La vue de la journée n'a pas pu être mise à jour : le système de réservation est injoignable."
              : "Le système de réservation est injoignable : impossible d'afficher les réservations."
          }
          disabled={disabled}
          onRetry={onRetry}
        />
      );
  }
}

type UnavailableProps = { text: string; disabled?: boolean; onRetry: () => void };

/** Texte d'indisponibilité et bouton « Réessayer » (FR-011, plan.md P4, contracts/ui.md §2). */
export function Unavailable({ text, disabled = false, onRetry }: UnavailableProps) {
  return (
    <div>
      <p role="status">{text}</p>
      <button type="button" disabled={disabled} onClick={onRetry}>
        Réessayer
      </button>
    </div>
  );
}

type CancelConfirmationProps = {
  reservation: Reservation;
  /** Toute demande en cours désactive les boutons et `Échap` (005, FR-012, Q3). */
  disabled: boolean;
  onConfirm: () => void;
  onAbandon: () => void;
};

/**
 * Panneau de confirmation d'annulation en ligne (FR-007, research.md W8, contracts/ui.md §1) :
 * focus initial sur « Renoncer », `Échap` équivaut à « Renoncer ».
 */
export function CancelConfirmation({
  reservation: r,
  disabled,
  onConfirm,
  onAbandon,
}: CancelConfirmationProps) {
  const abandon = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    abandon.current?.focus();
  }, []);
  return (
    // biome-ignore lint/a11y/useSemanticElements: contracts/ui.md §1 impose `<div role="group">`.
    <div
      role="group"
      aria-labelledby="cancel-question"
      className="confirm-cancel"
      onKeyDown={(e) => {
        if (e.key === "Escape" && !disabled) onAbandon();
      }}
    >
      <p id="cancel-question">
        Annuler la réservation n° {r.number} ({r.start}–{r.end}) ?
      </p>
      <button type="button" disabled={disabled} onClick={onConfirm}>
        Confirmer l'annulation
      </button>
      <button type="button" ref={abandon} disabled={disabled} onClick={onAbandon}>
        Renoncer
      </button>
    </div>
  );
}

type BookingFormProps = {
  form: Record<FormField, string>;
  /** Demande de réservation en cours : libellé « Réservation en cours… » (FR-013). */
  busy: boolean;
  /** Toute demande en cours désactive le formulaire (FR-013, plan.md P3). */
  disabled: boolean;
  onField: (field: FormField, value: string) => void;
  onSubmit: () => void;
};

/** Heures proposées : « non choisi » (valeur `""`) puis les 48 heures par 30 minutes (FR-015). */
const HOUR_OPTIONS = [
  <option key="" value="">
    non choisi
  </option>,
  ...halfHourSlots().map((h) => (
    <option key={h} value={h}>
      {h}
    </option>
  )),
];

/**
 * Formulaire de réservation de la salle et de la date affichées (FR-006, contracts/ui.md §1).
 * Aucune validation côté client (FR-010) : la saisie est transmise telle quelle, le système décide.
 * Les deux listes d'heures sont identiques et jamais filtrées (FR-015, CL5).
 */
export function BookingForm({ form, busy, disabled, onField, onSubmit }: BookingFormProps) {
  return (
    <form
      aria-labelledby="booking-title"
      noValidate
      onSubmit={(e) => {
        e.preventDefault();
        onSubmit();
      }}
    >
      <h2 id="booking-title">Nouvelle réservation</h2>
      <label>
        Heure de début{" "}
        <select
          value={form.start}
          disabled={disabled}
          onChange={(e) => onField("start", e.currentTarget.value)}
        >
          {HOUR_OPTIONS}
        </select>
      </label>
      <label>
        Heure de fin{" "}
        <select
          value={form.end}
          disabled={disabled}
          onChange={(e) => onField("end", e.currentTarget.value)}
        >
          {HOUR_OPTIONS}
        </select>
      </label>
      <label>
        Nombre de participants{" "}
        <input
          type="text"
          inputMode="numeric"
          value={form.participants}
          disabled={disabled}
          onChange={(e) => onField("participants", e.currentTarget.value)}
        />
      </label>
      <button type="submit" disabled={disabled}>
        {busy ? "Réservation en cours…" : "Réserver"}
      </button>
    </form>
  );
}

/**
 * Message de la dernière action, un seul à la fois (FR-008, FR-009, FR-011, FR-012,
 * contracts/ui.md §3).
 */
export function ActionMessage({ message }: { message: ActionMessageState | null }) {
  if (message === null) return null;
  switch (message.kind) {
    case "booked":
      return <div role="status">{formatBooked(message.reservation)}</div>;
    case "cancelled":
      return <div role="status">{formatCancelled(message.reservation)}</div>;
    // FR-009 : motif du système, tel quel.
    case "refused":
      return <div role="alert">{message.message}</div>;
    // FR-011, US4-8 : indisponibilité, distincte de tout refus ; résultat non confirmé.
    case "unreachable":
      return (
        <div role="alert">
          {message.action === "book"
            ? "Le système de réservation est injoignable : la réservation n'a pas pu être confirmée. Vérifiez la journée avant de réessayer."
            : "Le système de réservation est injoignable : l'annulation n'a pas pu être confirmée. Vérifiez la journée avant de réessayer."}
        </div>
      );
  }
}

type RoomSearchProps = {
  search: SearchState;
  /** Toute demande en cours, d'où qu'elle vienne, désactive la zone (005, FR-012). */
  disabled: boolean;
  onField: (field: SearchField, value: string) => void;
  onSubmit: () => void;
  /** « Réserver » une salle proposée, sans étape de confirmation (005, FR-008). */
  onBook: (room: string) => void;
};

/**
 * Zone « Trouver une salle libre » (005, FR-006, contracts/ui.md §1 de 005). Aucune validation :
 * les critères sont transmis tels quels, le système décide (FR-010 de 003).
 */
export function RoomSearch({ search, disabled, onField, onSubmit, onBook }: RoomSearchProps) {
  const { form, result, pending, message } = search;
  return (
    <section>
      <form
        aria-labelledby="search-title"
        noValidate
        onSubmit={(e) => {
          e.preventDefault();
          onSubmit();
        }}
      >
        <h2 id="search-title">Trouver une salle libre</h2>
        <label>
          Date de la réunion{" "}
          <input
            type="date"
            value={form.date}
            disabled={disabled}
            onChange={(e) => onField("date", e.currentTarget.value)}
          />
        </label>
        <label>
          Début de la réunion{" "}
          <select
            value={form.start}
            disabled={disabled}
            onChange={(e) => onField("start", e.currentTarget.value)}
          >
            {HOUR_OPTIONS}
          </select>
        </label>
        <label>
          Fin de la réunion{" "}
          <select
            value={form.end}
            disabled={disabled}
            onChange={(e) => onField("end", e.currentTarget.value)}
          >
            {HOUR_OPTIONS}
          </select>
        </label>
        <label>
          Participants à la réunion{" "}
          <input
            type="text"
            inputMode="numeric"
            value={form.participants}
            disabled={disabled}
            onChange={(e) => onField("participants", e.currentTarget.value)}
          />
        </label>
        <button type="submit" disabled={disabled}>
          {pending?.action === "search" ? "Recherche en cours…" : "Rechercher"}
        </button>
      </form>
      {message !== null && <div role="alert">{searchMessageText(message, form.date)}</div>}
      {result !== null && (
        <SearchResult
          form={form}
          result={result}
          bookingRoom={pending?.action === "book" ? pending.room : null}
          disabled={disabled}
          onBook={onBook}
        />
      )}
    </section>
  );
}

/**
 * Motif du système tel quel (005, FR-011) ou indisponibilité (005, FR-012). `date` est celle de la
 * demande : tout changement de critère retire le message.
 */
function searchMessageText(message: SearchMessage, date: string): string {
  if (message.kind === "refused") return message.message;
  return message.action === "search"
    ? SEARCH_UNREACHABLE
    : formatFoundRoomUnreachable(message.room, date);
}

type SearchResultProps = {
  form: SearchState["form"];
  result: AvailableRooms;
  /** Salle dont la réservation est en cours (005, FR-012). */
  bookingRoom: string | null;
  disabled: boolean;
  onBook: (room: string) => void;
};

/**
 * Résultat tel que fourni, ni trié ni filtré (005, FR-007). `form` contient les critères de la
 * recherche affichée : toute modification retire le résultat (data-model.md §3, invariants).
 */
function SearchResult({ form, result, bookingRoom, disabled, onBook }: SearchResultProps) {
  return (
    <>
      <h3>
        Résultat pour le {form.date}, de {form.start} à {form.end},{" "}
        {toParticipants(form.participants)} participant(s)
      </h3>
      {result.rooms.length === 0 ? (
        <p role="status">{result.message}</p>
      ) : (
        <ul>
          {result.rooms.map((r) => (
            <li key={r.name}>
              {r.name} ({r.capacity} places){" "}
              <button
                type="button"
                aria-label={r.name === bookingRoom ? undefined : `Réserver la salle ${r.name}`}
                disabled={disabled}
                onClick={() => onBook(r.name)}
              >
                {r.name === bookingRoom ? "Réservation en cours…" : "Réserver"}
              </button>
            </li>
          ))}
        </ul>
      )}
    </>
  );
}
