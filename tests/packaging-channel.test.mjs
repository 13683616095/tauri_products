import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { once } from "node:events";
import { createServer } from "node:net";
import test from "node:test";

const repository = resolve(dirname(fileURLToPath(import.meta.url)), "..");

function fixture(t, cleanup = true) {
  const root = mkdtempSync(resolve(tmpdir(), "github-packaging-"));
  if (cleanup) t.after(() => rmSync(root, { recursive: true, force: true }));
  for (const dir of ["scripts", "config", "profiles", "img", ".github/workflows"]) mkdirSync(resolve(root, dir), { recursive: true });
  for (const name of ["product-packager.mjs", "navigation-profile.mjs", "agent-api.mjs"]) copyFileSync(resolve(repository, "scripts", name), resolve(root, "scripts", name));
  copyFileSync(resolve(repository, "config/package-defaults.json"), resolve(root, "config/package-defaults.json"));
  writeFileSync(resolve(root, "profiles/sample.json"), JSON.stringify({ title: "Sample", url: "https://example.com", icon: "../img/sample.ico", identifier: "com.example.sample" }));
  writeFileSync(resolve(root, "img/sample.ico"), Buffer.from([0, 0, 1, 0]));
  writeFileSync(resolve(root, ".github/workflows/build-windows-x64.yml"), "options:\n          - profiles/aimanju.json\n");
  const capture = resolve(root, "request.json");
  const mock = resolve(root, "mock.mjs");
  writeFileSync(mock, `import {writeFileSync} from 'node:fs'; globalThis.fetch = async (url, init) => { writeFileSync(${JSON.stringify(capture)}, JSON.stringify({url, ...init})); return new Response(null, {status: 204}); };`);
  const env = { ...process.env, GITHUB_TOKEN: "test-token", GITHUB_REPOSITORY: "test/repository", GITLAB_TOKEN: "test-token", GITLAB_PROJECT: "test/project" };
  return { root, capture, env, preload: ["--import", pathToFileURL(mock).href] };
}

function run(f, args) {
  return spawnSync(process.execPath, [...f.preload, resolve(f.root, "scripts/product-packager.mjs"), ...args], { cwd: f.root, encoding: "utf8", env: f.env });
}

test("GitHub CLI rejects other cloud modes and commands without making a request", (t) => {
  const f = fixture(t);
  for (const args of [
    ["build", "--mode", "gitlab", "--profile", "profiles/sample.json"],
    ["build", "--mode", "typo", "--profile", "profiles/sample.json"],
    ["build-gitlab", "--profile", "profiles/sample.json"],
    ["pipelines"], ["pipeline-status", "--run", "1"], ["download-gitlab", "--run", "1"]
  ]) {
    const result = run(f, args);
    assert.notEqual(result.status, 0, `accepted ${args.join(" ")}`);
    assert.match(result.stderr, /仅支持|不支持|未知命令/);
    assert.equal(existsSync(f.capture), false, "unsupported command contacted a cloud API");
  }
});

test("GitHub build commands dispatch the selected remote ref and product", (t) => {
  const f = fixture(t);
  for (const args of [["build-github"], ["build", "--mode", "github"]]) {
    const result = run(f, [...args, "--profile", "profiles/sample.json", "--arch", "x86", "--ref", "codex/three-navigation-modes"]);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(JSON.parse(result.stdout).mode, "github");
    const request = JSON.parse(readFileSync(f.capture));
    assert.equal(request.url, "https://api.github.com/repos/test/repository/actions/workflows/build-windows-x64.yml/dispatches");
    assert.deepEqual(JSON.parse(request.body), { ref: "codex/three-navigation-modes", inputs: { profile: "profiles/sample.json", architecture: "x86" } });
  }
});

test("GitHub product add registers only its workflow and keeps navigation policy", (t) => {
  const f = fixture(t);
  const result = run(f, ["add", "--title", "Created", "--url", "https://example.com", "--icon", "img/sample.ico", "--identifier", "com.example.created", "--file", "created.json", "--new-window-mode", "tab"]);
  assert.equal(result.status, 0, result.stderr);
  assert.match(readFileSync(resolve(f.root, ".github/workflows/build-windows-x64.yml"), "utf8"), /profiles\/created.json/);
  assert.equal(existsSync(resolve(f.root, ".gitlab-ci.yml")), false);
  assert.deepEqual(JSON.parse(readFileSync(resolve(f.root, "profiles/created.json"))).newWindow, { mode: "tab", maxOpenPages: 8 });
});

test("GitHub help and tracked workflows expose only the GitHub cloud channel", (t) => {
  const f = fixture(t);
  const result = run(f, ["help"]);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /build-github/);
  assert.doesNotMatch(result.stdout, /gitlab|wisgit/i);
  assert.equal(existsSync(resolve(repository, ".gitlab-ci.yml")), false);
  assert.equal(existsSync(resolve(repository, "scripts/ci/makensis-fallback.ps1")), false);
});

async function freePort() {
  const server = createServer();
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  const port = server.address().port;
  await new Promise((resolvePromise) => server.close(resolvePromise));
  return port;
}

test("GitHub HTTP API dispatches GitHub and rejects the other channel", { timeout: 15000 }, async (t) => {
  const f = fixture(t, false);
  const port = await freePort();
  const child = spawn(process.execPath, [...f.preload, resolve(f.root, "scripts/agent-api.mjs")], { cwd: f.root, env: { ...f.env, PACKAGER_PORT: String(port), NODE_OPTIONS: `--import=${pathToFileURL(resolve(f.root, "mock.mjs")).href}` }, stdio: ["ignore", "pipe", "pipe"] });
  t.after(async () => {
    if (child.exitCode === null) { const exited = once(child, "exit"); child.kill(); await exited; }
    rmSync(f.root, { recursive: true, force: true });
  });
  await once(child.stdout, "data");
  const base = `http://127.0.0.1:${port}`;
  const response = await fetch(`${base}/build/github?profile=profiles/sample.json&ref=codex/three-navigation-modes`, { method: "POST" });
  assert.equal(response.status, 200, await response.text());
  const rejected = await fetch(`${base}/build?mode=gitlab&profile=profiles/sample.json`, { method: "POST" });
  assert.equal(rejected.status, 500);
  assert.match((await rejected.json()).error, /仅支持|不支持/);
  assert.equal((await fetch(`${base}/build/gitlab`, { method: "POST" })).status, 404);
});
