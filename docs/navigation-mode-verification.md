# AIMIX 三种新窗口模式验证

三模式及 24px Tab 已从 `codex/three-navigation-modes` 合入 `main`，后续构建选择 `main`。本项目仅维护 GitHub 云端打包，同时保留本地构建。默认模式仍为 `external-browser`，原有 profile 无需增加字段。模式从 profile 读取，经共用校验生成 `.generated/runtime-policy.json`，由构建脚本编译进客户端；不会在启动时从线上读取配置。

## 验证包

| 产品 | Profile | identifier | 模式 |
| --- | --- | --- | --- |
| AIMIX智剪-浏览器验证版 | profiles/aimix-browser-test.json | pro.aimix.verify.browser | external-browser |
| AIMIX智剪-新窗口验证版 | profiles/aimix-window-test.json | pro.aimix.verify.window | window |
| AIMIX智剪-Tab验证版 | profiles/aimix-tab-test.json | pro.aimix.verify.tab | tab |

当前 Tab 验证 profile 版本为 `0.2.1`，另两份验证 profile 为 `0.2.0`，架构均为 `x64`。均使用正式 AIMIX URL 和图标，但独立安装、独立数据，避免安装时互相覆盖。正式 `profiles/aimix.json` 的 identifier 和版本未改变。

## GitHub 通路回归与 main 合入记录（2026-12-01）

三份安装包均由 GitHub Actions 构建，源码提交为 `169912700360afeebb46a487852618568171b605`（仅 GitHub 云端通道拆分完成后的提交）。该提交已快进合入 main，后续文档更新不改变运行时代码。

