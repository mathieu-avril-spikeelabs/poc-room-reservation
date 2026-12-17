/**
 * Composants d'affichage de l'écran (contracts/ui.md). Ils ne lisent que leurs propriétés ;
 * les libellés visibles et rôles ARIA sont ceux du contrat de l'interface (FR-014).
 */
import type { Room } from "./api";
import { formatBooked } from "./messages";
import { halfHourSlots } from "./slots";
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

type DayViewProps = { room: string; date: string; day: DayViewState };

/**
 * Journée d'une salle (FR-004, FR-005, contracts/ui.md §1–§2) : réservations dans l'ordre fourni
 * par le système (SC-006), état de chargement distinct de la journée vide.
 */
export function DayView({ room, date, day }: DayViewProps) {
  return (
    <section>
      <h2>
        Réservations du {date} — {room}
      </h2>
      <DayContent day={day} />
    </section>
  );
}

function DayContent({ day }: { day: DayViewState }) {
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
            </tr>
          </thead>
          <tbody>
            {day.reservations.map((r) => (
              <tr key={r.number}>
                <td>{r.number}</td>
                <td>{r.start}</td>
                <td>{r.end}</td>
                <td>{r.participants}</td>
              </tr>
            ))}
          </tbody>
        </table>
      );
    default:
      // `refused` et `unreachable` : livrés par US4, pas encore produits par le réducteur.
      return null;
  }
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
 * Message de la dernière action, un seul à la fois (FR-008, FR-012, contracts/ui.md §3).
 */
export function ActionMessage({ message }: { message: ActionMessageState | null }) {
  if (message === null) return null;
  switch (message.kind) {
    case "booked":
      return <div role="status">{formatBooked(message.reservation)}</div>;
    default:
      // `cancelled` (US3), `refused` et `unreachable` (US4) : pas encore produits par le réducteur.
      return null;
  }
}
