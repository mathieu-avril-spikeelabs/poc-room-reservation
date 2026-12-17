import { useReducer } from "react";
import type { Api } from "./api";
import { initial, reduce } from "./state";

/** Dépendances injectées (research.md W5) : l'API et la date du jour `YYYY-MM-DD`. */
export type AppProps = { api: Api; today: () => string };

/** Écran unique de réservation (contracts/ui.md §1). */
export function App({ today }: AppProps) {
  const [_state] = useReducer(reduce, today(), initial);
  return (
    <main>
      <h1>Réservation de salles</h1>
      <p>La consultation des salles arrive dans une prochaine version.</p>
    </main>
  );
}
