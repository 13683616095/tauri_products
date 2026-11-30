# 通用线上 URL EXE 打包器

这是一个基于 Tauri 的通用线上 URL → Windows EXE 打包模板。每个产品通过独立的 `profile` 提供标题、HTTPS URL 和图标；“AI漫剧创作”仅作为示例 profile。

当前可选产品：

| 产品 | Profile | 线上地址 |
| --- | --- | --- |
| LibTV | `profiles/libtv.json` | https://www.liblib.tv/?sourceid=060360&utm_source=360sm |
| AI漫剧创作 | `profiles/aimanju.json` | https://aimanjuzhizuo.com?ly=360 |
| AIMIX智剪 | `profiles/aimix.json` | https://web.aimix.pro/?source=360 |
| AIMIX智剪-浏览器验证版 | `profiles/aimix-browser-test.json` | https://web.aimix.pro/?source=360 |
| AIMIX智剪-新窗口验证版 | `profiles/aimix-window-test.json` | https://web.aimix.pro/?source=360 |
| AIMIX智剪-Tab验证版 | `profiles/aimix-tab-test.json` | https://web.aimix.pro/?source=360 |

AIMIX智剪使用 `img/aimix.png` 图标，稳定标识符为 `pro.aimix.desktop`，版本为 `0.1.1`，默认架构为 `x64`，沿用项目默认窗口配置。本地打包命令：

```powershell
npm run product -- build-local --profile profiles/aimix.json --arch x64
```

## 网页新窗口与外部链接

当前公共微端支持按产品选择新窗口形式，缺省仍将网站通过 `window.open()` 或 `target="_blank"` 直接请求打开的 HTTP/HTTPS 地址交给**系统默认浏览器**。页面内部跳转仍在当前页面内进行。

在产品 profile 中可添加：

```json
"newWindow": {
  "mode": "external-browser",
  "maxOpenPages": 8
}
```

`mode` 支持 `external-browser`（系统浏览器）、`window`（微端独立窗口）和 `tab`（同窗口标签）。不填该字段沿用系统浏览器；`maxOpenPages` 默认 8，范围 1–32，约束内置模式主页面之外的新页面数量。该配置在打包时生效，修改后需要重新打包。CLI 新建产品可使用 `--new-window-mode window --max-open-pages 8`。

独立窗口使用 Tauri 原生新窗口接入；Windows Tab 使用 WebView2 原生事件接入同窗口子 WebView，保留原始弹窗事务，而不是重新加载捕获的 URL。Tab 有本地可信标签栏，支持切换和关闭子页，主页面常驻；当前原生 Tab 适配仅针对 Windows 目标。两种内置模式允许受控 `about:blank` 以承接空白窗口后写入的流程，其他非 HTTP/HTTPS 协议保持拒绝。

AIMIX 从 `0.1.1` 开始包含默认浏览器外跳能力。当前 `source=360` 渠道的“帮助 → 产品说明”使用网站自己的页内预览，不触发客户端新窗口策略；比较三种模式可在创作工作区左上角 AIMIX 链接上右键，选择“在新窗口中打开链接”。其他产品需重新打包才会获得新代码能力。浏览器登录态与微端独立；依赖父窗口通信、先打开 `about:blank` 再写入内容、向新窗口提交 POST 表单的流程不能等价外置。非 HTTP/HTTPS 协议不会交给系统程序。支付流程需要单独验收。

三份验证版使用独立 identifier，可并排安装，不覆盖正式 AIMIX。它们之间的登录数据独立。当前 Tab 验证 profile 为 `0.2.1`，浏览器和独立窗口验证 profile 为 `0.2.0`。详细比较和验证步骤见 [三模式验证说明](docs/navigation-mode-verification.md)；前期方案分析见 [网站新窗口的处理方案](docs/new-window-strategies.md)。真实支付、第三方登录、文件下载和长期后台任务仍需按网站业务验收。

## 打包新产品（推荐：GitHub Actions）

### 1. 准备图标

将产品图标放入仓库根目录的 `img/`。支持 `.ico` 或 `.png`；PNG 会在构建前自动转换为 Windows ICO 图标。

### 2. 新建 profile

复制 `profiles/aimanju.json`，例如创建 `profiles/my-product.json`：

```json
{
  "$schema": "../schemas/package-profile.schema.json",
  "title": "我的产品",
  "url": "https://example.com/path?source=desktop",
  "icon": "../img/my-product.png",
  "identifier": "com.example.my-product",
  "version": "0.1.0",
  "target": "x64"
}
```

字段均为必填（`version` 和 `target` 有默认值）：

