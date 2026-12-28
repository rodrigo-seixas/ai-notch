import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { releaseNotes } from "./release-notes.mjs";

test("o texto da release descreve o app e traz os links da SignPath (spec 007, FR-002)", () => {
  const text = releaseNotes("v0.9.0");
  assert.match(text, /AI Notch v0\.9\.0/);
  assert.match(text, /cota de cada assistente de IA/);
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
  // UTF-8 com BOM: o NSIS em Unicode mostra os acentos certos.
  assert.deepEqual([...bytes.subarray(0, 3)], [0xef, 0xbb, 0xbf]);
  const text = bytes.toString("utf8");
  assert.match(text, /https:\/\/github\.com\/rodrigo-seixas\/ai-notch\/blob\/main\/PRIVACY\.md/);
  assert.match(text, /iniciar com o Windows/i);
  assert.match(text, /WebView2/);
  assert.match(text, /MIT License/);
  const conf = JSON.parse(readFileSync(new URL("../src-tauri/tauri.conf.json", import.meta.url), "utf8"));
  assert.equal(conf.bundle.licenseFile, "windows/instalador-aviso.txt");
});
