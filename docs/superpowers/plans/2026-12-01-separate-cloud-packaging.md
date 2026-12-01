# Separate Cloud Packaging Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** GitHub 和 WisGit 项目各自仅维护对应云端构建通道，保留三模式和 24px Tab。

**Architecture:** 从 `612cb1a` 使用两个独立目录。各自移除另一平台的工作流及 CLI/API，沿用本地构建能力。

**Tech Stack:** Node.js、GitHub Actions、GitLab CI、PowerShell、Tauri。

**Spec:** `docs/superpowers/specs/2026-12-01-separate-cloud-packaging-design.md`

## Global Constraints

- 客户端运行时代码、profile 和图标不变；不修改 main、不改写历史、不触发真实打包。
- `build` 默认 local；GitHub 只允许 local/github，WisGit 只允许 local/gitlab。
- 不支持的命令、模式明确失败，测试不得访问真实云端 API。

## Review Focus

- 错拼 mode 不能落入默认云端通道：CLI 拒绝测试。
- 新增产品不能要求另一平台配置：隔离 fixture 的 add 测试。
- HTTP API 不能保留另一平台入口：真实本地 HTTP 请求测试。
- 云端分支选择不能丢失：模拟 fetch 检查 ref 和 profile。
- 未合入 main 的功能不能丢失：比较两个项目与 `612cb1a` 的共同运行时代码和 profile。

### Task 1: GitHub 项目

**Files:** `scripts/product-packager.mjs`, `scripts/agent-api.mjs`, `.github/workflows/`, `.gitlab-ci.yml`, `scripts/ci/makensis-fallback.ps1`, `tests/packaging-channel.test.mjs`, `README.md`, `AGENTS.md`。

**Interfaces:** CLI `build-github` / `--mode github`；HTTP `/build/github` 和现有 runs/status/download。

- [ ] 写路由拒绝、模拟 GitHub dispatch、新增产品单平台登记和 HTTP 路由测试；运行并确认拆分前失败。
- [ ] 移除 GitLab 流水线和实现，保留原 GitHub 构建和独立 smoke；严格校验 mode/command。
- [ ] 同步本项目 README、AGENTS；完整 Node 测试和 profile 校验通过后提交。

### Task 2: WisGit 项目

**Files:** 独立目录中的 `scripts/product-packager.mjs`, `scripts/agent-api.mjs`, `package.json`, `.github/workflows/`, `tests/navigation-profile.test.mjs`, `tests/packaging-channel.test.mjs`, `README.md`, `AGENTS.md`, `docs/navigation-mode-verification.md`。

**Interfaces:** CLI `build-gitlab`, pipelines/status/download 及通用 runs/status/download 别名；HTTP `/build/gitlab`, `/pipelines` 及通用 runs 接口。

- [ ] 写对应路由、模拟 WisGit dispatch、新增产品和 HTTP 测试；运行并确认拆分前失败。
- [ ] 移除 GitHub 流程和实现，将新增产品登记、提交文件及 API 指向 WisGit。
- [ ] 更新默认远程 ref 为 `codex/three-navigation-modes`，避免选择尚无流水线的 main；同步文档和 npm 入口。
- [ ] 完整 Node 测试、profile 校验、diff 检查及共用文件一致性检查通过后提交。

### Task 3: 交付

- [ ] 独立审查两个项目的差异及测试，处理重要问题。
- [ ] 推送两个项目各自的 `codex/three-navigation-modes` 分支，读取远程 SHA 验证。
- [ ] 报告两个目录、分支、提交、测试结果和未重新云端出包的边界。