| 字段 | 规则 |
| --- | --- |
| `title` | 1–80 个字符；将成为 EXE、窗口和安装程序名称。 |
| `url` | 仅允许 `https://` 地址。 |
| `icon` | 相对 profile 文件的 `.png` 或 `.ico` 路径；当前默认放在仓库根目录的 `img/`。 |
| `identifier` | 必填、稳定且唯一的小写反向域名，例如 `com.example.my-product`；升级同一产品时不要更改。 |
| `version` | 语义化版本，例如 `0.1.0`。 |
| `target` | `x64`（默认）或 `x86`。 |

### 2a. 选择新页面打开方式（可跳过）

新增微端时，AI 助手会与产品信息一起提醒选择以下一种方式；用户已经指定时不重复询问。**不勾选、未指定或跳过时，默认使用系统浏览器，不阻塞打包。**

| 选择 | `newWindow.mode` | Profile 配置 |
| --- | --- | --- |
| 系统默认浏览器（默认） | `external-browser` | 可省略 `newWindow` |
| 微端独立新窗口 | `window` | 添加 `newWindow` 并设置该模式 |
| 微端内 Tab | `tab` | 添加 `newWindow` 并设置该模式 |

例如为新产品启用独立窗口，在现有 profile 顶层增加以下字段，保留名称、URL、图标及 identifier 等其他字段：

```json
"newWindow": {
  "mode": "window",
  "maxOpenPages": 8
}
```

内置页面上限通常保持 8，可设置为整数 1–32，不含主页面。CLI `product add` 可追加 `--new-window-mode window --max-open-pages 8`；不传这两个参数时使用默认配置。重新打包已有产品沿用其已保存的配置，不因未重新选择而重置。

选择 `mode: "tab"` 后，统一采用 **24 逻辑像素的单行标签栏**，无需配置高度。完整地址放在标签的原生悬浮提示中，不常驻显示第二行地址；发生错误时同行显示 `!` 提示按钮，悬停查看或点击展开详情。标签过多时可在标签栏上用滚轮横向滚动；键盘可用左右方向键、Home/End 切换，主页面不能通过标签栏关闭。鼠标切换后焦点进入网页，键盘切换保留在标签栏；窗口缩放不主动抢焦点。

这是创建产品时的可选配置，保存在 profile 中，**Actions 页面没有额外的模式复选框，软件内也没有运行时切换开关**。选择包含相应实现的分支/ref 和产品 profile 后再打包；修改模式需重新打包，旧包不受影响。AI 执行约定见 [AGENTS.md](AGENTS.md)。

独立窗口和 Tab 内符合作用范围的 Cookie 可共享；系统浏览器及不同产品 identifier 的数据独立。Cookie 有效期、跨站规则和实际登录/支付链路仍以业务验证为准。

### 2b. 窗口默认值与覆盖

所有 profile 默认使用 [package-defaults.json](config/package-defaults.json) 中的窗口配置：

```json
{
  "width": 1440,
  "height": 920,
  "minWidth": 1024,
  "minHeight": 680,
  "resizable": true,
  "fullscreen": false,
  "maximized": true
}
```

无需在 profile 中重复填写。默认会最大化启动，但保留标题栏、最小化/最大化/还原按钮；退出最大化后可按最小尺寸调整窗口。若某个产品需要不同窗口行为，可添加 `window` 并只覆盖需要改变的字段，例如以普通窗口启动：

```json
"window": {
  "maximized": false,
  "fullscreen": false,
  "width": 1280,
  "height": 800
}
```

### 3. 推送 profile 和图标

```powershell
git add profiles img .github/workflows/build-windows-x64.yml
git commit -m "feat: add my-product packaging profile"
git push
```

如果新增了产品，还需要在 `.github/workflows/build-windows-x64.yml` 的 `profile.options` 中增加该 profile 路径，例如：

```yaml
options:
  - profiles/libtv.json
  - profiles/aimanju.json
  - profiles/aimix.json
  - profiles/my-product.json
```

### 4. 运行云端打包

推送 `main` 分支只会更新代码，不会自动打包。打开 GitHub 仓库的 **Actions** → **Build Windows x64 installer** → **Run workflow**：

具体点击路径：

1. 进入 GitHub 仓库，点击顶部的 **Actions**。
2. 在左侧工作流列表中点击 **Build Windows x64 installer**。不要停留在 **All workflows** 总览页，也不要点击某一次历史运行记录。
3. 进入该工作流页面后，点击右上角的 **Run workflow**。
4. 在弹出的配置框中确认分支为 `main`。
5. 在 **profile** 下拉框中选择需要打包的产品。
6. 在 **architecture** 下拉框中选择 `x64` 或 `x86`。
7. 点击配置框底部绿色的 **Run workflow**，启动构建。

