# 机甲设计师 · 素材来源

三座竞技场的远景取自原创生成画《联赛景片》（art/material-originals/league-stage-cycloramas.jpg）。scripts/league-surfaces.py 分别制作天幕、选场明信片、台面丝印与掩体饰面，并按实际场地布局烘焙投影。大招印章和墨迹使用原创原画；scripts/prepare-combat-art.py 制作特效图集和战斗仪表。弹道、刃光、喷口与命中效果在游戏内实时绘制；scripts/league-audio.py 合成六件武装、挥斩、格挡、弹体擦身与掩体撞击的音色。

三张机体设定、三张竞技场设定、五张部件分组参考（主干、底盘、动力、武装、固定饰件）、海堤盾舱姿态及牵潮钩索的专项参考，由内置 GenerateImage 工具按原创美术企划生成，位于 `art/references/`。部件参考用于对照剪影、结构及材料；游戏内几何由 Blender 建模导出。四张漫反射材质原图位于 `art/material-originals/`，经裁切、校色并缩放至 1024×1024 用于游戏图集。

商店及启动器图标使用原创矢量装甲标志，源文件为 `art/brand/emblem.svg`。商店封面由三张机体设定图与中英文字标组成。字标使用 Gizlet Sans Bold 转曲；`scripts/prepare-brand.py` 导出图标、透明底矢量标志和封面，依赖 CairoSVG、Pillow 和 fontTools。

工坊切割垫插画和模型转印纹样原画由内置 GenerateImage 生成，分别存于 art/material-originals/atelier-workbench.jpg、enamel-transfers.jpg。scripts/prepare-liveries.py 将纹样分版，按 assets/data/liveries.json 的配色印在漆面与游戏色样册上。试作象牙与 14 款奖励涂装各使用一张 512×512 PNG：外甲按机体坐标连续铺色，骨架、金属与光学件使用独立色区。art/liveries-contact.png 收录全部 15 张色样。

机体和场地使用本项目 Blender 脚本原创建模、UV、导出。art/white 和 art/painted 是相同取景下的白模与着色实拍渲染。Gizlet Sans 使用 Gizlet Runtime 官方字体；所附许可随字体分发。

程序生成的原创工作台旋律与交互音效由 `scripts/make-audio.py` 生成。战斗配乐 `assets/audio/battle.wav` 由 Stable Audio 3 文生音乐在 Stable Audio 免费档生成（132 BPM 器乐循环，免费档含商用授权），再经节拍裁切与等功率交叉淡化处理为 27.27 秒无缝循环；生成提示词与原始文件留存于 `music-candidates/`（不随包分发）。三套样机均有机械骨架；Blender 动作库和运行时姿态插值都读取 `assets/data/motion.json`。字体来源为 Gizlet 官方 Runtime v0.28.1，原始镜像 SHA-256：c2c14b58983a50df596b077407ddfe7a893f1b019d4c6c12a92b32669e9d9973。浏览器内的输入 SDK 是 Gizlet device-input v2.4.0 的原始发行模块，随附上游许可。

命名页的拼音输入法复用 gizlet/rayui v0.10.1 的 `src/ime.rs` 引擎（MIT，Copyright (c) 2026 gizlet）与标准中文拼音表 `assets/ime/zh.bin`；引擎源码见 `src/ime.rs`，词典与字体授权说明见 `assets/ime/NOTICES.txt`。
