// Todo comando do app precisa estar nos três lugares: no `generate_handler!`
// (lib.rs), no manifesto (build.rs) e na permissão da janela que o chama.
// Sem isso, a chamada falha só no app instalado (bug da 0.16.0: a lista
// "No notch" não aplicava a mudança).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const read = (p) => readFileSync(new URL(`../${p}`, import.meta.url), "utf8");
const handlers = [...read("src-tauri/src/lib.rs").matchAll(/^\s+\w+::(\w+),$/gm)].map((m) => m[1]);
const manifest = [...read("src-tauri/build.rs").matchAll(/^\s+"(\w+)",$/gm)].map((m) => m[1]);
const allowed = (file) =>
  JSON.parse(read(`src-tauri/capabilities/${file}`))
    .permissions.filter((p) => typeof p === "string" && p.startsWith("allow-"))
    .map((p) => p.slice("allow-".length).replaceAll("-", "_"));
const invoked = (file) => [...read(file).matchAll(/invoke(?:<[^>]*>)?\("(\w+)"/g)].map((m) => m[1]);

test("cada comando registrado está no manifesto", () => {
  assert.ok(handlers.length > 10);
  assert.deepEqual(handlers.filter((c) => !manifest.includes(c)), []);
});

test("cada comando que a tela de Configurações chama tem permissão", () => {
  const calls = invoked("src/settings/main.tsx");
  assert.ok(calls.includes("set_notch_providers"));
  assert.deepEqual(calls.filter((c) => !allowed("settings.json").includes(c)), []);
});

test("cada comando que o notch chama tem permissão", () => {
  const calls = [...invoked("src/App.tsx"), ...invoked("src/main.tsx")];
  assert.deepEqual(calls.filter((c) => !allowed("default.json").includes(c)), []);
});
