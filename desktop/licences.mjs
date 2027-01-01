// Collects the licence texts of everything compiled into the app, for the installer.
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const cargo = ["metadata", "--format-version=1", "--locked", "--filter-platform=x86_64-pc-windows-msvc"];
const { packages, resolve } = JSON.parse(execFileSync("cargo", cargo, { cwd: "..", maxBuffer: 1e9 }));
const used = new Set(resolve.nodes.map((n) => n.id));
const parts = packages
  .filter((p) => used.has(p.id) && (p.source || p.name === "tinyasr"))
  .map((p) => ({ name: `${p.name} ${p.version}`, licence: p.license, url: p.repository, dir: dirname(p.manifest_path) }));
for (const name of ["svelte", "@tauri-apps/api", "@fontsource-variable/inter"]) {
  const dir = join("node_modules", name);
  const p = JSON.parse(readFileSync(join(dir, "package.json"), "utf8"));
  parts.push({ name: `${name} ${p.version}`, licence: p.license, url: p.homepage, dir });
}
parts.push({ name: "Hex: sounds", licence: "MIT", url: "https://github.com/anomalyco/hex", dir: "src/sounds" });
parts.unshift({ name: "Spooky", licence: "GPL-3.0-or-later", url: "https://github.com/iamRed-One/spooky-voice", dir: ".." });

const texts = new Map();
for (const part of parts) {
  const files = readdirSync(part.dir).filter((f) => /^(licen[cs]e|copying|notice|unlicense)/i.test(f) && !/\.(rs|spdx)$/i.test(f));
  const text = files.map((f) => readFileSync(join(part.dir, f), "utf8").replaceAll("\r\n", "\n").trim()).join("\n\n");
  texts.set(text, [...(texts.get(text) ?? []), `${part.name} (${part.licence}) ${part.url ?? ""}`.trim()]);
}
const line = "=".repeat(80);
const out = [...texts].map(([text, names]) => `${line}\n${names.join("\n")}\n${line}\n\n${text || "No licence file is included in the package."}\n`);
writeFileSync("src-tauri/licences.txt", out.join("\n"));
console.log(`licences.txt: ${parts.length} packages, without a licence file: ${texts.get("")?.length ?? 0}`);