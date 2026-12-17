import { useEffect, useReducer } from "react";
import type { Api } from "./api";
import { DayView, RoomDayPicker } from "./components";
import { initial, reduce } from "./state";

/** Dépendances injectées (research.md W5) : l'API et la date du jour `YYYY-MM-DD`. */
export type AppProps = { api: Api; today: () => string };

/**
 * Écran unique de réservation (contracts/ui.md §1). L'état est porté par le réducteur pur ;
 * ce composant déclenche les appels à l'`Api` et traduit chaque résultat en événement (W4).
 */
export function App({ api, today }: AppProps) {
  const [state, dispatch] = useReducer(reduce, today(), initial);

  // Au montage : liste des salles (FR-001, FR-002). Un résultat arrivé après le démontage est ignoré.
  useEffect(() => {
    let active = true;
    api.listRooms().then((result) => {
      if (!active) return;
      dispatch(
        result.kind === "ok"
          ? { type: "roomsLoaded", rooms: result.value }
          : { type: "roomsUnreachable" },
      );
    });
    return () => {
      active = false;
    };
  }, [api]);

  // À chaque nouvelle demande de journée (`daySeq`) : lecture de la journée (FR-004, CL2).
  const dayRoom = state.day.status === "loading" ? state.room : null;
  const { date, daySeq: seq } = state;
  useEffect(() => {
    if (dayRoom === null) return;
    let active = true;
    api.listDay(dayRoom, date).then((result) => {
      if (!active) return;
      if (result.kind === "ok") dispatch({ type: "dayLoaded", seq, reservations: result.value });
      else if (result.kind === "refused")
        dispatch({ type: "dayRefused", seq, message: result.message });
      else dispatch({ type: "dayUnreachable", seq });
    });
    return () => {
      active = false;
    };
  }, [api, dayRoom, date, seq]);

  return (
    <main>
      <h1>Réservation de salles</h1>
      {state.rooms.status === "ready" ? (
        <>
          <RoomDayPicker
            rooms={state.rooms.rooms}
            room={state.room}
            date={state.date}
            disabled={state.pending !== null}
            onRoom={(name) => dispatch({ type: "roomSelected", name })}
            onDate={(value) => dispatch({ type: "dateSelected", date: value })}
          />
          {state.room !== null && <DayView room={state.room} date={state.date} day={state.day} />}
          <p>La réservation depuis l'interface arrive dans une prochaine version.</p>
        </>
      ) : state.rooms.status === "loading" ? (
        <p role="status">Chargement des salles…</p>
      ) : null}
    </main>
  );
}
