#!/usr/bin/env node
// Texto da página de cada versão no GitHub Releases (spec 007, FR-002).
// A SignPath pede a descrição do app e o link para a política de assinatura
// na página de download. Uso: node scripts/release-notes.mjs v1.2.3

import { fileURLToPath } from "node:url";

const REPO = "https://github.com/rodrigo-seixas/ai-notch";

/** Texto em Markdown da versão `tag` (ex.: "v0.9.0"). */
export function releaseNotes(tag) {
  return [
    `AI Notch ${tag} para Windows 10 e 11.`,
    "",
    "Um notch na borda da tela mostra quanto da cota de cada assistente de IA (Claude, Codex, Grok, GitHub Copilot e Gemini) já foi usado e quando ela reinicia.",
    "",
    "**Instalar:** baixe o `AI-Notch-Setup.exe` abaixo e siga o [README](" + REPO + "#instalação-windows-10-e-11). Quem já tem o app recebe esta versão pela atualização automática, se a busca automática estiver ligada nas Configurações.",
    "",
    `- [Política de assinatura de código](${REPO}#política-de-assinatura-de-código)`,
    `- [Política de privacidade](${REPO}/blob/main/PRIVACY.md)`,
  ].join("\n");
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const tag = process.argv[2];
  if (!tag) {
    console.error("Uso: node scripts/release-notes.mjs vX.Y.Z");
    process.exit(1);
  }
  process.stdout.write(releaseNotes(tag) + "\n");
}
