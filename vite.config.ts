/// <reference types="vitest/config" />
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
// @ts-expect-error tipos de node:process não estão instalados (@types/node)
import process from "node:process";
const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig(() => ({
  plugins: [react()],

  // A CSP do app (`default-src 'self'`) bloqueia imagens em `data:`. Sem
  // embutir, o ícone vira um arquivo servido pelo próprio app.
  // Duas páginas: o notch (index.html) e a tela de Configurações (settings.html).
  build: {
    assetsInlineLimit: 0,
    rollupOptions: {
      input: {
        main: "index.html",
        settings: "settings.html",
      },
      // Mantém os avisos de licença (/*! ... */) no app compilado: a licença
      // MIT dos ícones das IAs pede o aviso em toda cópia (spec 010, FR-009).
      output: { comments: { legal: true } },
    },
  },

  test: {
    environment: "jsdom",
    // Só os testes do frontend; scripts/ e .claude/hooks/ rodam no node --test.
    include: ["src/**/*.test.{ts,tsx}"],
    // A tela de Configurações monta a janela inteira a cada teste; com os
    // arquivos rodando em paralelo, 5 s às vezes não bastam (spec 016).
    testTimeout: 15_000,
  },

  // Opções do Vite pensadas para o Tauri, aplicadas só em `tauri dev` e `tauri build`:
  // 1. não esconder os erros do Rust
  clearScreen: false,
  // 2. o Tauri espera uma porta fixa; falhar se ela estiver ocupada
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // 3. o Vite não observa `src-tauri`
      ignored: ["**/src-tauri/**"],
    },
  },
}));
