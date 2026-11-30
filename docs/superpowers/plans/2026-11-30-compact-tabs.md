# Compact Tabs Implementation Plan

> **For agentic workers:** Use superpowers:executing-plans for inline implementation and superpowers:verification-before-completion for delivery.

**Goal:** 将用户确认的 24px 单行样式落地至实际 Tab 模式，修复标签焦点与溢出问题并提供更新验证包。

**Architecture:** 保留本地可信 shell 和原生 WebView2 标签，用 keyed DOM 更新替换全量重建；仅在明确用户动作和原生新页激活时交接焦点。

**Tech Stack:** Tauri/WebView2、原生 JavaScript/CSS、Node test runner、jsdom。

**Spec:** `docs/superpowers/specs/2026-11-30-compact-tabs-design.md`。

## Global Constraints

- Tab 高度 24 逻辑像素，无常驻地址行，完整地址可悬浮查看，错误仍可发现。
- 不更改正式产品 identifier、默认新窗口模式、数量上限、Cookie/原生弹窗事务或远程 IPC 权限。
- 保留开发分支，构建只通过手动 workflow；本机缺 MSVC 库，不重复尝试 Rust 链接。

## Review Focus

- 后台标题变化时聚焦按钮保留；关闭聚焦标签后有正确焦点回退。
- 窄窗口活动标签可见，后台更新不擅自滚动；长标题和多标签不撑高栏。
- 错误不能消失在裁剪区；完整地址与远程标题均以文本显示。
- keyboard 操作不被内容焦点抢走，resize 不抢焦点。

### Task 1: Tab 外壳和焦点回归

- [x] 在 `tests/tab-shell.test.mjs` 加入 DOM 焦点保留、移除焦点回退、活动页滚动和地址/错误交互回归；先运行观察原实现失败。
- [x] 更新 `dist/tabs.html`、`tabs.css`、`tabs.js`，使用 keyed DOM、24px 样式、原生提示与同行错误按钮。
- [x] 更新 `src-tauri/src/tab_manager.rs` 高度和动作焦点策略，原生关闭只在原活动页关闭时恢复内容焦点。
- [x] Node 全套测试、profile 校验、JS/Rust 格式检查通过；更新 README、AGENTS 和审查记录。

### Task 2: 原生验证与打包

- [x] Tab 验证 profile 更新到 0.2.1，提交推送开发分支，运行 GitHub Tab 构建及原生探针。
- [x] 本地真实 shell 预览确认高度、悬浮提示、错误按钮、多标签及键盘行为；不操作支付或登录。
- [x] 独立复核变更，核对构建和 SHA256，记录尚未覆盖的边界并整理更新包。

验证结果见 `docs/navigation-mode-verification.md`。本机原始 EXE 已验证首页、24px 布局、新建 Tab 和鼠标切换焦点；最后的关闭子标签检查被用户 Esc 中止，未声称完成全部原生人工验收。