| 模式 | 版本 / 架构 | 成功运行 | 安装包 SHA256 |
| --- | --- | --- | --- |
| 系统浏览器 | 0.2.0 / x64 | [46557163944](https://github.com/13683616095/tauri_products/actions/runs/46557163944) | `42d10437f17b2b4dfcc5928227d2830790aab150598937480355b77ed9559c75` |
| 独立窗口 | 0.2.0 / x64 | [46557181451](https://github.com/13683616095/tauri_products/actions/runs/46557181451) | `eac5a1de8f49b23b2fdf6c4360bc3993fbecc863f1b370c7c8665544c82ea663` |
| Tab | 0.2.1 / x64 | [46557198735](https://github.com/13683616095/tauri_products/actions/runs/46557198735) | `c2896df5d82a1a4f25ad2f3b061975bcf53264b76d7d7ff0502506361def3970` |

- 每次构建日志均确认 24 项 Node 测试、10 项 Rust 测试和 window/tab 两种原生弹窗探针通过。
- 三份安装包经 CLI 下载后，已核对 BUILDINFO 中的源码/profile/模式/架构、EXE 文件版本和 SHA256；独立窗口和 Tab 的内置新页面上限均为 8。
- 本次本地交付目录为 `artifacts/aimix-github-channel-20261201/`，校验记录为其中的 `VALIDATION.json` 和 `CI-VALIDATION.json`。这些文件不提交源码仓库，其他机器请从上述运行的 Artifacts 下载。
- 本轮未安装客户端或重新进行业务页面人工验收；真实支付、登录、下载和已知独立窗口脚本关闭回收问题仍按下文说明验收。

## 24px Tab 更新记录（2026-11-30）

- 版本 `0.2.1 / x64`，源码 `261df4e6569a63d0944f6e7281c4ef095b25c1b8`，构建 [46370854075](https://github.com/13683616095/tauri_products/actions/runs/46370854075) 成功。
- 19 项 Node 测试、10 项 Rust 测试及 window/tab 原生弹窗探针通过；探针覆盖空白写入、opener/postMessage、命名 POST、共享 Cookie 和脚本关闭。
- 安装包位于 `artifacts/aimix-tab-0.2.1/installer/`，已核对 BUILDINFO 的源码/profile/模式/架构、EXE 版本和 SHA256。校验值为 `95ea25d8c3ca3883b7321fdfba69777ad7c8a4328b4328e190073d21748b7c49`。
- 本机使用该运行的原始 EXE（未安装）：已确认 AIMIX 实际首页加载、24px 单行无地址栏、原生菜单新建 Tab 并加载，以及鼠标切回首页后内容获得焦点。浏览器实际 shell 预览另外验证 End/方向键循环、完整地址 title、错误按钮和复位。
- 用户随后按 Esc 停止桌面操作，关闭子标签的最后一步结果未确认；未继续桌面输入。完整原生键盘路径、多 DPI、真实支付和第三方登录仍需业务验收。独立窗口脚本关闭回收问题仍未修复。

## 首次三模式构建记录（2026-11-30）

安装包对应源码提交 `7b1c23491a900e12b3f4966d32095e567ba706ae`；后续文档提交不改变该产物。三次构建均成功，分别通过 12 项 Node 测试、10 项 Rust 测试及 window/tab 原生弹窗探针。

| 模式 | GitHub Actions |
| --- | --- |
| 默认浏览器 | [46345585127](https://github.com/13683616095/tauri_products/actions/runs/46345585127) |
| 独立窗口 | [46345575692](https://github.com/13683616095/tauri_products/actions/runs/46345575692) |
| Tab | [46345593201](https://github.com/13683616095/tauri_products/actions/runs/46345593201) |

本地交付目录为 `artifacts/aimix-three-modes-final/`。安装包下载后检查 `BUILDINFO.json` 的 commit/profile/mode/架构，并逐份验证安装包 SHA256 与构建文件一致。

前序同分支构建中，实际 AIMIX 页面已验证：独立窗口版首页加载、同窗口进入工作区、首页链接原生新窗口打开及关闭主窗口清理子窗口；Tab 版新建、切换保留原页面和关闭标签。最终浏览器版启动后，用户按 Esc 停止桌面操作，因此最终三份包没有全部复做本机 UI 对比；不将自动探针等同于实际支付、登录或全部人工验收。未安装验证包，也未执行真实支付。

## 手工对比

1. 分别启动三份产品，点击“立即体验”进入创作工作区，确认普通导航仍保留在微端内。
2. 在左上角 **AIMIX Studio** 首页链接上右键，选择原生菜单 **在新窗口中打开链接**。浏览器版应唤起系统默认浏览器；新窗口版应出现独立微端窗口；Tab 版应在顶部增加标签且保留原页。
3. 新窗口版关闭新增页面后回到原页，再次打开，确认仍可用。关闭主窗口应关闭其子窗口。
4. Tab 版切换“首页”和新增页面，确认不重新加载原页；关闭新增标签后再次打开。主页面不能通过标签栏关闭。
5. Tab 版调整窗口大小、最大化/还原，检查标签栏和网页区域布局。标签栏高度为 24 逻辑像素，无常驻地址行；悬停标签查看标题和完整地址，错误通过同行 `!` 按钮查看。标签标题以纯文本渲染，不注入网站 HTML。
6. 使用左右方向键、Home/End 切换标签，确认焦点保留在标签栏；关闭聚焦标签后回到仍存在的标签。鼠标切换应将焦点交给内容，窗口 resize 不抢焦点。后台标题/加载状态更新不应销毁当前按钮；窄窗口新激活标签应滚入视区，标签栏滚轮可横向滚动。
7. 内置模式最多额外打开 8 页（可配置 1–32）。关闭页面应释放额度；独立窗口脚本关闭回收的问题仍见 [复查报告](reviews/2026-11-30-navigation-modes-review.md)，不能仅凭 `window.closed` 判定原生宿主已关闭。

**2026-11-30 实测的网站变化：** `source=360` 渠道下，“帮助 → 产品说明”当前调用网站自己的预览弹框（iframe），而非 `window.open`。网站公开前端代码通过 `useUnionVisit()` / `isUnion360` 选择该分支。这种页内弹框不会触发客户端新窗口路由，三份包都可能显示相同预览框；请使用第 2 步比较三种打开效果。打包器保留渠道参数，不改写网站的渠道判断。

## 自动验证

- Node 测试覆盖旧 profile 默认值、三模式、上限边界、非法值/未知字段、CLI add/validate 和 prepare 入口一致性。
- Tab shell 的 DOM 回归运行真实 `dist/tabs.html` 和 `tabs.js`，覆盖后台刷新保留焦点、活动标签滚入视区、纯文本标题和完整地址提示、键盘操作及关闭焦点回退、鼠标请求内容焦点和无地址行时的错误提示；原生 WebView 的实际焦点仍需桌面验证。
- Rust 单元测试覆盖 URL 协议、模式解析、标签额度回收、标签切换状态、主页面保护、失效 opener，以及标签命令调用方的 label 和 URL 校验。
- `navigation-smoke` 是仅供 CI 的独立 Rust example，不包含在产品可执行文件中。它启动仅监听 `127.0.0.1` 的固定测试页面，分别测试 window 和 tab 模式的空白弹窗后 document.write、opener/postMessage、命名窗口中的 POST 表单、同源 Cookie 和脚本关闭。普通窗口使用与产品相同的启动函数、最大化配置，并验证根网页脚本关闭会退出宿主。40 秒未完成即失败，事件循环返回后按共享测试状态设置进程退出码；不访问支付平台或使用客户数据。
- 工作流在上传安装包前运行自检；所有测试结果以本次具体运行记录为准。

## 实现与边界

- 新窗口版通过 `window_features` 复用源窗口的 WebView2 environment，并返回原生 `Create` 响应。
- Tab 版使用 Windows WebView2 `NewWindowRequested` deferral，创建同环境 child WebView 后通过 `SetNewWindow` 交还原始请求。没有用“拦截 URL 再导航”的方式替代 POST 或父子窗口通信。
- Tab 内容 WebView 不配置 Tauri `on_new_window`，避免其异步回写与原生 hook 竞争。原生 COM 对象留在 UI 线程，错误和取消路径均完成 deferral；关闭时卸载事件并取消未完成请求。
- 标签管理命令仅允许本地 `shell` WebView 的精确本地地址调用，远程业务页面和其他标签不能管理页面。
- 普通网页无需集成额外 JS SDK；网站自己的 `noopener`、COOP、跨域与第三方 Cookie 策略仍然有效。不能保证任意第三方登录或支付页面都兼容。
- 不自动休眠或销毁后台标签；浏览器内核自身的后台节流仍需业务验证。隐藏网页可能继续播放声音、消耗 CPU 和内存。
- 标签关闭后不提供恢复关闭标签或额外的草稿保护；请确认业务网站自身的保存方式。悬浮提示地址在文档加载时更新，网站仅通过 History API 改变路径时可能暂时显示旧路径。
- `mailto:`、支付客户端自定义协议、文件协议等不在本版支持范围。浏览器模式不支持先开空白窗口再写入、父窗口通信或 POST 重放。
- Windows 内置 WebView 与系统浏览器存在内核环境差异；摄像头、麦克风、下载、多显示器、高 DPI、证书及网络代理需要按部署环境验收。
- 当前产物用于功能验证，不将普通说明文档打开成功等同于实际支付链路验收通过。

## 构建方式

进入仓库 **Actions** → 左侧 **Build Windows x64 installer** → 在具体工作流页面右上角点击 **Run workflow** → 选择 `main` 分支、上述一个 profile、`x64` → 点击配置框底部绿色 **Run workflow**。不要在 **All workflows** 总览页或历史运行详情页寻找配置按钮。

每个运行分别下载 `url-exe-windows-x64-nsis`（安装包、SHA256 和 BUILDINFO）或 `url-exe-windows-x64-app`（用于不安装的临时 UI 验证）。推送开发分支和 main 都不会自动打包。main 已包含本实现，正式发布前仍需完成对应业务验收。
