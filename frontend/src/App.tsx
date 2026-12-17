import { useEffect, useReducer, useRef } from "react";
import type { Api } from "./api";
import {
  ActionMessage,
  BookingForm,
  CancelConfirmation,
  DayView,
  RoomDayPicker,
} from "./components";
import { toParticipants } from "./slots";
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

  // Dernier état rendu, lu par l'effet de réservation sans le relancer à chaque saisie.
  const latest = useRef(state);
  latest.current = state;

  // Passage à `pending = book` : un seul appel `api.book` pour la salle et la date affichées
  // (FR-006, FR-013, W7). La relecture de la journée part de `bookAccepted` (effet ci-dessus, W9).
  const booking = state.pending?.action === "book";
  useEffect(() => {
    if (!booking) return;
    const { room, date: bookDate, form } = latest.current;
    let active = true;
    api
      .book(room ?? "", {
        date: bookDate,
        start: form.start,
        end: form.end,
        participants: toParticipants(form.participants),
      })
      .then((result) => {
        if (!active) return;
        if (result.kind === "ok") dispatch({ type: "bookAccepted", reservation: result.value });
        else if (result.kind === "refused")
          dispatch({ type: "bookRefused", message: result.message });
        else dispatch({ type: "bookUnreachable" });
      });
    return () => {
      active = false;
    };
  }, [api, booking]);

  // Passage à `pending = cancel` : un seul appel `api.cancel` pour le numéro confirmé (FR-007,
  // FR-013). La relecture de la journée part de `cancelAccepted` (W9).
  const cancelling = state.pending?.action === "cancel" ? state.pending.number : null;
  useEffect(() => {
    if (cancelling === null) return;
    let active = true;
    api.cancel(cancelling).then((result) => {
      if (!active) return;
      if (result.kind === "ok") dispatch({ type: "cancelAccepted", reservation: result.value });
      else if (result.kind === "refused")
        dispatch({ type: "cancelRefused", message: result.message });
      else dispatch({ type: "cancelUnreachable" });
    });
    return () => {
      active = false;
    };
  }, [api, cancelling]);

  // FR-013, plan.md P3 : tous les contrôles sont désactivés tant qu'une demande est en cours.
  const busy = state.pending !== null;

  return (
    <main>
      <h1>Réservation de salles</h1>
      {state.rooms.status === "ready" ? (
        <>
          <RoomDayPicker
            rooms={state.rooms.rooms}
            room={state.room}
            date={state.date}
            disabled={busy}
            onRoom={(name) => dispatch({ type: "roomSelected", name })}
            onDate={(value) => dispatch({ type: "dateSelected", date: value })}
          />
          {state.room !== null && (
            <DayView
              room={state.room}
              date={state.date}
              day={state.day}
              disabled={busy}
              onCancel={(reservation) => dispatch({ type: "cancelRequested", reservation })}
            />
          )}
          {state.confirmCancel !== null && (
            <CancelConfirmation
              reservation={state.confirmCancel}
              onConfirm={() => dispatch({ type: "cancelConfirmed" })}
              onAbandon={() => dispatch({ type: "cancelAbandoned" })}
            />
          )}
          <ActionMessage message={state.message} />
          {state.room !== null && (
            <BookingForm
              form={state.form}
              busy={booking}
              disabled={busy}
              onField={(field, value) => dispatch({ type: "fieldChanged", field, value })}
              onSubmit={() => dispatch({ type: "bookSubmitted" })}
            />
          )}
        </>
      ) : state.rooms.status === "loading" ? (
        <p role="status">Chargement des salles…</p>
      ) : null}
    </main>
  );
}
