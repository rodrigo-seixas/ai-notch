#!/usr/bin/env node
// Confere se a tag do release bate com a versão do package.json, do
// src-tauri/Cargo.toml e do src-tauri/tauri.conf.json (FR-017).
// Uso: node scripts/check-version.mjs v1.2.3
// Contrato: specs/001-installable-skeleton/contracts/release-pipeline.md

import { readFileSync } from "node:fs";
import { join, dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const SEMVER_TAG = /^v(\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?)$/;

/** Versão do [package] do Cargo.toml (ignora versões de dependências). */
export function cargoVersion(text) {
  let inPackage = false;
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim();
    if (line.startsWith("[")) {
      inPackage = line === "[package]";
      continue;
    }
    const m = inPackage && line.match(/^version\s*=\s*"([^"]+)"/);
    if (m) return m[1];
  }
  return null;
}

/**
 * Compara a tag com as versões dos três arquivos.
 * Devolve { ok, errors } com mensagens em português.
 */
export function checkVersion(tag, root) {
  const errors = [];
  const tagMatch = SEMVER_TAG.exec(tag ?? "");
  if (!tagMatch) {
    return {
      ok: false,
      errors: [`A tag "${tag ?? ""}" não é uma versão válida. Use o formato vX.Y.Z, por exemplo v0.1.0.`],
    };
  }
  const expected = tagMatch[1];

  const pkgPath = join(root, "package.json");
  const pkgVersion = JSON.parse(readFileSync(pkgPath, "utf8")).version ?? null;

  const cargoPath = join(root, "src-tauri", "Cargo.toml");
  const cargo = cargoVersion(readFileSync(cargoPath, "utf8"));

  const confPath = join(root, "src-tauri", "tauri.conf.json");
  let confVersion = JSON.parse(readFileSync(confPath, "utf8")).version ?? null;
  if (typeof confVersion === "string" && confVersion.endsWith(".json")) {
    const ref = resolve(dirname(confPath), confVersion);
    confVersion = JSON.parse(readFileSync(ref, "utf8")).version ?? null;
  }

  const found = [
    ["package.json", pkgVersion],
    ["src-tauri/Cargo.toml", cargo],
    ["src-tauri/tauri.conf.json", confVersion],
  ];
  for (const [file, version] of found) {
    if (version !== expected) {
      errors.push(`${file} está com a versão ${version ?? "(não encontrada)"}, mas a tag pede ${expected}.`);
    }
  }
  return { ok: errors.length === 0, errors };
}

const isMain = process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href;
if (isMain) {
  const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
  const { ok, errors } = checkVersion(process.argv[2], root);
  if (ok) {
    console.log(`Versão conferida: ${process.argv[2]} bate com os três arquivos.`);
  } else {
    for (const e of errors) console.error(e);
    process.exit(1);
  }
}
