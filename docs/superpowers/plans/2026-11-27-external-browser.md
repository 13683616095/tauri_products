# 系统默认浏览器 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 修复 AIMIX 产品说明点击无反应，交付系统默认浏览器模式的 x64 安装包。

**Architecture:** 按原 profile 创建 WebView，注册原生新窗口处理器。HTTP/HTTPS 地址交给系统默认浏览器，取消 WebView 内弹窗；普通导航维持原行为。

**Tech Stack:** Tauri 2.11、Rust、open、GitHub Actions Windows Runner。

**Spec:** `docs/new-window-strategies.md`

## Global Constraints

- 保留 `pro.aimix.desktop`、`https://web.aimix.pro/?source=360` 及窗口配置；AIMIX 版本改为 `0.1.1`。
- 不开放远程网页 IPC、不拼接浏览器命令行、不启用 push 自动打包。
- 只允许 HTTP/HTTPS；明确不支持 about:blank 后写入和自定义支付协议。
- 现有安装包不自动获得新行为；其他产品后续重打采用公共实现。

## Review Focus

- 外部协议不能启动程序。
- URL 查询参数和片段原样传递。
- 窗口不能重复创建，profile 窗口设置必须保留。
- 浏览器启动失败要返回并记录错误。
- 内部导航不应被全部外置，`window.open` 不能同时创建空白微端窗口。

### Task 1: 原生新窗口路由及测试

**Files:** `src-tauri/src/main.rs`、`src-tauri/src/external_navigation.rs`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、workflow。

**Interfaces:** `open_requested_url(&tauri::Url, impl FnOnce(&str) -> std::io::Result<()>) -> std::io::Result<bool>`；使用 Tauri 已解析 URL。

- [ ] 记录旧包“产品说明无反应”的 UI 复现（已完成），先写协议、参数保留和启动失败的 Rust 测试。
- [ ] 最小实现 HTTP/HTTPS 路由和 `on_new_window`，保留配置并避免重复创建。
- [ ] CI 用已锁定依赖运行完整 Rust 测试、构建；检查 profile 和 `git diff --check`。

### Task 2: 产品版本、文档和交付

**Files:** `profiles/aimix.json`、`README.md`、`docs/new-window-strategies.md`。

**Interfaces:** workflow profile 仍为 `profiles/aimix.json`，安装包版本 `0.1.1`。

- [ ] 同步版本与操作说明，写清另两种改造方案及适用边界。
- [ ] 审阅差异后推送功能分支并手动触发构建，下载并验证 SHA256。
- [ ] 运行新版验证产品说明能打开浏览器，普通导航留在微端。完成后将已验证修改合入 main 并提供产物和方案文档。
