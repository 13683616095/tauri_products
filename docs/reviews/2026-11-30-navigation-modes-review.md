# 三种新页面模式复查与紧凑标签栏预览

审查基线：开发分支 `codex/three-navigation-modes`，提交 `2b35f79952642fe8a03cb39ddebe0865e4b2888e`。以下为源码审查结果，不代表已完成真实支付或第三方登录验收。

## 初次发现的问题及后续处理

**后续 Tab 完善记录：** 用户确认 24px 样式后，下面三项 Tab 焦点/可见性问题已在后续代码中处理，新增 7 项 DOM 回归先 RED 后 GREEN，完整 Node 套件 19 项通过。实际标签 HTML/CSS/JS 的浏览器预览已验证 End/方向键循环切换、原生 title 地址提示、24px 布局及同行错误按钮；原生 WebView 焦点和安装包以本次后续 Windows 构建/验收记录为准。独立窗口的脚本关闭问题仍未修改。

后续 Windows 构建、校验值及实际 EXE 验证范围见 [24px Tab 更新记录](../navigation-mode-verification.md)。本次独立复核仅提出重复更新 live-region 的 P3 问题，已用同消息不重复写入处理；未发现新增重要回归。

### P2：独立弹窗脚本关闭后可能遗留空白宿主及占用名额

位置：`src-tauri/src/window_manager.rs:150`。当前仅主页面安装 `install_root_close`，弹出的 `WebviewWindow` 没有安装同样的宿主关闭桥接。项目启用了 Tauri `unstable`；锁定的 `tauri-runtime-wry 2.11.4` 会把这些 WebView 也创建为 child，Wry `0.55.1` 的默认 `WindowCloseRequested` 只销毁内容 HWND。

网站支付/登录页调用 `window.close()` 时，可能只关闭网页内容并保留空白原生窗口；`Destroyed` 不触发，页面额度也不回收。现有探针仅检查 `WindowProxy.closed`，随后退出主窗口，未检查原生弹窗宿主数量，因此可能漏测。

修复方向：在每个新弹窗返回 `Create` 前安装延迟关闭宿主的事件桥接；补充原生宿主消失、反复脚本关闭后额度可复用的回归。

### P2：标签快照刷新会销毁键盘焦点

位置：`dist/tabs.js:23`。每次快照变化都执行 `replaceChildren()`，后台标签标题/加载状态变化也会销毁当前聚焦按钮。

修复方向：按标签 ID 复用 DOM，仅更新变化的标题、状态及顺序，保留键盘焦点；仅在真正移除聚焦节点时迁移焦点。

### P2：标签溢出时新增或激活的标签可能不可见

位置：`dist/tabs.js:41`。重建后总是恢复旧的 `scrollLeft`，没有将新的 active 标签滚入视区。

修复方向：活动标签变化时滚动至最近可见位置；普通后台状态更新时保留用户滚动位置。补验窄窗口、多标签及键盘操作。

### P2：用户切换或关闭标签时未明确交接内容焦点

位置：`src-tauri/src/tab_manager.rs:267`。`layout()` 只执行 `show()`，没有 `set_focus()`；底层 Wry 的显示操作不会执行 WebView2 `MoveFocus`。

修复方向：仅在用户切换/关闭、新页激活等明确动作后交接内容焦点，不能在每次 resize/layout 时抢走焦点；需要实际键盘验收。

## 暂未发现新的确定缺陷

- 默认浏览器路由的 HTTP/HTTPS 限制、完整 URL 传递及启动失败处理。
- 独立窗口通过 `window_features` 复用源 WebView2 environment，并由原生新窗口事务承接 POST/opener。
- Tab 的 COM 对象留在 UI apartment；deferral 的 RAII 完成、取消回收及借用释放路径。
- 本地标签命令对 shell label 和精确本地 URL 的校验，远程内容不获得对应能力。

这不是“没有副作用”的保证。浏览器模式会与微端登录态分离；内置后台页面继续占用资源；Cookie 跨站限制、草稿保存、下载及业务支付仍需验收。

## 验证缺口

- 隐藏的命名目标复用可能绕过 `NewWindowRequested`，结果页不一定自动切回前台，需要运行确认。
- Tab 首页脚本关闭、WebView 创建消息泵期间关闭 opener/host、创建失败及并发额度回滚。
- 多 DPI、窗口缩放、标签溢出、键盘焦点、长时间运行和真实登录/支付。

本轮重新运行：12 项 Node 测试通过，6 个 profile 校验通过，`git diff --check` 通过；未重新运行 Windows 原生构建或完整桌面验收。

## 用户要求的样式预览

- 标签外壳由 66 逻辑像素缩为单行 36 逻辑像素，高度减少约 45%；Windows 原生标题栏保留。
- 取消常驻完整地址行，悬停/键盘聚焦标签时提供标题与完整地址提示。
- 保留选中状态、关闭子标签、主页面保护、横向溢出和活动标签可见。
- 错误提示在实际实现中仍需可见，不能随地址行一起丢失。

预览文件在忽略目录 `artifacts/tabbar-preview/session/content/compact-tabs-v1.html`，由本地视觉预览服务展示。网页背景使用用户提供的截图；新增标签及地址为演示数据，不连接账户或支付。当前只是交互原型，没有更改 `dist/` 或 Rust 代码，没有替换已生成安装包。
