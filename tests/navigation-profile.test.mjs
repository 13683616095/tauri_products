import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import test from "node:test";

const repository = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const windowDefaults = {
  width: 1440, height: 920, minWidth: 1024, minHeight: 680,
  resizable: true, fullscreen: false, maximized: true
};

function fixture(t, newWindow, defaults = { mode: "external-browser", maxOpenPages: 8 }) {
  const root = mkdtempSync(resolve(tmpdir(), "navigation-profile-"));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  for (const directory of ["scripts", "config", "profiles", "img", ".github/workflows"]) {
    mkdirSync(resolve(root, directory), { recursive: true });
  }
  for (const script of ["prepare-package.mjs", "product-packager.mjs", "navigation-profile.mjs"]) {
    const source = resolve(repository, "scripts", script);
    if (existsSync(source)) copyFileSync(source, resolve(root, "scripts", script));
  }
  writeFileSync(resolve(root, "config/package-defaults.json"), JSON.stringify({ window: windowDefaults, newWindow: defaults }));
  writeFileSync(resolve(root, "img/sample.ico"), Buffer.from([0, 0, 1, 0]));
  const profile = {
    title: "Example", url: "https://example.com/", icon: "../img/sample.ico",
    identifier: "com.example.sample", version: "0.1.0", target: "x64",
    ...(newWindow === undefined ? {} : { newWindow })
  };
  writeFileSync(resolve(root, "profiles/sample.json"), JSON.stringify(profile));
  writeFileSync(resolve(root, ".github/workflows/build-windows-x64.yml"), "options:\n          - profiles/aimanju.json\n");
  return root;
}

function run(root, script, args = []) {
  return spawnSync(process.execPath, [resolve(root, "scripts", script), ...args], {
    cwd: root, encoding: "utf8", env: { ...process.env, PACKAGE_PROFILE: "profiles/sample.json", PACKAGE_ARCH: "x64" }
  });
}

function prepare(root) {
  const moduleUrl = pathToFileURL(resolve(root, "scripts/prepare-package.mjs")).href;
  return spawnSync(process.execPath, ["--input-type=module", "-e", `import { preparePackage } from ${JSON.stringify(moduleUrl)}; console.log(JSON.stringify(preparePackage()));`], {
    cwd: root, encoding: "utf8", env: { ...process.env, PACKAGE_PROFILE: "profiles/sample.json", PACKAGE_ARCH: "x64" }
  });
}

test("old profiles receive the external browser policy without changing the main window", (t) => {
  const root = fixture(t);
  const result = prepare(root);
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(JSON.parse(result.stdout).newWindow, { mode: "external-browser", maxOpenPages: 8 });
  assert.deepEqual(JSON.parse(readFileSync(resolve(root, "src-tauri/.generated/runtime-policy.json"), "utf8")), {
    newWindow: { mode: "external-browser", maxOpenPages: 8 }
  });
  const tauri = JSON.parse(readFileSync(resolve(root, "src-tauri/.generated/tauri.profile.conf.json"), "utf8"));
  assert.equal(Object.hasOwn(tauri, "newWindow"), false);
  assert.deepEqual(tauri.app.windows, [{ label: "main", title: "Example", url: "https://example.com/", ...windowDefaults }]);
});

for (const mode of ["external-browser", "window", "tab"]) {
  for (const maxOpenPages of [1, 32]) {
    test(`prepare and CLI validate accept ${mode} with ${maxOpenPages} new pages`, (t) => {
      const root = fixture(t, { mode, maxOpenPages });
      const prepared = prepare(root);
      assert.equal(prepared.status, 0, prepared.stderr);
      assert.deepEqual(JSON.parse(prepared.stdout).newWindow, { mode, maxOpenPages });
      const validated = run(root, "product-packager.mjs", ["validate", "--profile", "profiles/sample.json"]);
      assert.equal(validated.status, 0, validated.stderr);
    });
  }
}

test("both entry points reject malformed newWindow policies", (t) => {
  const invalid = [
    null, [], false, "tab", 8, { mode: null }, { mode: "popup" }, { mode: 1 },
    { maxOpenPages: 0 }, { maxOpenPages: 33 }, { maxOpenPages: 1.5 },
    { maxOpenPages: "8" }, { maxOpenPages: null }, { maxOpenPages: true },
    { unexpected: true }, { mode: "tab", maxOpenPages: 8, extra: false }
  ];
  for (const newWindow of invalid) {
    const root = fixture(t, newWindow);
    const prepared = prepare(root);
    const validated = run(root, "product-packager.mjs", ["validate", "--profile", "profiles/sample.json"]);
    assert.notEqual(prepared.status, 0, `prepare accepted ${JSON.stringify(newWindow)}`);
    assert.notEqual(validated.status, 0, `validate accepted ${JSON.stringify(newWindow)}`);
    assert.match(prepared.stderr, /newWindow/);
    assert.match(validated.stderr, /newWindow/);
    assert.equal(existsSync(resolve(root, "src-tauri/.generated/runtime-policy.json")), false);
  }
});

test("project defaults supply omitted policy fields", (t) => {
  const root = fixture(t, { maxOpenPages: 3 }, { mode: "window", maxOpenPages: 11 });
  const result = prepare(root);
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(JSON.parse(result.stdout).newWindow, { mode: "window", maxOpenPages: 3 });
});

function add(root, extra = []) {
  return run(root, "product-packager.mjs", [
    "add", "--title", "Created", "--url", "https://created.example.com/", "--icon", "img/sample.ico",
    "--identifier", "com.example.created", "--file", "created.json", ...extra
  ]);
}

test("CLI add writes and validates selected navigation options", (t) => {
  const root = fixture(t);
  const result = add(root, ["--new-window-mode", "tab", "--max-open-pages", "12"]);
  assert.equal(result.status, 0, result.stderr);
  const profile = JSON.parse(readFileSync(resolve(root, "profiles/created.json"), "utf8"));
  assert.deepEqual(profile.newWindow, { mode: "tab", maxOpenPages: 12 });
});

test("CLI add can omit navigation options or supply only one field", (t) => {
  for (const [args, expected] of [
    [[], undefined],
    [["--new-window-mode", "window"], { mode: "window", maxOpenPages: 8 }],
    [["--max-open-pages", "5"], { mode: "external-browser", maxOpenPages: 5 }]
  ]) {
    const root = fixture(t);
    const result = add(root, args);
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(JSON.parse(readFileSync(resolve(root, "profiles/created.json"), "utf8")).newWindow, expected);
  }
});

test("CLI add rejects invalid options before creating a profile", (t) => {
  for (const args of [
    ["--new-window-mode", "popup"], ["--new-window-mode"], ["--max-open-pages"],
    ["--max-open-pages", "0"], ["--max-open-pages", "33"], ["--max-open-pages", "2.5"], ["--max-open-pages", "eight"]
  ]) {
    const root = fixture(t);
    const result = add(root, args);
    assert.notEqual(result.status, 0, `add accepted ${args.join(" ")}`);
    assert.equal(existsSync(resolve(root, "profiles/created.json")), false);
  }
});
