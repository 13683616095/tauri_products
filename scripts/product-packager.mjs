#!/usr/bin/env node

import { copyFileSync, createWriteStream, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { basename, dirname, resolve } from "node:path";
import { pipeline } from "node:stream/promises";
import { Readable } from "node:stream";
import { execFileSync, spawn } from "node:child_process";
import { fileURLToPath } from "node:url";
import { normalizeNewWindow } from "./navigation-profile.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const workflow = "build-windows-x64.yml";

function fail(message) {
  throw new Error(message);
}

function argsOf(argv) {
  const result = {};
  for (let i = 0; i < argv.length; i += 1) {
    const item = argv[i];
    if (!item.startsWith("--")) continue;
    const key = item.slice(2);
    result[key] = argv[i + 1]?.startsWith("--") ? true : (argv[i + 1] ?? true);
    if (result[key] !== true) i += 1;
  }
  return result;
}

function required(value, name) {
  if (!value) fail(`缺少 ${name}`);
  return value;
}

function config(options) {
  const token = options.token || process.env.GITHUB_TOKEN || process.env.GH_TOKEN;
  const repository = options.repo || process.env.GITHUB_REPOSITORY;
  if (!token) fail("请设置 GITHUB_TOKEN 或 GH_TOKEN");
  if (!repository || !/^[^/]+\/[^/]+$/.test(repository)) {
    fail("请设置 GITHUB_REPOSITORY，格式为 owner/repository");
  }
  return { token, repository };
}

async function github(path, options, init = {}) {
  const { token, repository } = config(options);
  const response = await fetch(`https://api.github.com/repos/${repository}${path}`, {
    ...init,
    headers: {
      Accept: "application/vnd.github+json",
      Authorization: `Bearer ${token}`,
      "X-GitHub-Api-Version": "2022-11-28",
      ...(init.headers ?? {})
    }
  });
  if (!response.ok) {
    const body = await response.text();
    fail(`GitHub API ${response.status}: ${body.slice(0, 500)}`);
  }
  return response;
}

function profileFiles() {
  const directory = resolve(root, "profiles");
  if (!existsSync(directory)) return [];
  return readdirSync(directory)
    .filter((name) => name.toLowerCase().endsWith(".json"))
    .sort()
    .map((name) => `profiles/${name}`);
}

function parseJsonProfile(file) {
  const path = resolve(root, file);
  if (!existsSync(path)) fail(`找不到 profile：${file}`);
  try {
    return { path, data: JSON.parse(readFileSync(path, "utf8")) };
  } catch {
    fail(`profile 不是有效 JSON：${file}`);
  }
}

function validateProfile(file) {
  const { data } = parseJsonProfile(file);
  if (!data || typeof data !== "object" || Array.isArray(data)) fail(`profile 必须是对象：${file}`);
  if (typeof data.title !== "string" || !data.title.trim() || data.title.length > 80) fail(`title 无效：${file}`);
  let url;
  try { url = new URL(data.url); } catch { fail(`url 无效：${file}`); }
  if (url.protocol !== "https:") fail(`url 必须使用 HTTPS：${file}`);
  const icon = resolve(dirname(resolve(root, file)), data.icon);
  if (!existsSync(icon) || ![".png", ".ico"].includes(icon.slice(icon.lastIndexOf(".")).toLowerCase())) fail(`icon 不存在或格式无效：${file}`);
  if (typeof data.identifier !== "string" || !/^[a-z][a-z0-9-]*(?:\.[a-z0-9-]+)+$/.test(data.identifier)) fail(`identifier 无效：${file}`);
  return { ...data, newWindow: normalizeNewWindow(data.newWindow) };
}

async function list(options) {
  const files = profileFiles().map((file) => {
    const data = validateProfile(file);
    return { file, title: data.title, url: data.url, version: data.version ?? "0.1.0" };
  });
  console.log(JSON.stringify(files, null, 2));
}

async function validate(options) {
  const files = options.profile ? [options.profile] : profileFiles();
  files.forEach((file) => validateProfile(file));
  console.log(JSON.stringify({ valid: true, profiles: files }, null, 2));
}

function slug(value) {
  return value.toLowerCase().trim().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "");
}

