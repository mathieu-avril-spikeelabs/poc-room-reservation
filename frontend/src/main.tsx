import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { createHttpApi } from "./api";
import { localDate } from "./slots";
import "./styles.css";

// Point d'entrée : l'API réelle (à travers le proxy /api) et la date du jour locale (FR-003).
const root = document.getElementById("root");
if (root) {
  createRoot(root).render(
    <StrictMode>
      <App api={createHttpApi(window.fetch.bind(window))} today={() => localDate(new Date())} />
    </StrictMode>,
  );
}
