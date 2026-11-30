# Three Navigation Modes Implementation Plan

> **For agentic workers:** Use superpowers:subagent-driven-development for scoped tasks and superpowers:verification-before-completion for delivery.

**Goal:** 为通用微端提供 external-browser/window/tab 三种按产品选择的新窗口模式，并交付三份 AIMIX x64 验证安装包。

**Architecture:** 保持普通导航不变；新窗口由 Rust 统一路由。配置通过 profile → 统一校验/defaults → `.generated/runtime-policy.json` 编译进客户端。Tab 使用可信本地标签外壳和独立 WebView，原始弹窗请求必须保持原生 opener/POST 语义，不使用 iframe、不注入远程页标签栏。

**Spec:** 本会话 2026-11-30 用户确认的三模式方案；`docs/new-window-strategies.md` 为前置风险分析。

## Global Constraints

- 缺省 `newWindow.mode = external-browser`，模式值仅 external-browser/window/tab。
- `newWindow.maxOpenPages` 默认 8、范围 1..32，表示主页面之外可新建的页面上限。
- HTTP/HTTPS 允许，内置窗口/Tab 额外允许受控 about:blank 供原生弹窗接入；其他协议拒绝。
- 外部网页不获得管理其他页面的 IPC 权限；只有本地标签外壳可调用标签管理命令。
- 正式 AIMIX profile、URL、图标、identifier 不变；三个测试 profile 使用独立名称和 identifier，version=0.2.0、target=x64。
- 不新增 push 自动构建；工作在 codex/three-navigation-modes，不合并 main。
- 本机缺少 msvcrt.lib，Rust 编译/测试使用 GitHub Windows Runner；保留本地构建通道。

## Review Focus

- 旧 profile 默认行为不变；非法配置必须报错。
- 新窗口的 POST、opener、about:blank 后写入及关闭必须用原生连接验证。
- Tab 切换不重新导航，不丢失网页状态；标签标题以文本显示，不渲染远程 HTML。
- 关闭/反复创建、数量上限和锁顺序不会泄漏、死锁或造成主窗口退出。
- 三份产物正确模式、profile、版本与校验值，且可并排安装。

### Task 1: 配置归一化与测试

**Files:** `schemas/package-profile.schema.json`、`config/package-defaults.json`、`scripts/navigation-profile.mjs`、`scripts/prepare-package.mjs`、`scripts/product-packager.mjs`、`tests/navigation-profile.test.mjs`。

- [x] 先写并运行缺省/三模式/上限/非法值/非法字段测试，确认红灯。
- [x] 共用归一化，CLI add 支持 `--new-window-mode` 与 `--max-open-pages`；prepare 输出 runtime-policy.json 并返回 newWindow。
- [x] 跑 Node 测试、profile 校验和 diff 检查；提交本任务文件。

### Task 2: 原生运行时与标签外壳

**Files:** `src-tauri/src/main.rs`、新增模式配置/窗口工厂/标签管理模块、`dist/`、`src-tauri/Cargo.toml`/lock/build.rs/capabilities。

- [x] 技术验证选择可靠原生 Tab 接入方案，记录局限；实现三模式路由、上限、关闭、导航和可读错误。
- [x] 本地标签外壳不向远程网页开放管理 IPC；原页面保持常驻，不用 URL 切换模拟 Tab。
- [x] 添加模式协议、计数和标签管理的有意义测试。
- [x] GitHub Rust 测试、构建验证，修复失败。

### Task 3: 测试产品与交付

**Files:** 三个验证 profile、workflow、README、`docs/navigation-mode-verification.md`。

- [x] profiles/aimix-browser-test.json：AIMIX智剪-浏览器验证版，pro.aimix.verify.browser。
- [x] profiles/aimix-window-test.json：AIMIX智剪-新窗口验证版，pro.aimix.verify.window。
- [x] profiles/aimix-tab-test.json：AIMIX智剪-Tab验证版，pro.aimix.verify.tab。
- [x] 三者 URL 均为 https://web.aimix.pro/?source=360，icon 均 ../img/aimix.png，version=0.2.0、target=x64。
- [x] workflow 注册三个profile并运行Node/Rust测试；推送功能分支后触发三次手动构建。
- [x] 下载三份NSIS和app产物，验证SHA256；前序构建已实测窗口/Tab，自动探针通过。最终本机完整UI复验因用户Esc停止，详见验证记录。
- [x] 整理下载链接、验证结果和未验证的支付/第三方边界；不声称仅凭普通链接测试即可保证支付兼容。
