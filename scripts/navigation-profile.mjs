import { readFileSync } from "node:fs";

function fail(message) {
  throw new Error(`newWindow ${message}`);
}

function checkObject(value) {
  if (!value || typeof value !== "object" || Array.isArray(value)) fail("必须是对象");
  for (const field of Object.keys(value)) {
    if (!["mode", "maxOpenPages"].includes(field)) fail(`包含未知字段：${field}`);
  }
}

function checkPolicy(policy) {
  if (!["external-browser", "window", "tab"].includes(policy.mode)) {
    fail("mode 仅支持 external-browser、window 或 tab");
  }
  if (!Number.isInteger(policy.maxOpenPages) || policy.maxOpenPages < 1 || policy.maxOpenPages > 32) {
    fail("maxOpenPages 必须是 1–32 的整数");
  }
}

function loadDefaults() {
  return JSON.parse(readFileSync(new URL("../config/package-defaults.json", import.meta.url), "utf8")).newWindow;
}

export function normalizeNewWindow(value, defaults = loadDefaults()) {
  checkObject(defaults);
  checkPolicy(defaults);
  if (value !== undefined) checkObject(value);
  const policy = { ...defaults, ...value };
  checkPolicy(policy);
  return policy;
}