构建完成后，在运行记录底部下载 `url-exe-windows-x64-nsis`（或 `url-exe-windows-x86-nsis`）。其中包含安装程序和 `SHA256SUMS.txt` 校验文件；实际 EXE 文件名由 profile 的 `title`、`version` 和目标架构决定。

## 开发与打包

先安装 Rust stable（MSVC x64 目标）及 Visual Studio 的“使用 C++ 的桌面开发”工作负载（包含 Windows 10/11 SDK）。从 **x64 Native Tools Command Prompt for VS 2022** 打开项目目录后运行：

```powershell
npm install
npm run build
```

默认读取 `profiles/aimanju.json`。本地使用新 profile 或 32 位目标：

```powershell
$env:PACKAGE_PROFILE = "profiles/my-product.json"
$env:PACKAGE_ARCH = "x86" # 不设置时使用 profile 中的 target，默认 x64
npm run build
```

安装程序生成于（按选择的 Rust 目标）：

```text
src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/
```

变更计划与验收规格见 `openspec/changes/generic-url-exe-packager/`。

## GitHub Actions 云端打包

本机缺少 Windows 原生编译环境时，可将项目推送至 GitHub 后在仓库的 **Actions** 页面手动运行 **Build Windows x64 installer** 工作流：

首次推送到新仓库时，在项目目录执行（将地址替换为你的仓库地址）：

```powershell
git init
git add .
git commit -m "build: add Windows x64 cloud packaging"
git branch -M main
git remote add origin https://github.com/<你的账号>/<仓库名>.git
git push -u origin main
```

1. 选择 **Run workflow**，填写 profile 和架构并确认运行。
2. 等待 Windows Runner 完成构建。
3. 在该运行记录底部的 **Artifacts** 下载 `url-exe-windows-x64-nsis`（或 x86 对应名称）。

产物包含 Windows x64 的 NSIS `.exe` 安装程序和 `SHA256SUMS.txt` 校验文件，保留 90 天。该工作流只在 GitHub 的 Windows Runner 中编译，不使用本机的 Visual Studio 或 PowerShell 环境。

当前工作流只通过 **workflow_dispatch** 手动启动，不会因推送 `main` 或版本标签自动构建。这样可以确保每次构建前都能明确选择 profile 和架构。

### GitHub 冒烟测试（独立工作流）

`.github/workflows/smoke-windows.yml`（**Windows smoke tests**）只能手动启动，执行 `node --test`、profile 校验、`cargo test`，以及 window、tab 两种模式的 WebView2 导航冒烟测试，不生成安装包。它与 **Build Windows x64 installer** 相互独立，原打包工作流保持不变。

## WisGit 打包（内网，可独立出包）

仓库：`https://wisgit.qihoo.net/jianghe/tauri-build-product`（私有），由 `.gitlab-ci.yml` 定义流水线，使用 `windows-ci` Runner。它与 GitHub 互不依赖，任何一方都能单独产出安装包。

- 触发方式：推送分支不会触发。可在 **Build → Pipelines → Run pipeline** 页面选择 `PACKAGE_PROFILE` 和 `PACKAGE_ARCH` 后运行；也可通过 API 或计划任务触发，或推送 `vX.Y.Z` tag。
- 流程：`verify`（`node --test` + validate）→ `build`（`cargo test` + NSIS 打包）。
- 产物：在 build Job 的 **Artifacts** 中下载 `url-exe-windows-<arch>-nsis`，包含 `.exe`、`SHA256SUMS.txt` 和 `BUILDINFO.json`，保留 30 天。
- CLI：设置 `GITLAB_TOKEN` 和 `GITLAB_PROJECT=jianghe/tauri-build-product` 后，可用 `npm run product -- build-gitlab --profile profiles/xxx.json --arch x64 --ref main`，以及 `pipelines`、`pipeline-status`、`download-gitlab`。
- 限制：WisGit Runner 运行在会话 0，无法创建 WebView2，因此桌面冒烟测试只能在 GitHub 上运行。

## AI/CLI 自动化能力

项目提供 `product` CLI，可由 AI 助手或其他自动化程序调用。它同时支持本地云电脑构建和 GitHub Actions 远程构建。

先设置环境变量：

```text
GITHUB_TOKEN=<具有 Actions 读写权限的 fine-grained token>
GITHUB_REPOSITORY=owner/repository
```

列出和校验产品：

```powershell
npm run product -- list
npm run product -- validate
```

