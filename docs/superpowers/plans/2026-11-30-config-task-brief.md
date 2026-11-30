# Task 1: 新窗口配置层

工作目录 D:\360projects\tauri_build_product，分支 codex/three-navigation-modes。只修改以下文件：
`schemas/package-profile.schema.json`、`config/package-defaults.json`、新 `scripts/navigation-profile.mjs`、`scripts/prepare-package.mjs`、`scripts/product-packager.mjs`、新 `tests/navigation-profile.test.mjs`。

需求：新增 profile 可选 `newWindow: { mode, maxOpenPages }`。默认值从 config/package-defaults.json 读取，mode='external-browser'、maxOpenPages=8。mode 枚举 external-browser/window/tab，maxOpenPages 为 1..32 整数（主页面之外新页面上限）。拒绝 null、数组、错误类型、未知字段/模式，旧 profile 不填保持 external-browser。

共用归一化模块供 CLI validate/add 与 prepare-package 使用，不在两处重复实现。CLI add 新增 --new-window-mode 和 --max-open-pages；未指定时可省略 newWindow，指定时写入并校验。不要改变已有产品 URL/icon/identifier，不修改profiles/workflow/README/Rust（其他代理负责）。

preparePackage() 返回值包含归一化 newWindow；同时写 src-tauri/.generated/runtime-policy.json，精确结构 {"newWindow":{"mode":"...","maxOpenPages":8}}。不要把自定义 newWindow 塞进 tauri.profile.conf.json，不改变原有窗口生成结构。

先写 Node 内置 test runner 行为测试并运行看到缺失功能失败，再实现并跑通过；测试尽量在临时目录模拟输入/输出，不改真实profiles或图标。至少覆盖旧profile默认值、3模式、上下限、超限/小数、null和未知字段、CLI validate与prepare共用逻辑。可注入纯函数的defaults使测试稳定，真实构建入口读取全局默认值。

不调用子代理，不读凭据，不跑Rust（本机缺少msvcrt.lib）。完成后仅提交本任务文件，报告commit、测试结果和接口。使用 test-driven-development 与 subagent-driven-development 的实现任务流程。报告写入 artifacts/three-modes-config-report.md（忽略文件），最终消息保持简短。
