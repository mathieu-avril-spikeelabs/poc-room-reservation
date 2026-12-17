/**
 * Composants d'affichage de l'écran (contracts/ui.md). Ils ne lisent que leurs propriétés ;
 * les libellés visibles et rôles ARIA sont ceux du contrat de l'interface (FR-014).
 */
import type { Room } from "./api";
import type { DayView as DayViewState } from "./state";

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