function addWorkflowOption(file) {
  const workflowPath = resolve(root, ".github", "workflows", workflow);
  let content = readFileSync(workflowPath, "utf8");
  if (content.split(/\r?\n/).some((line) => line.trim() === `- ${file}`)) return;
  const marker = "          - profiles/aimanju.json";
  if (!content.includes(marker)) fail("无法定位 workflow 的 profile.options，请手动添加 profile");
  content = content.replace(marker, `${marker}\n          - ${file}`);
  writeFileSync(workflowPath, content, "utf8");
}

function addGitlabOption(file) {
  const pipelinePath = resolve(root, ".gitlab-ci.yml");
  if (!existsSync(pipelinePath)) return;
  let content = readFileSync(pipelinePath, "utf8");
  const entry = `      - "${file}"`;
  if (content.split(/\r?\n/).some((line) => line.trim() === `- "${file}"`)) return;
  const marker = '      - "profiles/aimanju.json"';
  if (!content.includes(marker)) fail("无法定位 .gitlab-ci.yml 的 PACKAGE_PROFILE.options，请手动添加 profile");
  content = content.replace(marker, `${marker}\n${entry}`);
  writeFileSync(pipelinePath, content, "utf8");
}

async function add(options) {
  const title = required(options.title, "--title");
  const url = required(options.url, "--url");
  const iconSource = required(options.icon, "--icon");
  const identifier = required(options.identifier, "--identifier");
  const hasNavigationOptions = options["new-window-mode"] !== undefined || options["max-open-pages"] !== undefined;
  let newWindow;
  if (hasNavigationOptions) {
    if (options["max-open-pages"] !== undefined && typeof options["max-open-pages"] !== "string") {
      fail("newWindow.maxOpenPages 需要 --max-open-pages 的整数参数");
    }
    newWindow = normalizeNewWindow({
      ...(options["new-window-mode"] !== undefined ? { mode: options["new-window-mode"] } : {}),
      ...(options["max-open-pages"] !== undefined ? { maxOpenPages: Number(options["max-open-pages"]) } : {})
    });
  }
  const fileName = options.file || `${slug(title)}.json`;
  const profile = `profiles/${fileName}`;
  const destination = resolve(root, "img", basename(iconSource));
  mkdirSync(resolve(root, "img"), { recursive: true });
  if (!existsSync(resolve(root, iconSource)) && !existsSync(iconSource)) fail(`找不到图标：${iconSource}`);
  const source = existsSync(resolve(root, iconSource)) ? resolve(root, iconSource) : resolve(iconSource);
  if (source !== destination) copyFileSync(source, destination);
  const icon = `../img/${basename(iconSource)}`;
  writeFileSync(resolve(root, profile), `${JSON.stringify({
    "$schema": "../schemas/package-profile.schema.json", title, url, icon, identifier,
    version: options.version || "0.1.0", target: options.arch || "x64",
    ...(options.window ? { window: JSON.parse(options.window) } : {}),
    ...(newWindow ? { newWindow } : {})
  }, null, 2)}\n`, "utf8");
  addWorkflowOption(profile);
  addGitlabOption(profile);
  validateProfile(profile);
  if (options.push) {
    execFileSync("git", ["add", profile, `img/${basename(iconSource)}`, ".github/workflows/build-windows-x64.yml", ".gitlab-ci.yml"], { cwd: root, stdio: "inherit" });
    execFileSync("git", ["commit", "-m", `feat: add ${title} packaging profile`], { cwd: root, stdio: "inherit" });
    execFileSync("git", ["push", "origin", "main"], { cwd: root, stdio: "inherit" });
  }
  console.log(JSON.stringify({ created: true, profile, icon: `img/${basename(iconSource)}`, pushed: Boolean(options.push) }, null, 2));
}

