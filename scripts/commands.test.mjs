// Todo comando do app precisa estar nos três lugares: no `generate_handler!`
// (lib.rs), no manifesto (build.rs) e na permissão da janela que o chama.
// Sem isso, a chamada falha só no app instalado (bug da 0.16.0: a lista
// "No notch" não aplicava a mudança).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";

const read = (p) => readFileSync(new URL(`../${p}`, import.meta.url), "utf8");
const handlers = [...read("src-tauri/src/lib.rs").matchAll(/^\s+\w+::(\w+),?$/gm)].map((m) => m[1]);
const manifest = [...read("src-tauri/build.rs").matchAll(/^\s+"(\w+)",$/gm)].map((m) => m[1]);
const allowed = (file) =>
  JSON.parse(read(`src-tauri/capabilities/${file}`))
    .permissions.filter((p) => typeof p === "string" && p.startsWith("allow-"))
    .map((p) => p.slice("allow-".length).replaceAll("-", "_"));
const invoked = (file) => [...read(file).matchAll(/invoke(?:<[^>]*>)?\(\s*["'`](\w+)["'`]/g)].map((m) => m[1]);

// Arquivos do frontend que chamam `invoke` (fora dos testes). Cada um precisa
// estar ligado a uma janela abaixo; um arquivo novo que chame o Rust sem
// estar aqui falha o teste, em vez de passar sem ser visto.
const WINDOWS = {
  "settings.json": ["src/settings/main.tsx"],
  "default.json": ["src/App.tsx", "src/main.tsx"],
};
const sources = readdirSync(new URL("../src", import.meta.url), { recursive: true })
  .map((f) => `src/${f.replaceAll("\\", "/")}`)
  .filter((f) => /\.(ts|tsx)$/.test(f) && !/\.test\.tsx?$/.test(f));

test("cada comando registrado está no manifesto", () => {
  assert.ok(handlers.includes("get_provider_snapshots"), "a última linha do generate_handler! também conta");
  assert.deepEqual(handlers.filter((c) => !manifest.includes(c)), []);
});

test("cada comando que a tela de Configurações chama tem permissão", () => {
  const calls = invoked("src/settings/main.tsx");
  assert.ok(calls.includes("set_notch_providers"));
  assert.deepEqual(calls.filter((c) => !allowed("settings.json").includes(c)), []);
});

test("cada comando que o notch chama tem permissão", () => {
  const calls = [...invoked("src/App.tsx"), ...invoked("src/main.tsx")];
  assert.ok(calls.length > 0, "o notch chama o Rust; zero chamadas é regex quebrada");
  assert.deepEqual(calls.filter((c) => !allowed("default.json").includes(c)), []);
});

test("todo arquivo que chama o Rust está ligado a uma janela", () => {
  const mapped = Object.values(WINDOWS).flat();
  const callers = sources.filter((f) => invoked(f).length > 0);
  assert.ok(callers.length >= 2);
  assert.deepEqual(callers.filter((f) => !mapped.includes(f)), []);
});
