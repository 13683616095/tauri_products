# 网站新窗口的处理方案

> 本文保留最初的方案分析，下面的“本次/后续”描述对应当时 AIMIX 0.1.1。2026-11-30 开发分支已实现三模式配置、独立窗口和原生 Tab；当前配置、产物及验收入口见 [三种模式验证说明](navigation-mode-verification.md)。`source=360` 下当前“产品说明”使用网站自己的页内预览，因此请按验证说明中的首页链接右键菜单比较三种模式。

## 本次交付：系统默认浏览器（AIMIX 0.1.1）

背景：AIMIX 的“帮助 → 产品说明”通过 `window.open(飞书文档地址, "_blank")` 打开文档。旧包没有注册新窗口处理器，Windows WebView2 会拦截请求。

选定行为：网站在原页面内导航时仍留在微端；直接请求打开 HTTP/HTTPS 新窗口时，通过操作系统的默认浏览器打开，并取消 WebView 内的新窗口。所有 profile 以后重新打包都会采用这个行为，已有安装包不会自动改变。

实现位置：

- `src-tauri/src/main.rs`：关闭配置窗口的自动创建，再用 `WebviewWindowBuilder::from_config` 按原配置创建窗口并注册 `on_new_window`。保留 profile 的 URL、标题、尺寸、最大化等配置。
- `src-tauri/src/external_navigation.rs`：只允许 HTTP/HTTPS，将完整 URL（包括查询参数和片段）交给浏览器启动器。拒绝文件、脚本、本地程序等其他协议。
- `src-tauri/Cargo.toml`：使用 `open` 库的 `shellexecute-on-windows` 功能；不通过拼接命令行启动浏览器，不开放远程网页的 Tauri IPC 权限。
- `profiles/aimix.json`：版本升到 `0.1.1`，保留标识符 `pro.aimix.desktop`。
- `.github/workflows/build-windows-x64.yml`：构建前准备 profile 并运行 Rust 测试，保留手动 profile/架构选择。另保存 7 天的 `url-exe-windows-<架构>-app` 可执行文件 Artifact，供不安装、不覆盖现有版本的 UI 验证；对外分发仍使用原 NSIS 安装包 Artifact。

边界：浏览器和微端不共享登录态；浏览器页面没有与原 WebView 对应的 `window.opener`，依赖 `postMessage`、父窗口对象或 WebView Cookie 的业务需要网站配合。先打开 `about:blank` 再写入内容、给命名窗口发送表单 POST 等流程，不等价于直接打开 URL，本版不支持。`mailto:`、支付客户端自定义协议等不在本版范围内。启动器报错会记录错误；启动请求成功不代表目标网页一定加载成功。

验收：点击产品说明能打开默认浏览器中的对应飞书文档，微端原页面保留；普通导航仍在微端内；HTTP/HTTPS 地址原样传递；其他协议不触发系统程序；验证启动失败返回错误；下载包的 SHA256 与构建校验文件一致。支付业务还需单独验收。

## 后续方案一：微端内独立新窗口

显示效果：原微端窗口保留，产品说明或支付页出现在另一个微端窗口中，各自可以最小化和关闭；不会出现浏览器式标签栏。

改造步骤：

1. 在 `on_new_window` 中创建 `WebviewWindowBuilder`，为每个窗口分配 `popup-<递增编号>` 唯一 label，使用 `about:blank` 作为初始 URL。
2. 按 Tauri 的新窗口示例使用 `.window_features(features)`，在 Windows 上复用发起窗口的 WebView2 environment，并返回 `NewWindowResponse::Create { window }`。由 WebView2 把原始新窗口请求连接到新 WebView，而不是仅手工加载同一个 URL。这关系到父子窗口、POST 表单和回调兼容。
3. 给子窗口也注册同一套新窗口策略，处理子窗口继续打开网页、标题变化、尺寸、关闭和错误。设置同时打开窗口数量上限，并明确关闭主窗口时是否关闭子窗口。
4. 保持同一产品的数据目录；复用 WebView2 environment/profile 是 Cookie 共享的前提，但 `sessionStorage`、`noopener`、跨域和第三方 Cookie 仍遵循浏览器规则，不能承诺所有登录态共享。
5. 验证 `window.open` 的返回值、`window.opener`、跨窗口 `postMessage`、关闭窗口通知，以及实际支付完成后原页面更新。网页自身的弹窗限制、COOP、跨域策略仍可能切断父子关系。
6. 如需按产品选择策略，再扩展 profile schema、`product add`/校验器、配置生成器，并通过构建时生成的 Rust 配置传给窗口工厂。不要把自定义字段直接写入 Tauri 不认识的配置节点。