async function build(options) {
  const profile = required(options.profile, "--profile");
  const architecture = options.arch || "x64";
  if (!["x64", "x86"].includes(architecture)) fail("--arch 只能是 x64 或 x86");
  validateProfile(profile);
  if (options.mode === "local") return buildLocal({ ...options, profile, architecture });
  if (options.mode === "gitlab") return buildGitlab({ ...options, profile, architecture });
  return buildGithub({ ...options, profile, architecture });
}

function runLocalBuild(profile, architecture) {
  return new Promise((resolvePromise, reject) => {
    const command = process.platform === "win32" ? "npm.cmd" : "npm";
    const child = spawn(command, ["run", "build"], {
      cwd: root,
      env: { ...process.env, PACKAGE_PROFILE: profile, PACKAGE_ARCH: architecture },
      stdio: "inherit"
    });
    child.on("error", reject);
    child.on("close", (code) => code === 0 ? resolvePromise() : reject(new Error(`本地构建失败，退出码：${code}`)));
  });
}

async function buildLocal({ profile, architecture }) {
  if (!["win32", "linux"].includes(process.platform)) {
    fail("本地 Windows 构建仅支持 Windows 原生构建或 Linux cargo-xwin 交叉编译");
  }
  validateProfile(profile);
  const diagnosis = collectDoctor(architecture);
  if (!diagnosis.localBuildReady) {
    fail(`本地构建环境不完整，缺少：${diagnosis.missing.join(", ")}。请先执行 npm run doctor`);
  }
  await runLocalBuild(profile, architecture);
  const rustTarget = architecture === "x86" ? "i686-pc-windows-msvc" : "x86_64-pc-windows-msvc";
  const output = resolve(root, "src-tauri", "target", rustTarget, "release", "bundle", "nsis");
  const installers = existsSync(output)
    ? readdirSync(output).filter((name) => name.toLowerCase().endsWith(".exe")).map((name) => resolve(output, name))
    : [];
  if (installers.length === 0) fail(`构建命令已结束，但未在预期目录找到 NSIS 安装包：${output}`);
  console.log(JSON.stringify({
    built: true,
    mode: process.platform === "linux" ? "linux-cross" : "windows-native",
    profile,
    architecture,
    output,
    installers
  }, null, 2));
}

async function buildGithub({ profile, architecture, ...options }) {
  const response = await github(`/actions/workflows/${workflow}/dispatches`, options, {
    method: "POST",
    body: JSON.stringify({ ref: options.ref || "main", inputs: { profile, architecture } }),
    headers: { "Content-Type": "application/json" }
  });
  console.log(JSON.stringify({ started: true, mode: "github", profile, architecture, ref: options.ref || "main", status: response.status }, null, 2));
}

function gitlabConfig(options) {
  const host = options["gitlab-host"] || process.env.GITLAB_HOST || "wisgit.qihoo.net";
  const token = options["gitlab-token"] || process.env.GITLAB_TOKEN;
  const project = options["gitlab-project"] || process.env.GITLAB_PROJECT;
  if (!token) fail("请设置 GITLAB_TOKEN");
  if (!project || typeof project !== "string") fail("请设置 GITLAB_PROJECT（项目路径或数字 ID）");
  return { host, token, project: encodeURIComponent(project) };
}

async function gitlab(path, options, init = {}) {
  const { host, token, project } = gitlabConfig(options);
  const response = await fetch(`https://${host}/api/v4/projects/${project}${path}`, {
    ...init,
    headers: { "PRIVATE-TOKEN": token, ...(init.headers ?? {}) }
  });
  if (!response.ok) {
    const body = await response.text();
    fail(`GitLab API ${response.status}: ${body.slice(0, 500)}`);
  }
  return response;
}

async function buildGitlab({ profile, architecture, ...options }) {
  const form = new URLSearchParams();
  form.set("ref", options.ref || "main");
  form.set("variables[0][key]", "PACKAGE_PROFILE");
  form.set("variables[0][value]", profile);
  form.set("variables[1][key]", "PACKAGE_ARCH");
  form.set("variables[1][value]", architecture);
  const response = await gitlab("/pipeline", options, {
    method: "POST",
    body: form,
    headers: { "Content-Type": "application/x-www-form-urlencoded" }
  });
  const data = await response.json();
  console.log(JSON.stringify({
    started: true, mode: "gitlab", profile, architecture,
    ref: options.ref || "main", pipeline: data.id, url: data.web_url
  }, null, 2));
}

