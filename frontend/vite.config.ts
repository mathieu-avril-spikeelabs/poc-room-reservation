import { defineConfig } from "vitest/config";

// Serveur de développement et tests (research.md W2, W3, W5).
// Le navigateur appelle l'API par des URL relatives préfixées par /api ; le serveur de
// développement les relaie vers l'API (127.0.0.1:3000) en retirant ce préfixe : même origine,
// donc aucun CORS. L'adresse de l'API n'existe qu'ici.
export default defineConfig({
  server: {
    host: "127.0.0.1",
    port: 5173,
    strictPort: true,
    proxy: {
      "/api": {
        target: "http://127.0.0.1:3000",
        rewrite: (path) => path.replace(/^\/api/, ""),
      },
    },
  },
  test: {
    environment: "jsdom",
    include: ["src/**/*.test.{ts,tsx}"],
  },
});