触发指定 profile 的本地构建（默认）：

```powershell
npm run product -- build --profile profiles/libtv.json --arch x64
```

在 Windows 云电脑上原生构建，或在 Linux 云电脑上使用 `cargo-xwin` 交叉构建：

```powershell
npm run product -- doctor
npm run product -- build-local --profile profiles/libtv.json --arch x64
```

也可以使用快捷命令：

```powershell
npm run doctor
npm run build-local -- --profile profiles/libtv.json --arch x64
npm run build-github -- --profile profiles/libtv.json --arch x64 --ref main
```

继续使用 GitHub Actions 构建：

```powershell
npm run product -- build-github --profile profiles/libtv.json --arch x64 --ref main
```

`build` 默认使用本地构建；需要明确选择时可使用 `--mode local` 或 `--mode github`。两套模式互不影响：本地模式直接生成 NSIS 安装包，GitHub 模式通过 Actions 生成 Artifact。

### Linux 云电脑交叉编译 Windows 安装包

Linux 主机可以构建 Windows NSIS `.exe`，无需安装 Visual Studio、MSVC 或 Windows SDK。本项目在 Linux 上会自动向 Tauri CLI 传入 `--runner cargo-xwin`，使用 Windows MSVC Rust target 进行交叉编译。

Debian/Ubuntu 云电脑可在仓库目录执行一键初始化：

```bash
npm run setup-linux-cross
```

脚本会安装 Clang、LLVM、LLD、NSIS，安装或复用 Rust，添加 `x86_64-pc-windows-msvc` target，安装 `cargo-xwin`，执行 `npm ci`，最后运行环境及 profile 校验。如果还要构建 x86，请使用：

```bash
INSTALL_X86=1 npm run setup-linux-cross
```

也可以手动准备环境：

```bash
sudo apt-get update
sudo apt-get install -y build-essential curl wget file clang llvm lld nsis
rustup target add x86_64-pc-windows-msvc
cargo install --locked cargo-xwin
npm ci
npm run doctor
npm run product -- validate
```

环境就绪后，AI 助手或终端均可直接执行：

```bash
npm run build-local -- --profile profiles/libtv.json --arch x64
```

安装包输出到 `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/`。`npm run doctor` 返回的 `localBuildReady` 必须为 `true`；如果缺少组件，会在 `missing` 中列出。x86 构建需先安装 `i686-pc-windows-msvc` target。

注意：Tauri 官方将 Linux/macOS 到 Windows 的 NSIS 交叉编译标记为可用但测试覆盖少于 Windows 原生构建；MSI 仍只能在 Windows 上生成。本项目仅生成 NSIS，若 Linux 交叉构建遇到依赖兼容问题，应保留并改用 GitHub Actions 通道：

```bash
npm run build-github -- --profile profiles/libtv.json --arch x64 --ref main
```

查询构建和下载产物：

```powershell
npm run product -- runs
npm run product -- status --run <RUN_ID>
npm run product -- download --run <RUN_ID> --name url-exe-windows-x64-nsis --out artifacts/libtv.zip
```

新增产品并自动维护 profile、图标和 workflow 选项：

```powershell
npm run product -- add --title "新产品" --url "https://example.com" --icon "img/new-product.png" --identifier "com.example.new-product" --push
```

`--push` 会提交并推送 `profiles/`、`img/` 和 workflow 文件；不带 `--push` 时只修改本地文件。

### AI 助手调用接口

还提供一个仅监听本机的 HTTP API：

```powershell
npm run agent-api
```

接口包括：

```text
GET  /health
GET  /profiles
POST /build?profile=profiles/libtv.json&arch=x64&ref=main
POST /build/local?profile=profiles/libtv.json&arch=x64
POST /build/github?profile=profiles/libtv.json&arch=x64&ref=main
GET  /runs
GET  /runs/<RUN_ID>
POST /runs/<RUN_ID>/download?name=url-exe-windows-x64-nsis&out=artifacts/libtv.zip
```

API 默认监听 `127.0.0.1:8787`，可通过 `PACKAGER_PORT` 修改端口。它没有内置远程鉴权，不应直接暴露到公网；部署到 AI 助手实例时，应使用实例自身的安全调用机制或在反向代理层增加认证。

在 Linux AI 助手实例中，推荐先执行一次 `npm run setup-linux-cross`，之后由 Skill/MCP 在项目目录调用 `npm run doctor` 和 `npm run build-local -- --profile ... --arch ...`。只有 `localBuildReady` 为 `false` 或实际构建失败时，才回退到 `build-github`；GitHub 工作流与 Linux 本地通道应同时保留。
