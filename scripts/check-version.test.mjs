import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { checkVersion, cargoVersion } from "./check-version.mjs";

function fixture({ pkg = "0.1.0", cargo = "0.1.0", conf = "../package.json" } = {}) {
  const root = mkdtempSync(join(tmpdir(), "check-version-"));
  mkdirSync(join(root, "src-tauri"));
  writeFileSync(join(root, "package.json"), JSON.stringify({ name: "ai-notch", version: pkg }));
  writeFileSync(
    join(root, "src-tauri", "Cargo.toml"),
    `[package]\nname = "ai-notch"\nversion = "${cargo}"\n\n[dependencies]\ntauri = { version = "2" }\nserde = { version = "9.9.9" }\n`,
  );
  writeFileSync(join(root, "src-tauri", "tauri.conf.json"), JSON.stringify({ version: conf }));
  return root;
}

test("tag igual às três versões passa", () => {
  assert.deepEqual(checkVersion("v0.1.0", fixture()), { ok: true, errors: [] });
});

test("tauri.conf.json com ../package.json é resolvido para a versão do package.json", () => {
  const root = fixture({ pkg: "1.2.3", cargo: "1.2.3" });
  assert.equal(checkVersion("v1.2.3", root).ok, true);
  const bad = checkVersion("v0.1.0", root);
  assert.equal(bad.ok, false);
  assert.ok(bad.errors.some((e) => e.includes("tauri.conf.json") && e.includes("1.2.3")));
});

test("tauri.conf.json com versão literal também é conferido", () => {
  assert.equal(checkVersion("v0.1.0", fixture({ conf: "0.1.0" })).ok, true);
  const r = checkVersion("v0.1.0", fixture({ conf: "0.2.0" }));
  assert.equal(r.ok, false);
  assert.match(r.errors.join("\n"), /tauri\.conf\.json está com a versão 0\.2\.0, mas a tag pede 0\.1\.0/);
});

test("tag sem v falha com mensagem em português", () => {
  const r = checkVersion("0.1.0", fixture());
  assert.equal(r.ok, false);
  assert.match(r.errors[0], /não é uma versão válida/);
});

test("tag que não é SemVer falha", () => {
  for (const tag of ["v1.0", "v1.0.0.0", "vabc", "", undefined]) {
    assert.equal(checkVersion(tag, fixture()).ok, false, `tag ${tag}`);
  }
});

test("package.json divergente falha citando arquivo e versão", () => {
  const r = checkVersion("v0.1.0", fixture({ pkg: "0.1.1", cargo: "0.1.0" }));
  assert.equal(r.ok, false);
  assert.ok(r.errors.some((e) => e.startsWith("package.json está com a versão 0.1.1")));
});

test("Cargo.toml divergente falha e ignora versões das dependências", () => {
  const r = checkVersion("v0.1.0", fixture({ cargo: "0.0.9" }));
  assert.equal(r.ok, false);
  assert.deepEqual(r.errors, ["src-tauri/Cargo.toml está com a versão 0.0.9, mas a tag pede 0.1.0."]);
  assert.equal(cargoVersion('[dependencies]\nversion = "9"\n[package]\nversion = "0.3.0"\n'), "0.3.0");
});

test("linha de comando sai com código 1 e mensagem quando a tag não bate", () => {
  const script = fileURLToPath(new URL("./check-version.mjs", import.meta.url));
  const r = spawnSync(process.execPath, [script, "v999.0.0"], { encoding: "utf8" });
  assert.equal(r.status, 1);
  assert.match(r.stderr, /mas a tag pede 999\.0\.0/);
});