async function gitlabPipelines(options) {
  const response = await gitlab(`/pipelines?per_page=${options.limit || 10}`, options);
  const data = await response.json();
  console.log(JSON.stringify(data.map((item) => ({
    id: item.id, status: item.status, ref: item.ref, commit: item.sha,
    source: item.source, url: item.web_url, createdAt: item.created_at
  })), null, 2));
}

async function gitlabStatus(options) {
  const id = required(options.run || options.pipeline, "--run");
  const response = await gitlab(`/pipelines/${id}`, options);
  const data = await response.json();
  console.log(JSON.stringify({ id: data.id, status: data.status, ref: data.ref, commit: data.sha, url: data.web_url }, null, 2));
}

async function gitlabDownload(options) {
  const id = required(options.run || options.pipeline, "--run");
  const jobsResponse = await gitlab(`/pipelines/${id}/jobs`, options);
  const jobs = await jobsResponse.json();
  const withArtifacts = jobs.filter((job) => job.artifacts?.some((item) => item.file_type === "archive"));
  if (withArtifacts.length === 0) fail("该流水线没有可下载的产物");
  const job = options.name
    ? withArtifacts.find((item) => (item.artifacts_file?.filename ?? "").includes(options.name))
    : withArtifacts[0];
  if (!job) fail("没有匹配的产物");
  const output = resolve(root, options.out || `artifacts-${job.id}.zip`);
  mkdirSync(dirname(output), { recursive: true });
  const fileResponse = await gitlab(`/jobs/${job.id}/artifacts`, options);
  await pipeline(Readable.fromWeb(fileResponse.body), createWriteStream(output));
  console.log(JSON.stringify({ pipeline: id, job: job.id, status: job.status, path: output }, null, 2));
}

function findTool(tool) {
  try {
    return execFileSync(process.platform === "win32" ? "where.exe" : "which", [tool], { encoding: "utf8" }).trim();
  } catch {
    return null;
  }
}

function installedRustTargets() {
  try {
    return execFileSync("rustup", ["target", "list", "--installed"], { encoding: "utf8" })
      .trim().split(/\r?\n/).filter(Boolean);
  } catch {
    return [];
  }
}

function collectDoctor(architecture = "x64") {
  const commonTools = ["node", "npm", "rustc", "rustup", "cargo"];
  const platformTools = process.platform === "linux"
    ? ["cargo-xwin", "clang", "llvm-rc", "makensis"]
    : [];
  const tools = [...commonTools, ...platformTools];
  const result = {};
  for (const tool of tools) {
    result[tool] = findTool(tool);
  }
  if (process.platform === "linux") {
    result.lld = findTool("lld-link") || findTool("ld.lld") || findTool("lld");
  }
  result.rustTargets = result.rustup ? installedRustTargets() : [];
  result.requiredRustTarget = architecture === "x86" ? "i686-pc-windows-msvc" : "x86_64-pc-windows-msvc";
  result.platform = process.platform;
  result.buildMode = process.platform === "linux" ? "linux-cross" : process.platform === "win32" ? "windows-native" : "unsupported";
  const requiredTools = process.platform === "linux"
    ? [...tools, "lld"]
    : process.platform === "win32"
      ? commonTools
      : [];
  result.missing = requiredTools.filter((tool) => !result[tool]);
  if (!result.rustTargets.includes(result.requiredRustTarget)) {
    result.missing.push(`rust-target:${result.requiredRustTarget}`);
  }
  result.localBuildReady = requiredTools.length > 0 && result.missing.length === 0;
  result.localWindowsBuildReady = result.localBuildReady;
  return result;
}

async function doctor() {
  const result = collectDoctor();
  console.log(JSON.stringify(result, null, 2));
}

