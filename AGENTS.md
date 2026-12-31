# 机甲设计师

使用说明、输入映射及编译命令见 README.md；美术与授权见 ASSETS.md。
游戏逻辑使用 Rust，固定 60 Hz 模拟，掌机、浏览器和 macOS 共享同一份资源。
运行 `scripts/dev.sh test` 验证规则。修改表现或输入后，在 640×480
运行对应的浏览器用例。掌机的帧率和屏幕表现须在 R36S 上单独确认。

新建或重塑部件时先生成参考图，至少交代正面、侧面及关键动作姿态；
按参考图制作 Blender 模型，再检查三档游戏网格和装机画面。参考图放在 art/references/。

提交的 gizlet.toml 使用基础版本号。main 分支由 GitHub Actions
构建掌机、浏览器、两个 macOS 架构和共享资源包；浏览器与 macOS 成品回归通过后发布到 Gizlet 商店 dev 频道。
构建缓存、已打包的 dist/ 及本机的设备配置不纳入 Git。