主要文件：`src-tauri/src/main.rs`（提取公共窗口工厂）、`src-tauri/src/external_navigation.rs`（扩展路由策略）；如需产品配置，还涉及 `schemas/package-profile.schema.json`、`scripts/prepare-package.mjs`、`scripts/product-packager.mjs`、`config/package-defaults.json` 和 profile。

工作量：中等，基础新窗口比 Tab 简单。产品验收重点是支付和登录回调；必须在 Windows 上验证实际 WebView2 行为。

## 后续方案二：微端内 Tab 标签页

显示效果：同一个微端窗口上方显示“首页 / 产品说明 / 支付”等标签，可切换、关闭。

这需要把现在“一个原生窗口直接展示远程网站”的结构改成“本地可信外壳 + 多个远程 WebView”。不能仅给网站插入一条 HTML 标签栏就获得可靠的浏览器 Tab。

改造步骤：

1. 将 `dist/index.html` 从占位页改为本地标签栏外壳，展示新建、选择、关闭和加载状态；由本地外壳负责布局，远程网站不获得标签管理权限。
2. 在 `Cargo.toml` 启用 Tauri `unstable` 功能以使用同窗口多个 child WebView API。新增 `tab_manager.rs` 管理 `tab_id → WebView`、顺序、当前页、标题、URL、加载状态。
3. 用 `WindowBuilder` 创建原生窗口，为本地外壳及每个远程页面创建 child WebView；按标签栏高度为内容区域设置坐标和尺寸。切换时显示当前 WebView、隐藏其他 WebView；窗口缩放和 DPI 变化时更新布局，关闭时真正释放 WebView。
4. 新窗口请求需保留浏览器父子关系。当前 Tauri 的 `NewWindowResponse::Create` 接收 `WebviewWindow`，不能直接返回同窗口内的 child WebView。因此必须先做 Windows API 可行性验证：在运行时适配层扩展到 child WebView，或自行用 WebView2 接管 `NewWindowRequested` 并设置 `NewWindow`。只做“拦截 URL 后新建 child WebView”可以实现普通链接 Tab，但会丢失原始窗口/POST/回调语义，不能作为支付兼容方案。
5. 为本地标签栏提供最小化的 Tauri commands：创建、选择、关闭、查询标签；能力配置只授予本地外壳，远程业务 WebView 不获得管理其他页面的权限。后端校验 tab ID 和 URL，避免信任前端传入的任意对象或文件路径。
6. 处理标题更新、关闭最后一页、主页面保护、前进后退、弹窗递归、崩溃与资源回收、重复窗口名、同一产品存储共享；后台标签仍占用内存，需要约定数量限制。
7. 除独立窗口方案的支付用例外，再测高 DPI、缩放、窗口调整、频繁切换/关闭、多个同时支付页、后台任务不中断和内存释放。

主要文件：`dist/index.html` 及新增外壳脚本/样式、`src-tauri/src/main.rs`、新增 `tab_manager.rs`、`Cargo.toml`、`capabilities/default.json`（细化为本地外壳能力）、schema/生成器与产品配置。如需保留完整原生新窗口语义，还可能涉及 Tauri/Wry 运行时适配或原生 WebView2 集成。

工作量：最大。建议先完成“独立新窗口”的支付验证，再单独决定是否投入 Tab 架构，避免把界面改造与支付兼容问题同时展开。

## 选择建议

| 方式 | 适合 | 代价 |
| --- | --- | --- |
| 默认浏览器（本次） | 产品说明、外部文档、普通外链 | 最小；登录态和父窗口通信独立 |
| 微端独立新窗口 | 需要保留微端会话、父子窗口关系的业务 | 中等；需要回调和生命周期验证 |
| 同窗口 Tab | 明确需要多页面集中管理的产品 | 最大；多 WebView 外壳及原生新窗口衔接 |
