# GitHub 与 WisGit 项目分离

用户要求两个项目分别维护单一云端打包流程，均保留 `codex/three-navigation-modes` 的三模式和 24px Tab 能力。

- 当前项目 `D:/360projects/tauri_build_product` 对应 GitHub `13683616095/tauri_products`：保留 GitHub Actions、GitHub CLI/API，移除 WisGit 流水线和客户端入口。
- 独立目录 `D:/360projects/tauri_build_product_wisgit` 对应 WisGit `jianghe/tauri-build-product`：保留 WisGit 流水线和 NSIS 修复，移除 GitHub Actions 和 GitHub CLI/API；新增产品只登记 WisGit profile 选项。
- 两者从 `612cb1a` 分离，该提交包含完整三模式功能及后续 CI 修复。客户端 Rust、Tab HTML/CSS/JS、产品 profile、图标不变。
- 两者保留原有本地构建和 doctor，`build` 默认仍为 local；云端参数只允许各自平台，不支持的模式或命令明确失败，不转发至其他平台。
- 同步更新 README、AGENTS、验证入口。WisGit Session 0 不运行桌面 WebView2 探针；可在交互式 Windows 桌面手工运行。
- 验证 CLI 路由、HTTP 入口和新增产品登记，使用模拟 API 防止测试触发真实构建；运行完整 Node 测试、profile 校验及 diff 检查，核对共用运行时代码一致。
- 各自提交并同步同名开发分支，不修改 main、不改写历史、不触发真实打包。

## 实现选择

采用独立目录和各自平台的控制器；不增加跨平台运行开关。保留共同功能代码，通过提交关系和内容比较确认一致。
