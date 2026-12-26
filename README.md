# 机甲设计师

在工作台上拼装一台原创模型，在刻度试装台、纸盒货港或双层星轨展架检验自己的设计。支持离线单人 1v1、与 AI 僚机搭档的 2v2。四个实体槽可混装 24 个部件，再从六种大招中选一招，共有 7,776 种战斗配置；24 个自定义机位可分别命名。

## 开始游玩

打开游戏后默认选中「纸燕」。按 **Start** 直接试战；或用方向键选择任一槽位，按 **A** 进入部件架，上下预览造型、性能和 COST，A 装上、B 取消。工作台的「命名与保存」可以保留当前设计。机库支持载入、另存和删除；名字相同的设计也占独立机位。

在工作台按 **Select** 或选择「选择对战」，用左右选择赛制和地图。亲驾、僚机和对手均可分别选择，按 Y 重新抽取选中位置的机体。Start 出击。出战双方的装配都会点亮图鉴；赛后可以收藏喜欢的对手，一键按原阵容再战。

想先试手感，可以打开「武装」，选中一件后按 **Y** 试射。按 **A** 用主射、**R1** 用副射，靠近靶机按 **X** 挥斩；按 **Start** 返回部件架。准星呈珊瑚色表示目标在射程内且无遮挡，青绿表示射程外，灰色表示视线被挡住。

对战取得 **S 级（85 分起）** 可随机获得一种未收藏的涂装，直至集齐 14 款。结算页会展示奖励穿在出战机体上的效果。工作台的「外观涂装」可翻看色样；已收藏的款式可在转台上用 L/R 查看各面，按 A 装上。涂装不改变机体性能。

| 掌机 | 键盘默认键 | 对战动作 |
|---|---|---|
| 左摇杆／十字键 | 方向键／WASD | 移动，推杆幅度决定速度 |
| A / X / Y | Space 或 Enter 或 K / I / U | 主武装／近战／切换目标 |
| B | J 或 Backspace | 点按跳起、按住升空、快速双按喷射冲刺 |
| R1 / R2 | E / C | 副武装／释放已配备的大招 |
| L1 / L2 + 方向 | Q / Z + 方向 | 向正面格挡／侧步切断在途诱导 |
| Select / Start | O / P | 觉醒／暂停或继续 |

屏幕角色词盘可组合中文呼号，或逐个输入字母、数字、连字符；X 退格、Y 随机起名、Start 保存。系统菜单使用 FN。切换至其他窗口时，浏览器对战自动暂停。掌机存档位于应用专属的 `GIZLET_SAVE_DIR`，浏览器使用播放器存储；主存档损坏时读取备份。

## 战力与评级

在工作台选「大招」，上下翻看招式，按 **Y** 进入试招台。按 **R2** 对靶机释放，**Start** 返回选招页，**A** 正式配备。试招不写入战绩、图鉴或奖励；正式对战中，右下铭牌的印章和冷却刻度对应当前 R2 招式。大招和 Select 觉醒可分别使用。

两队各有 **6,000** 战力。机体被击坠时扣掉四件实体部件与一招大招的 COST 总和；余额不足一台整机时，复活耐久按剩余比例计算。例如 3,000 战力的一方损失 2,250 COST 机体后，余下 750，以三分之一耐久复活。战力归零即负，同时耗尽为平。180 秒到时比剩余战力，再比存活耐久比例。

结算页列出团队结果、个人有效贡献和战损控制，给本场 S／A／B／C 评级。保护僚机能计入贡献。图鉴只记录部件和设计，不保存机体历史胜率。

## 安装与本地运行

`dist/` 中的两个 `.gzl` 分别用于 Gizlet OS ARM64 与浏览器，共用同目录 `.gzla` 资源包。安装或转移时应保留共享资源包。从最终包展开的 `dist/web/` 可直接用本机 HTTP 服务游玩：

```sh
python3 -m http.server 4189 --bind 127.0.0.1 --directory dist/web
```

打开 `http://127.0.0.1:4189/`。键盘和手柄都由平台官方输入库处理。中文使用官方 Gizlet Sans，掌机优先使用 Runtime 所带字体；浏览器包内包含两种字重的离线字形子集。

## 构建与美术源文件

Rust 2024、raylib 6.0、gizlet-device-input v2.0.0；逻辑以 60 Hz 固定步长推进。构建需要 Rust 对应目标、Python 3.11+、CMake。掌机使用 Zig 0.15.2 和 Runtime 1 的 ARM64 raylib；浏览器使用 Emscripten。构建缓存由 `MECH_CACHE` 指定，默认放在系统临时目录。

```sh
scripts/dev.sh test
GIZLET_RAYLIB_LIB=/path/to/runtime-raylib scripts/arm.sh
EMSCRIPTEN_ROOT=/path/to/emscripten scripts/web.sh
python3 scripts/pack.py all
python3 scripts/pack.py verify
python3 scripts/pack.py install-web
```

Emscripten 为独立安装时设置 `EM_CONFIG` 指向它的配置。美术企划和游戏数值分别在 `design/视觉风格企划.md`、`design/数值企划.md`。六张参考图在 `art/references/`，生成材质原图在 `art/material-originals/`，可编辑的灰模与贴图工程在 `assets/blender/`。在具备 Blender 5.3、Pillow 和 fontTools 的环境可执行：

```sh
blender -b --factory-startup --python-exit-code 1 -P scripts/export-models.py -- white
python3 scripts/prepare-art.py
blender -b --factory-startup --python-exit-code 1 -P scripts/export-models.py -- paint
blender -b --factory-startup --python-exit-code 1 -P scripts/export-models.py -- lod
python3 scripts/prepare-fonts.py /path/to/runtime/share/fonts
python3 scripts/make-audio.py
```

验证用例与结果见 `VALIDATION.md`。素材和第三方组件来源见 `ASSETS.md`。

## 开发版发布

GitHub Actions 在推送到 `main` 时从源码构建掌机与浏览器包，校验资源并运行成品手柄和武装试射测试。通过后发布 GitHub 预发行版，并同步到 Gizlet 商店的 dev 频道。仓库中维护基础版本号；开发版的 `-dev.N` 由工作流生成。原创代码和素材的使用范围见 `LICENSE`。
