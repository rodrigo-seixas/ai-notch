import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { releaseNotes } from "./release-notes.mjs";

test("o texto da release descreve o app e traz os links da SignPath (spec 007, FR-002)", () => {
  const text = releaseNotes("v0.9.0");
  assert.match(text, /AI Notch v0\.9\.0/);
  assert.match(text, /cota de cada assistente de IA/);
  // As cinco IAs da 1.0 (spec 020, FR-003).
  for (const name of ["Claude", "Codex", "Grok", "GitHub Copilot", "Gemini"]) assert.match(text, new RegExp(name));
  assert.doesNotMatch(text, /hoje Claude e Codex/);
  assert.match(text, /AI-Notch-Setup\.exe/);
  assert.match(text, /\(https:\/\/github\.com\/rodrigo-seixas\/ai-notch#política-de-assinatura-de-código\)/);
  assert.match(text, /\(https:\/\/github\.com\/rodrigo-seixas\/ai-notch\/blob\/main\/PRIVACY\.md\)/);
});

test("as âncoras do texto existem no README", () => {
  const readme = readFileSync(new URL("../README.md", import.meta.url), "utf8");
  assert.match(readme, /^## Política de assinatura de código$/m);
  assert.match(readme, /^## Instalação \(Windows 10 e 11\)$/m);
  assert.match(readme, /Free code signing provided by \[SignPath\.io\]/);
});

test("o aviso do instalador traz a privacidade, o início com o Windows e o WebView2 (FR-004)", () => {
  const bytes = readFileSync(new URL("../src-tauri/windows/instalador-aviso.txt", import.meta.url));
  // UTF-8 sem BOM: o empacotador do Tauri grava a cópia para o NSIS com o
  // BOM; um BOM aqui sairia dobrado na primeira linha (revisão de QA).
  assert.notDeepEqual([...bytes.subarray(0, 3)], [0xef, 0xbb, 0xbf]);
  const text = bytes.toString("utf8");
  assert.match(text, /https:\/\/github\.com\/rodrigo-seixas\/ai-notch\/blob\/main\/PRIVACY\.md/);
  assert.match(text, /iniciar com o Windows/i);
  assert.match(text, /WebView2/);
  assert.match(text, /MIT License/);
  const conf = JSON.parse(readFileSync(new URL("../src-tauri/tauri.conf.json", import.meta.url), "utf8"));
  assert.equal(conf.bundle.licenseFile, "windows/instalador-aviso.txt");
});

test("a política de privacidade diz o que sai do computador (spec 007, história 1, cenário 3)", () => {
  const text = readFileSync(new URL("../PRIVACY.md", import.meta.url), "utf8");
  for (const piece of [
    "api.anthropic.com",
    "github.com",
    "githubusercontent.com",
    "WebView2",
    "Iniciar com o Windows",
    "Procurar atualizações automaticamente",
    "Atualizar para",
  ]) {
    assert.ok(text.includes(piece), `falta ${piece}`);
  }
});

test("o fluxo de release usa o texto gerado pelo script (FR-002)", () => {
  const yml = readFileSync(new URL("../.github/workflows/release.yml", import.meta.url), "utf8");
  assert.match(yml, /node scripts\/release-notes\.mjs "\$TAG"/);
  assert.match(yml, /releaseBody: \$\{\{ steps\.notas\.outputs\.texto \}\}/);
});
