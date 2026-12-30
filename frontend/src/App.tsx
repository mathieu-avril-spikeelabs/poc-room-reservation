import { useEffect, useReducer, useRef } from "react";
import type { Api } from "./api";
import {
  ActionMessage,
  BookingForm,
  CancelConfirmation,
  DayView,
  ModificationForm,
  RoomDayPicker,
  RoomSearch,
  Unavailable,
} from "./components";
import { initialApp, isBusy, reduceApp } from "./search";
import { toParticipants } from "./slots";

/** Dépendances injectées (research.md W5) : l'API et la date du jour `YYYY-MM-DD`. */
export type AppProps = { api: Api; today: () => string };

/**
 * Écran unique : vue de la journée (003, 004) et recherche d'une salle libre (005). L'état est
 * porté par le réducteur pur ; ce composant déclenche les appels à l'`Api` et traduit chaque
 * résultat en événement (W4).
 */
export function App({ api, today }: AppProps) {
  const [app, dispatch] = useReducer(reduceApp, today(), initialApp);
  const { screen: state, search } = app;

  // Au montage, puis à chaque « Réessayer » (`rooms` repassé en chargement) : liste des salles
  // (FR-001, FR-002, FR-011, P4). Un résultat arrivé après le démontage est ignoré.
  const roomsLoading = state.rooms.status === "loading";
  useEffect(() => {
    if (!roomsLoading) return;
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
  }, [api, roomsLoading]);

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

  // Dernier état rendu, lu par les effets de demande sans les relancer à chaque saisie.
  const latest = useRef(app);
  latest.current = app;

  // Passage à `pending = book` : un seul appel `api.book` pour la salle et la date affichées
  // (FR-006, FR-013, W7). La relecture de la journée part de `bookAccepted` (effet ci-dessus, W9).
  const booking = state.pending?.action === "book";
  useEffect(() => {
    if (!booking) return;
    const { room, date: bookDate, form } = latest.current.screen;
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

  // Passage à `pending = modify` : un seul appel `api.modify`, avec les quatre éléments saisis
  // (004, FR-011, FR-014, M6). La relecture de la journée part de `modifyAccepted`.
  const modifying = state.pending?.action === "modify" ? state.pending.number : null;
  useEffect(() => {
    const form = latest.current.screen.edit?.form;
    if (modifying === null || form === undefined) return;
    let active = true;
    api
      .modify(modifying, { ...form, participants: toParticipants(form.participants) })
      .then((result) => {
        if (!active) return;
        if (result.kind === "ok") dispatch({ type: "modifyAccepted", reservation: result.value });
        else if (result.kind === "refused")
          dispatch({ type: "modifyRefused", message: result.message });
        else dispatch({ type: "modifyUnreachable" });
      });
    return () => {
      active = false;
    };
  }, [api, modifying]);

  // Passage à `search.pending = search` : un seul appel `api.searchRooms` avec les critères
  // affichés (005, FR-006, FR-012).
  const searching = search.pending?.action === "search";
  useEffect(() => {
    if (!searching) return;
    const { form } = latest.current.search;
    let active = true;
    api.searchRooms({ ...form, participants: toParticipants(form.participants) }).then((result) => {
      if (!active) return;
      if (result.kind === "ok") dispatch({ type: "searchSucceeded", result: result.value });
      else if (result.kind === "refused")
        dispatch({ type: "searchRefused", message: result.message });
      else dispatch({ type: "searchUnreachable" });
    });
    return () => {
      active = false;
    };
  }, [api, searching]);

  // Passage à `search.pending = book` : un seul appel `api.book` pour la salle proposée, avec les
  // critères de la recherche affichée (005, FR-008). La journée est relue après
  // `foundRoomAccepted` (005, FR-009).
  const foundRoom = search.pending?.action === "book" ? search.pending.room : null;
  useEffect(() => {
    if (foundRoom === null) return;
    const { form } = latest.current.search;
    let active = true;
    api
      .book(foundRoom, { ...form, participants: toParticipants(form.participants) })
      .then((result) => {
        if (!active) return;
        if (result.kind === "ok")
          dispatch({ type: "foundRoomAccepted", reservation: result.value });
        else if (result.kind === "refused")
          dispatch({ type: "foundRoomRefused", message: result.message });
        else dispatch({ type: "foundRoomUnreachable" });
      });
    return () => {
      active = false;
    };
  }, [api, foundRoom]);

  // FR-013, plan.md P3 et 005, FR-012 : tous les contrôles des deux zones sont désactivés tant
  // qu'une demande est en cours, d'où qu'elle vienne.
  const busy = isBusy(app);

  return (
    <main>
      <h1>Réservation de salles</h1>
      {state.rooms.status === "ready" ? (
        <div className="zones">
          <div>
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
                editing={state.edit !== null}
                onModify={(reservation) => dispatch({ type: "modifyRequested", reservation })}
                onCancel={(reservation) => dispatch({ type: "cancelRequested", reservation })}
                onRetry={() => dispatch({ type: "dayRetry" })}
              />
            )}
            {state.confirmCancel !== null && (
              <CancelConfirmation
                reservation={state.confirmCancel}
                disabled={busy}
                onConfirm={() => dispatch({ type: "cancelConfirmed" })}
                onAbandon={() => dispatch({ type: "cancelAbandoned" })}
              />
            )}
            {state.edit !== null && (
              <ModificationForm
                reservation={state.edit.reservation}
                form={state.edit.form}
                busy={modifying !== null}
                disabled={busy}
                onField={(field, value) => dispatch({ type: "modifyFieldChanged", field, value })}
                onSubmit={() => dispatch({ type: "modifySubmitted" })}
                onAbandon={() => dispatch({ type: "modifyAbandoned" })}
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
          </div>
          <RoomSearch
            search={search}
            disabled={busy}
            onField={(field, value) => dispatch({ type: "searchFieldChanged", field, value })}
            onSubmit={() => dispatch({ type: "searchSubmitted" })}
            onBook={(room) => dispatch({ type: "foundRoomSubmitted", room })}
          />
        </div>
      ) : state.rooms.status === "loading" ? (
        <p role="status">Chargement des salles…</p>
      ) : (
        // US4-9 : ni liste de salles ni journée ; « Réessayer » recharge les salles.
        <Unavailable
          text="Le système de réservation est injoignable : impossible d'afficher la liste des salles."
          onRetry={() => dispatch({ type: "roomsRetry" })}
        />
      )}
    </main>
  );
}
