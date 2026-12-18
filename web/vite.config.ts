import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Khi chạy trong Docker, máy chủ Rust ở máy thật: đặt READCLUE_API=http://host.docker.internal:8090.
const api = process.env.READCLUE_API ?? "http://127.0.0.1:8090";

export default defineConfig({
  plugins: [react()],
  server: { port: 5173, proxy: { "/api": api } },
});
