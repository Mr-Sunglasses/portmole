#!/usr/bin/env node
// Runs the prebuilt mole binary for this platform.
"use strict";

const { spawn } = require("node:child_process");
const { existsSync } = require("node:fs");
const path = require("node:path");

// Windows on ARM runs x64 programs.
const arch = process.platform === "win32" ? "x64" : process.arch;
const platform = `${process.platform}-${arch}`;
const name = process.platform === "win32" ? "mole.exe" : "mole";
const binary = path.join(__dirname, "bin", platform, name);

if (!existsSync(binary)) {
  console.error(
    `mole: no prebuilt binary for ${platform}, install with: cargo install portmole`,
  );
  process.exit(1);
}

const child = spawn(binary, process.argv.slice(2), { stdio: "inherit" });

// The terminal sends Ctrl+C to both processes, so leave it to the binary.
// Other signals only reach this one and have to be passed on.
process.on("SIGINT", () => {});
for (const signal of ["SIGTERM", "SIGHUP"]) {
  process.on(signal, () => child.kill(signal));
}

child.on("error", (error) => {
  console.error(`mole: could not run ${binary}: ${error.message}`);
  process.exit(1);
});
child.on("exit", (code, signal) => {
  if (signal) {
    process.removeAllListeners(signal);
    process.kill(process.pid, signal);
  } else {
    process.exit(code);
  }
});