async function runs(options) {
  const response = await github(`/actions/workflows/${workflow}/runs?per_page=${options.limit || 10}`, options);
  const data = await response.json();
  console.log(JSON.stringify(data.workflow_runs.map((run) => ({
    id: run.id, status: run.status, conclusion: run.conclusion, event: run.event,
    branch: run.head_branch, commit: run.head_sha, url: run.html_url, createdAt: run.created_at
  })), null, 2));
}

async function status(options) {
  const response = await github(`/actions/runs/${required(options.run, "--run")}`, options);
  const run = await response.json();
  console.log(JSON.stringify({ id: run.id, status: run.status, conclusion: run.conclusion, url: run.html_url }, null, 2));
}

async function download(options) {
  const response = await github(`/actions/runs/${required(options.run, "--run")}/artifacts`, options);
  const data = await response.json();
  const artifact = options.name
    ? data.artifacts.find((item) => item.name === options.name)
    : data.artifacts[0];
  if (!artifact) fail("该运行没有可下载的 Artifact");
  const output = resolve(root, options.out || `${artifact.name}.zip`);
  mkdirSync(dirname(output), { recursive: true });
  const fileResponse = await github(`/actions/artifacts/${artifact.id}/zip`, options);
  await pipeline(Readable.fromWeb(fileResponse.body), createWriteStream(output));
  console.log(JSON.stringify({ id: artifact.id, name: artifact.name, size: artifact.size_in_bytes, path: output }, null, 2));
}

function help() {
  console.log(`用法：
  node scripts/product-packager.mjs list [--repo owner/name]
  node scripts/product-packager.mjs validate [--profile profiles/libtv.json]
  node scripts/product-packager.mjs add --title NAME --url HTTPS_URL --icon IMAGE --identifier REVERSE_DOMAIN [--new-window-mode external-browser|window|tab] [--max-open-pages 1..32] [--push]
  node scripts/product-packager.mjs doctor
  node scripts/product-packager.mjs build --profile profiles/libtv.json [--arch x64] [--mode local|github|gitlab] [--ref main]
  node scripts/product-packager.mjs build-local --profile profiles/libtv.json [--arch x64]
  node scripts/product-packager.mjs build-github --profile profiles/libtv.json [--arch x64] [--ref main]
  node scripts/product-packager.mjs build-gitlab --profile profiles/libtv.json [--arch x64] [--ref main]
  node scripts/product-packager.mjs pipelines [--limit 10]
  node scripts/product-packager.mjs pipeline-status --run PIPELINE_ID
  node scripts/product-packager.mjs download-gitlab --run PIPELINE_ID [--out FILE]
  node scripts/product-packager.mjs runs [--limit 10]
  node scripts/product-packager.mjs status --run RUN_ID
  node scripts/product-packager.mjs download --run RUN_ID [--name ARTIFACT] [--out FILE]

环境变量：
  GitHub：GITHUB_TOKEN、GITHUB_REPOSITORY=owner/name
  GitLab：GITLAB_TOKEN、GITLAB_PROJECT=group/project 或数字 ID、GITLAB_HOST（默认 wisgit.qihoo.net）
  构建通道可用 --mode local|github|gitlab 选择；GitHub 仍负责测试与 WebView2 冒烟。`);
}

const command = process.argv[2];
const options = argsOf(process.argv.slice(3));
try {
  if (command === "list") await list(options);
  else if (command === "validate") await validate(options);
  else if (command === "add") await add(options);
  else if (command === "doctor") await doctor();
  else if (command === "build" || command === "build-local" || command === "build-github") {
    await build({ ...options, mode: command === "build" ? (options.mode || "local") : command.slice(6) });
  }
  else if (command === "build-gitlab") await build({ ...options, mode: "gitlab" });
  else if (command === "pipelines") await gitlabPipelines(options);
  else if (command === "pipeline-status") await gitlabStatus(options);
  else if (command === "download-gitlab") await gitlabDownload(options);
  else if (command === "runs") await runs(options);
  else if (command === "status") await status(options);
  else if (command === "download") await download(options);
  else help();
} catch (error) {
  console.error(`错误：${error.message}`);
  process.exitCode = 1;
}
