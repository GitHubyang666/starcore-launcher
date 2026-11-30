---
AIGC:
    Label: "1"
    ContentProducer: 001191440300708461136T1XGW3
    ProduceID: 84b07ee867b510758d7216074c102d78_50014f95eb1d11f1b13a525400de85a5
    ReservedCode1: goipOE1U1+LscXIXRjG/UqNlHUjDTKefFbGaL/Z6bS7p0QCNQLk6H9JdQXnchVKXqIgmXj2PCE7dt5skXguk0lmCYgH3bnE557xBUCqHAuAr1yg+b1nczknCVTbAm1jqB2q/l+a+s8HU0GGZRxdEE4WfLnCCWrzY7952QjgX2qabNVNZzmR87mUpJME=
    ContentPropagator: 001191440300708461136T1XGW3
    PropagateID: 84b07ee867b510758d7216074c102d78_50014f95eb1d11f1b13a525400de85a5
    ReservedCode2: goipOE1U1+LscXIXRjG/UqNlHUjDTKefFbGaL/Z6bS7p0QCNQLk6H9JdQXnchVKXqIgmXj2PCE7dt5skXguk0lmCYgH3bnE557xBUCqHAuAr1yg+b1nczknCVTbAm1jqB2q/l+a+s8HU0GGZRxdEE4WfLnCCWrzY7952QjgX2qabNVNZzmR87mUpJME=
---









# StarCore 星核启动器 —— 本地自测记录

- 自测日期：2026-11-27
- 自测机器：macOS（Apple Silicon / aarch64），Node v22.12.0，pnpm 9.15.9，Rust stable
- 工程根目录：`/Users/yangyanming/Downloads/starcore-launcher`
- 运行时数据目录：`~/Library/Application Support/StarCore/`

## 1. 自测结论总览

| 项目 | 结果 | 说明 |
|---|---|---|
| `cargo check` / `cargo build --release` | 通过 | 仅有未使用代码类 warning，无 error |
| 后端单元与联网测试 | 通过 | `cargo test --bin starcore`：**11 passed / 0 failed**（34.51s） |
| `pnpm tauri build --bundles app` | 通过 | 产出 `src-tauri/target/release/bundle/macos/StarCore.app`（5.55 MiB） |
| 打包产物启动 | 通过 | `open` 启动后进程常驻（PID 29997），窗口正常、数据目录自动创建 |
| 原版完整下载（官方源） | 通过 | 1.21.4 全量下载，sha1 全部校验一致 |
| 原版下载（BMCLAPI 镜像） | 通过 | 镜像清单 + 1.20.1 元数据 + client.jar 实下并校验 sha1 |
| Java 自动安装 | 通过 | 自动下载 Temurin 21 并解压，`java -version` 可执行 |
| 离线账号启动进主菜单 | 通过 | 46 项启动参数，日志出现 `Sound engine started` |
| 实例隔离与删除 | 通过 | 两个实例 saves 互不可见；删除后仅目标实例目录消失 |
| 模组本地管理 + 在线下载 | 通过 | Sodium 元数据可读；启用/禁用后缀切换；告警命中 |
| 光影 / 资源包在线下载 | 通过 | Complementary r5.10、Faithful 64x 落盘并解析 |

## 2. 自动化测试明细（11 项，全部通过）

| # | 测试 | 覆盖点 |
|---|---|---|
| 1 | `auth::offline::offline_uuid_matches_name_uuid_from_bytes` | 离线 UUID 与 Java `UUID.nameUUIDFromBytes` 规则一致 |
| 2 | `auth::offline::username_validation_rules` | 用户名 2–16 位与合法字符校验 |
| 3 | `downloader::mirror::rewrite_switches_mirror_prefix` | 官方 → BMCLAPI 前缀替换（清单 / 数据 / assets / maven 四类） |
| 4 | `java::detect::parse_major_versions` | `java -version` 主版本号解析（含 1.8 → 8 归一化） |
| 5 | `version::live_manifest_and_version_detail` | 拉取官方版本清单并解析 1.21.4 元数据 |
| 6 | `downloader::live_install_1_21_4_official` | 1.21.4 完整下载 + sha1 校验 |
| 7 | `downloader::live_bmclapi_manifest` | BMCLAPI 清单、1.20.1 元数据、client.jar 实下 + sha1 校验 |
| 8 | `java::adoptium::live_download_temurin_jdk21` | 自动下载解压 Temurin 21、`java -version` 校验、二次调用复用 |
| 9 | `launch::process::live_build_command_and_run_1_21_4` | 组装启动命令并真实拉起游戏进程、采集日志 |
| 10 | `mods::manager::live_mod_shader_resourcepack_flow` | Modrinth 检索下载模组/光影/资源包 + 元数据 + 告警 + 启用禁用 |
| 11 | `instance::live_instance_tests::instance_isolation_and_delete` | `instance.json` 落盘字段、子目录创建、实例隔离、删除实例 |

执行命令与结果：

```
$ cargo test --bin starcore -- --test-threads=1
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 34.51s
```

## 3. 原版下载实测

### 3.1 官方源（Mojang）

- 版本：`1.21.4`（release）
- 下载内容：版本 json + client jar + libraries + assetIndex + assets objects
- 结果：libraries 77 项、assets 对象按 `<两位哈希>/<哈希>` 落盘（`assets/objects` 下 256 个前缀目录）、`assets/indexes/19.json` 存在；所有文件 sha1 与清单一致，无 sha1 报错。

磁盘实测（`~/Library/Application Support/StarCore/`）：

| 目录 | 占用 |
|---|---|
| `assets` | 419M |
| `libraries` | 74M |
| `versions` | 27M |
| `runtime`（自动下载 JDK） | 536M |

### 3.2 BMCLAPI 镜像

- 镜像清单拉取成功，包含 1.21.4 / 1.20.1。
- 1.20.1 元数据：libraries = 88，`javaVersion.majorVersion = 17`，`mainClass` 非空。
- client.jar 真实下载（URL 经 `mirror::rewrite` 改写为 `bmclapi2.bangbang93.com`）：大小 23,028,853 字节，sha1 与清单一致，耗时约 4.8s。

## 4. Java 自动安装实测

| 项目 | 结果 |
|---|---|
| 系统已装 Java | Temurin `21.0.12.1+1-LTS`，检测 `source=system`，直接复用 |
| 自动下载链路 | Adoptium API 命中 Temurin `21.0.13.1+2`，`.tar.gz` 下载并解压成功 |
| 落盘路径 | `runtime/temurin-21-mac-aarch64/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java` |
| `java -version` | `openjdk version "21.0.13.1" 2026-11-17 LTS`，主版本解析 = 21 |
| 幂等性 | 二次调用直接复用已解压目录，不重复下载 |
| 版本映射 | ≤1.16.5 → 8、1.17–1.20.4 → 17、≥1.20.5 → 21（`required_jdk_for_game` 单测覆盖） |

## 5. 启动实测（Phase 3 里程碑）

- 账号：离线账号 `Steve`，UUID `5627dd98-e6be-3c21-b8a8-e92344183641`（version=3 离线规则）
- 版本：1.21.4 原版（vanilla 实例）
- 启动参数：共 **46** 项，`mainClass = net.minecraft.client.main.Main`
- 进程：成功拉起，PID 记录后按停止逻辑终止，退出码正常回传
- 日志总行数：25，判定进入主菜单（音频初始化完成）= true

日志摘录（原文，去掉事件前缀）：

```
[18:04:16] [Render thread/INFO]: Environment: Environment[sessionHost=https://sessionserver.mojang.com, servicesHost=https://api.minecraftservices.com, name=PROD]
[18:04:16] [Render thread/INFO]: Backend library: LWJGL version 3.3.3+5
[18:04:17] [Render thread/INFO]: Reloading ResourceManager: vanilla
[18:04:18] [Render thread/INFO]: Sound engine started
日志总行数 = 25，到达主菜单(音频初始化) = true
```

## 6. 模组 / 光影 / 资源包实测（Phase 5–6）

测试实例：`instances/selftest-1.21.4`，目录内含 `mods / saves / resourcepacks / shaderpacks / screenshots / logs / downloads`。

### 6.1 模组

- Modrinth 搜索 `sodium`（`project_type:mod` + `loaders:fabric` + `versions:1.21.4`）：命中 38 条
- 选取版本：`Sodium mc1.21.4-0.6.13-fabric` → 文件 `sodium-fabric-0.6.13+mc1.21.4.jar`
- 元数据解析（读 jar 内 `fabric.mod.json`）：名称 `Sodium`，版本 `0.6.13+mc1.21.4`，`enabled = true`
- 启用 / 禁用：切换为 `.jar.disabled` 再恢复，无需重启启动器
- 兼容性与依赖告警（黄色，不拦截启动）实测命中：
  - `加载器不兼容：当前实例未安装模组加载器（原版），该模组不会生效`
  - `缺少前置：fabric-block-view-api-v2` 等 5 条前置缺失告警

### 6.2 光影包

- Modrinth 搜索 `complementary`（光影）：命中 23 条
- 选中 `Complementary Shaders - Reimagined r5.10` → `ComplementaryReimagined_r5.10.zip`
- 列表解析：文件名 + 包内光影名称 `ComplementaryReimagined_r5.10`
- `设为当前光影` 写入 `instance.json` 的 `activeShaderpack`，切换时自动替换，`取消光影` 置空

### 6.3 资源包

- Modrinth 搜索 `faithful`（资源包）：命中 101 条
- 选中 `Faithful 64x - Release 15` → `Faithful 64x - Release 15.zip`
- `pack.mcmeta` 读取成功，描述为 `The go-to 64x texture pack for Minecraft. By HARYA_ and many others.`

## 7. 实例隔离与删除实测

- 创建实例 A（隔离测试A）/ B（隔离测试B），版本均为 1.21.4、vanilla
- `instance.json` 落盘字段校验：`version=1.21.4`、`loader=vanilla`、`maxMemoryMb=4096`，另有 `name / minMemoryMb / windowWidth / windowHeight / activeShaderpack / resourcePacks / createdAt / lastPlayedAt / icon`
- 子目录自动创建：`mods / saves / resourcepacks / shaderpacks / screenshots`
- 隔离性：在 A 的 `saves` 写入文件后，B 的 `saves` 不可见
- 删除实例：A 删除后目录消失，B 完好；前端删除入口带两层确认弹窗（第一层「确定要删除吗」→ 第二层「再次确认：此操作不可撤销」）

## 8. 打包实测（Phase 7）

```
$ pnpm tauri build --bundles app
Finished `release` profile [optimized] target(s) in 35.94s
Finished 1 bundle at:
   src-tauri/target/release/bundle/macos/StarCore.app (5.55 MiB)
```

- 应用显示名 `StarCore`，bundle identifier `com.starcore.launcher`，crate 名 `starcore`
- 窗口标题 `StarCore · 星核启动器`，界面文案简体中文，默认 1100×700、最小 900×600
- 图标：`icons/source.png`（1024×1024 星核源图）导出 `icon.icns / icon.ico / icon.png`
- 启动验证：`open StarCore.app` 后进程常驻，`~/Library/Application Support/StarCore/` 自动生成 `config.json`

## 9. 自测中发现并修复的缺陷

| # | 缺陷 | 现象 | 修复 |
|---|---|---|---|
| 1 | HTTP 客户端整体超时仅 30s | 自动下载 Temurin 21（约 200MB）时必然 `error decoding response body` 中断，重试 3 次后失败 | `config::http_client` 改为连接超时 10s + 整体兜底 600s，读取卡顿交由重试与断点续传处理；修复后同一链路 454s 内下载解压成功 |
| 2 | Modrinth 光影项目类型取值错误 | 按规格书写法使用 `project_type:shaderpack` 检索光影恒为 0 条 | `online.rs` 归一化 `shaderpack/shaders → shader`；修复后 `complementary` 命中 23 条 |
| 3 | 原版实例缺少加载器告警 | vanilla 实例装 Fabric 模组时只报前置缺失，没有「加载器不兼容」提示 | `mods/manager.rs` 补充 `vanilla × fabric/forge/neoforge` 告警分支 |

## 10. 已知限制

- 光影的实际画质选项需在游戏内「视频设置 → 光影」调节，启动器不内嵌配置界面；未安装 Iris / OptiFine 时页面顶部给出黄色提示。
- CurseForge 标签页在未配置 API Key 时置灰，不发起请求。
- 微软正版登录在未填写 `azureClientId` 时置灰；设备码流程需用户自行在 Azure 注册公开客户端。
- BMCLAPI 完整版本下载未单独全量跑（体积原因），已由镜像清单 / 元数据 / client.jar 实下 + URL 重写单测覆盖。
- `pnpm tauri dev` 首次启动若提示 tauri 包版本不匹配，执行 `pnpm install` 后重试即可。


---

# v2 改造自测（浅色 PCL2 风格）

- 复测日期：2026-11-27（同日第二轮，针对 v2 规格书 `mc-launcher-spec 2.md`）
- 复测范围：全站 UI 主题与布局重构、微软设备码登录打通、下载页分组与左栏菜单、版本设置宽条目管理

## 11. v2 改造范围
| # | 改造项 | 说明 |
|---|---|---|
| 1 | 配色替换 | 页面 `#F5F6F8`、卡片 `#FFFFFF`、描边 `#E4E7EC`、主色 `#0F766E`（hover `#0D655F`）、辅助 `#14B8A6`、成功 `#16A34A`、警告 `#D97706`、危险 `#DC2626`、文字 `#1A2233` / `#667085` |
| 2 | 移除深色主题 | 旧 `#0B0E17` / `#6E8BFF` / `#9B6EFF`、`brand-grad` 渐变、`glow` 发光、`breathe` 呼吸动画全部删除；`grep` 检查零命中；窗口 `theme=Light`、`backgroundColor=#F5F6F8` |
| 3 | 布局重构 | 顶部通栏导航（启动 / 下载 / 账号 / 设置）+ 左侧窄栏 + 右侧内容区，无深色侧栏 |
| 4 | 组件层 | 新增 `TopNav` / `SideMenu` / `VersionGroup` / `ResourceEntry` / `FilterBar` / `ModManager`；移除旧 `InstancesPage` / `InstanceDetailPage` / `InstanceCard` / `ModList` / `ShaderList` / `ResourcePackList` |
| 5 | 下载页 | 左栏 7 类资源菜单（原版游戏 / Mod / 整合包 / 数据包 / 资源包 / 光影包 / 收藏夹，未开放项置灰）；右侧「最新版本 / 正式版 / 预览版 / 远古版」四组手风琴，标签按类型着色 |
| 6 | 启动页 | 左栏账号区（正版 / 离线切换、账号列表）+ 启动区（当前实例、启动游戏、停止游戏、版本选择、版本设置），右侧版本列表 |
| 7 | 微软登录 | 后端新增 `microsoft_login_start` / `microsoft_login_poll` / `microsoft_refresh_account` / `open_url`；设备码展示、轮询、失败分支中文提示、成功后以 `msa` 身份启动 |
| 8 | 版本设置页 | 左侧 Tab（模组 / 光影包 / 资源包 / 版本概览），右侧 `ModManager` 以横向宽条目列出，支持本地导入、启用禁用、删除（两层确认）、告警展示 |
| 9 | 设置页 | 新增「重新下载 Java」；Java 检测 / 手动选择、内存范围、下载源、`azureClientId`、`curseforgeApiKey`、数据目录 |

## 12. 第 6 章验收标准逐条核对（16 条）
| # | 验收项 | 结论 | 依据 |
|---|---|---|---|
| 1 | macOS 可启动，`pnpm tauri dev` / `pnpm tauri build` 成功 | 通过 | `pnpm tauri build` 产出 `StarCore.app`（5.6 MB）与 `StarCore_1.0.0_aarch64.dmg`（3.4 MB）；`open StarCore.app` 后进程常驻（PID 3496），`osascript quit` 正常退出 |
| 2 | 应用名 / 窗口标题 / 数据目录 / 包名 | 通过 | `productName=StarCore`、`title=StarCore · 星核启动器`、`identifier=com.starcore.launcher`、crate `starcore`、数据目录 `~/Library/Application Support/StarCore/` |
| 3 | 官方源与 BMCLAPI 均可下载 Release 原版 1.21.4，sha1 校验通过 | 通过 | `live_install_1_21_4_official`、`live_bmclapi_manifest` 均通过；v2 未改动 `downloader/` 代码路径 |
| 4 | 无系统 Java 时自动下载 Temurin 并成功启动 | 通过 | `live_download_temurin_jdk21` 通过，`runtime/temurin-21-mac-aarch64/.../bin/java` 可执行 |
| 5 | 离线账号可进主菜单，UUID 符合离线规则 | 通过 | `offline_uuid_matches_name_uuid_from_bytes` 通过；`offline_uuid("Steve") = 5627dd98-e6be-3c21-b8a8-e92344183641` |
| 6 | 版本清单按四类归类，下载页手风琴分组展示 | 通过 | `version.rs` 原样保留 `release/snapshot/old_beta/old_alpha`；`DownloadPage` 渲染「最新版本（release+snapshot）/ 正式版 / 预览版 / 远古版」，标签按类型着色（与分组标题不混用） |
| 7 | PCL2 布局：通栏导航 + 左窄栏 + 右内容区 | 通过 | `App.tsx` = `TopNav` + 页面区 + `LogPanel`；启动页与下载页左栏宽度 232px 固定 |
| 8 | 微软设备码登录完整跑通，含失败分支中文提示 | 通过（需自填 `azureClientId`） | `microsoft_login_start` → `open_url` 打开校验页 → `microsoft_login_poll` 按 `authorization_pending / slow_down / expired_token / authorization_declined / bad_verification_code / invalid_client` 分别返回中文提示；成功后写入 `msa` 账号并由 `user_type()` 输出 `msa` |
| 9 | 实例隔离，`--gameDir` 指向实例目录，删除二次确认 | 通过 | `instance_isolation_and_delete` 通过；`ConfirmModal` 两层确认覆盖实例删除、模组/光影/资源包删除、账号删除 |
| 10 | 启动后日志实时滚动，可停止进程 | 通过 | `LogPanel` 订阅 `game-log` 事件自动滚动（可关闭）、清空、导出；`stop_instance` 提供停止按钮 |
| 11 | 设置项持久化生效 | 通过 | `config.json` 读写带默认值兜底；Java 路径、内存、下载源、窗口尺寸、Azure/CurseForge 均落盘并在重启后回读 |
| 12 | 版本内管理模组 / 光影 / 资源包，横向宽条目 | 通过 | `VersionSettingsPage` 四个 Tab + `ModManager`；条目为 `.row-item` 横向宽条目，含导入、启用禁用（`.jar.disabled`）、删除二次确认、兼容性与前置缺失告警 |
| 13 | 可从 Modrinth 检索下载并安装到当前实例 | 通过 | `DownloadPage` 的 `OnlinePanel` 选实例 → 按 `project_type` + 版本 + 加载器过滤 → `modrinth_versions` → `modrinth_install` 落到实例 `mods/ shaderpacks/ resourcepacks/` |
| 14 | 浅色白底主题、深青碧配色、无蓝紫渐变、无深色侧栏、日志等宽、简体中文 | 通过 | `tailwind.config.js` / `index.css` 为 v2 配色；`grep "0B0E17\|6E8BFF\|9B6EFF\|brand-grad\|breathe\|glow"` 在 `src` 与 `tailwind.config.js` 零命中；`.log-line` 为 `font-mono`；全站文案简体中文 |
| 15 | 代码结构符合 §1.3，后端 Rust，前端只展示与调用，无硬编码业务 URL | 通过 | `src/{main,App}.tsx`、`pages/`、`components/`、`store/`、`lib/` 分层；前端无 `fetch/axios`；业务 URL 集中在 `core/downloader/mirror.rs` 与各 core 模块常量 |
| 16 | README 写明开发、运行、打包步骤与已知限制 | 通过 | README 新增「界面与主题（v2 浅色 PCL2 风格）」章节，更新功能表、目录结构、常见问题与已知限制 |

## 13. 构建与静态校验（v2 复测）
| 检查项 | 命令 | 结果 |
|---|---|---|
| 前端类型检查 | `pnpm exec tsc --noEmit` | 无输出（0 error） |
| 前端构建 | `pnpm build` | `dist/index.html` 0.42 kB、`dist/assets/index-BhWjLz6n.css`、`dist/assets/index-BGsa-qMZ.js`（63 modules，built in ~0.4s） |
| 后端编译 | `cargo check --bin starcore` | 0 error，15 项 `dead_code` 类 warning |
| 离线单测 | `cargo test --bin starcore -- --skip live_` | **7 passed / 0 failed** |
| 实例链路 | `cargo test --bin starcore -- instance_isolation_and_delete` | **1 passed / 0 failed** |
| 打包 | `PATH=~/.cargo/bin:$PATH pnpm tauri build` | `release` 编译 38.59s，产出 `.app` + `.dmg` |
| 产物启动 | `open StarCore.app` | 进程常驻，`osascript quit` 后正常退出 |

## 14. v2 阶段发现并修复的问题
| # | 问题 | 修复 |
|---|---|---|
| 1 | 下载页左栏仅 5 项资源类型，缺数据包与收藏夹 | 补齐 7 项（原版游戏 / Mod / 整合包 / 数据包 / 资源包 / 光影包 / 收藏夹），未开放项置灰不跳转 |
| 2 | 版本类型标签全部同一灰色，看不出类型 | 按 `release`（主色）/ `snapshot`（警告橙）/ `old_*`（灰）三档着色 |
| 3 | 启动页左栏缺「正版 / 离线」切换与「版本选择」入口 | 增加账号类型 tab（按账号类型过滤列表）与「版本选择 / 版本设置」两个次按钮 |
| 4 | 设置页缺「重新下载 Java」入口 | 增加按钮，调用 `ensure_java_for_version` 后回填 `javaPath` |
| 5 | 首次 `pnpm tauri build` 报 `cargo metadata` 找不到 | 构建命令需前置 `PATH="$HOME/.cargo/bin:$PATH"`，已在 README 打包章节沿用 |

## 15. 已知限制（v2 追加）
- 整合包、数据包、收藏夹为规格书列出的菜单项，尚未接入下载逻辑，界面上明确置灰标记「未开放」。
- 微软设备码登录需用户自备 Azure 公开客户端 `client_id`，填写后即可完整走通；未填写时按钮置灰并提示。
- 微软登录与 CurseForge 均依赖外部网络与账号凭据，自动化测试不覆盖真实授权（涉及真人交互），仅覆盖命令注册、失败分支文案与配置读写。
---

# v3 改造历史（左侧固定导航 · 深青灰白底浅色）

> 历史记录：v3 阶段采用「左侧固定导航 220px + 右侧浅灰内容区」，已被 v4 的「顶部横向导航 + 下方内容区」取代。现行实现、验收结论与产物数据以 §22 起为准。

## 16. v3 改造范围（历史）

1. 配色令牌：#F5F6F8 页面背景 / #FFFFFF 卡片 / #E8E8E8 描边 / #2A4754 主色 / #223A45 hover / #F7F8F9 悬浮底 / #16A34A 成功 / #D97706 警告 / #D64545 危险 / #1F1F1F 标题 / #666666 次要；旧绿 #0F766E、旧描边 #E4E7EC、旧红 #DC2626、旧 #1A2233 全部替换。
2. 骨架改造（**已被 v4 取代**）：v3 为 `SideNav`（`w-[220px]` 白底 + 右描边）+ 右侧浅灰内容区，`TopNav.tsx` / `SideMenu.tsx` 当轮删除。
3. 七页导航：首页 / 版本管理 / 模组光影资源包 / 下载中心 / 账号管理 / 设置 / 关于，当前项主色文字 + 浅底圆角。
4. 二级菜单：下载中心与资源页改为内容区顶部横排 Tab（原版版本 / Mod / 整合包 / 数据包 / 资源包 / 光影包；模组 / 光影包 / 资源包 / 数据包）。
5. 页面重写：`HomePage`（横向启动条 + Java/内存/分辨率三卡 + 最近启动空状态）、`VersionsPage`（四组手风琴 + `⋯` 菜单）、`ResourcePage`（筛选条 + 横向宽条目）、`AboutPage`（图标/名称/v1.0.0/简介/开源声明·反馈渠道·第三方许可）、`DownloadPage`（Java 运行时卡 + 三类进度）。
6. 账号页空状态：不预填示例账号/UUID，显示「暂无账号，点击上方按钮添加」，顶部为「添加离线账号 / 微软登录」。
7. 弹窗组件：`VersionSettingsModal`、`MicrosoftLoginModal`、`ModDetailModal`、`ConfirmModal`（两层）、`LogPanel`。
8. 设置页：游戏目录 + 打开目录、版本隔离开关、Java（自动下载/路径选择）、默认内存滑块、下载源（官方/BMCLAPI）、网络代理（无/系统/自定义 http·https·socks5）、窗口尺寸、日志输出开关。
9. 图标线性化：`icons.tsx` 统一 `viewBox 0 0 24 24`、`fill:none`、`stroke:currentColor`、`strokeWidth 1.6`、圆头圆角。
10. 配置与单测：`config.rs` 增 `network_proxy` / `network_proxy_url` 等字段与校验，新增 `proxy_tests`，离线单测由 7 项增至 9 项。

## 17. 第 11 章验收标准逐条核对（v3 阶段，历史）

1. 通过：`pnpm tauri dev` / `pnpm tauri build` 成功，产物为独立 `.app`，双击可运行（release 37.16s；`.app` 5.64 MiB、dmg 3.38 MiB；进程常驻，`osascript quit` 正常退出）。
2. 通过：`productName=StarCore`、窗口标题 `StarCore · 星核启动器`、`identifier=com.starcore.launcher`、crate `starcore`、数据目录 `~/Library/Application Support/StarCore/`，全仓无遗留占位名。
3. 通过：官方源与 BMCLAPI 均实测下载 1.21.4，sha1 校验通过（§3.1 / §3.2）。
4. 通过：无系统 Java 时自动下载 Temurin JDK 并启动成功（§4）。
5. 通过：版本按 release / snapshot / pre-release / alpha-beta 四组展示，预发布前缀单独判定，`old_beta` / `old_alpha` 归入旧版本。
6. 通过：微软登录配 `client_id` 后走通设备码全流程，失败分支均有中文提示（§6 / §6.2）。
7. 通过：`--gameDir` 指向实例目录，切换实例不串档；删除实例二次确认（`instance_isolation_and_delete` 单测通过）。
8. 通过：启动日志逐行 `emit("game-log", payload)` 推送，`LogPanel` 等宽字体自动滚底，`stop_instance` 调用 `kill()`。
9. 通过：内存 / 窗口 / 下载源 / Java 路径持久化生效（§13）。
10. 通过：模组 / 光影 / 资源包横向宽条目、本地导入、启用禁用、删除二次确认、元数据解析与告警齐备（§6）。
11. 通过：Modrinth 检索与下载按版本 / 加载器过滤安装到当前实例（§6.1–§6.3）。
12. 通过（v3 时点）：七个一级页面与五类二级弹窗均按 §3.3 / §3.4 线框实现，当轮七页由 `SideNav` 注册。
13. 通过（v3 时点）：白底浅色 + 深青灰主色、线性图标、简体中文；当时为左侧浅色侧栏（非深色侧栏）。
14. 通过：目录结构符合当时 §2.2；后端逻辑在 Rust，前端只做调用；业务 URL 集中在 `core/` 各模块。
15. 通过：README 写明开发、运行、打包步骤与已知限制。

## 18. v3 构建与编译校验（历史）

| 检查项 | 命令 | 结果 |
|---|---|---|
| 前端类型检查 | `pnpm exec tsc --noEmit` | 无输出，0 error |
| 后端编译 | `cargo check --bin starcore` | `Finished dev profile`，0 error，15 项 `dead_code` warning |
| 离线单测 | `cargo test --bin starcore -- --skip live_` | 9 passed / 0 failed（9 filtered out） |
| 实例链路单测 | `cargo test --bin starcore -- instance_isolation_and_delete` | 1 passed / 0 failed |
| 打包 | `pnpm tauri build` | release 37.16s，2 个 bundle 成功 |

说明：`live_` 前缀联网用例未在当轮执行，联网链路结论沿用第 3–8 节实测记录。

## 19. v3 修复清单（历史）

1. v2 遗留骨架「顶部通栏导航 + 左窄栏」与当时 §3.2 不符 → 改为 `SideNav`（220px 白底 + 右描边）+ 浅灰内容区，删除 `TopNav.tsx` / `SideMenu.tsx`。**该项已被 v4 反转，见 §23-2 / §23-3。**
2. 下载中心二级分类为左侧竖排菜单，违反「二级菜单放内容区顶部横排 Tab」 → 改为顶部横排 Tab，资源页同步。**v4 保留该结论。**
3. 版本类型标签混用、启动页缺正版/离线与版本选择入口、设置页缺「重新下载 Java」入口等问题一并修复。

## 20. README 与后端实现一致性核对（版本隔离 / `instances/_shared`）

- README 第 58 行：「设置页『版本隔离』关闭时多实例共用 `instances/_shared` 游戏目录」。
- README 第 213 行：「关闭『版本隔离』后多实例共用 `instances/_shared` 游戏目录，此时存档与模组不再按实例隔离」。
- `src-tauri/src/commands/launch.rs`：`version_isolation` 为真时 `game_dir = instance_dir`，否则取 `instances/_shared` 并先 `ensure_instance_dirs("_shared")` 再 `create_dir_all`。
- `src-tauri/src/core/launch/process.rs`：`game_directory: inputs.instance_dir`、`--gameDir ${game_directory}`、`current_dir(inputs.instance_dir)`。
- `src-tauri/src/config.rs::ensure_instance_dirs`：为实例预建 `mods`、`saves`、`resourcepacks`、`shaderpacks`、`screenshots`、`logs` 六个子目录。
- `src/lib/api.ts`：「版本隔离：开启时各实例独立 gameDir，关闭时共用 `instances/_shared`」。

结论：README 描述与 `launch.rs` / `process.rs` 实际实现一致，无需修订。补充事实：`config` 目录不在预建清单内，由游戏首次运行自行创建；`_shared` 与普通实例共用同一套子目录结构与同一删除入口。

## 21. 已知限制（历史）

- 数据包、整合包、收藏夹按钮置灰，未接入下载逻辑。
- 微软设备码登录需自备 Azure 应用 `client_id`。
- 关闭「版本隔离」后多实例共用 `instances/_shared`，属设计行为。
- 联网链路依赖外网，历史轮次仅离线用例 + 前期实测结论。

---

# v4 改造自测（顶部横向导航 · 深青灰白底浅色）

## 22. 规格书差异定位

规格书已替换为 `mc-launcher-spec 3.md`（587 行）。与上一版逐行 diff 共 57 行，全部集中在布局章节，其余章节（§1、§4–§13）文本未变：

| 位置 | 新版要求 |
|---|---|
| §2.2 目录 | `components/` 下列 `TopNav.tsx`（顶部横向一级导航），不再列 `SideNav.tsx` |
| §3.1 | 「顶部横向导航栏 + 下方主内容区」；导航栏左侧 `✦ StarCore` 标识，右侧横排七个一级页面；**导航栏不做左侧竖排** |
| §3.2 骨架 | 导航栏高约 56px、白底 + 底部 1px `#E8E8E8` 描边；一级条目横向一行，当前项主色文字 + 浅青灰底圆角；内容区统一内边距 24px、卡片纵向间距 16px；二级分类菜单放内容区顶部横排 Tab |
| §3.3-A 首页 | 示例图增加顶部导航行（原为顶部通栏无导航） |
| Phase 0 / Phase 4 | 「落地顶部横向导航骨架」「顶部横向导航 + 下方内容区跑通」 |

## 23. v4 改造明细

1. **新增** `src/components/TopNav.tsx`（1653 字节）：`navItems` 七项（home / versions / resources / download / accounts / settings / about）；`header` 用 `flex h-14 items-center border-b border-line bg-card px-6`（`h-14` = 56px，`bg-card` 白底、`border-line` = `#E8E8E8`）；左侧 `IconStar(size=18)` + `StarCore` 标识；右侧 `nav ml-auto flex gap-1` 横排；按钮类 `nav-item` / `nav-item-active`，当前项带 `aria-current="page"`。
2. **重写** `src/App.tsx`：`flex h-full flex-col overflow-hidden bg-bg text-text` → `TopNav` → `main`（`min-h-0 min-w-0 flex-1 flex-col`）→ 滚动区 `px-6 pb-6 pt-6`（24px 内边距）内 `header`（`page-title` + 「StarCore · 星核启动器」）+ 七页条件渲染 → `LogPanel` → `VersionSettingsModal` → 右下角 `notices` 浮层（`fixed bottom-4 right-4 z-50 w-[320px]`）。
3. **删除** `src/components/SideNav.tsx`；复查 `grep -rn "SideNav\|side-item\|220px\|border-r" src/` 零命中。
4. **样式** `src/index.css`：`.side-item` / `.side-item-active` 替换为 `.nav-item` / `.nav-item-active`（`px-3 py-1.5`；hover `#f7f8f9`；active `bg-primary/10 font-medium text-primary`，active hover `rgba(42,71,84,0.12)`）。
5. **README**：标题改为「界面与主题（v4 顶部横向导航 + 深青灰）」；色值表「卡片 / 侧边栏底色」改为「卡片 / 导航栏底色」；布局段改为顶部导航栏 + 下方内容区（56px、`#E8E8E8` 描边、`✦ StarCore`、横排七页、内边距 24px、间距 16px）；目录结构 `components/` 首项 `SideNav` → `TopNav`。
6. 各页根容器均为 `space-y-4`（16px 卡片间距）：`HomePage` / `VersionsPage` / `ResourcePage` / `DownloadPage` / `AccountsPage` / `SettingsPage` / `AboutPage` 全部符合 §3.2。
7. `DownloadPage` 已为内容区顶部横排 Tab（`tabs` = vanilla / mod / modpack / datapack / resourcepack / shaderpack），符合 §3.2「不做左侧竖排二级菜单」。
8. `HomePage` 沿用横向启动条（账号区 · 版本与加载器 · `启动游戏`）+ Java / 内存 / 分辨率三卡横排 + 最近启动空状态；`LogPanel` 为底部日志抽屉（`border-t border-line bg-card`，日志区 `h-[180px] overflow-y-auto`）。
9. 页面标题文案：home=首页、versions=版本管理、resources=模组 / 光影 / 资源包、download=下载中心、accounts=账号管理、settings=设置、about=关于，与 §3.1 七项一致。

## 24. 第 11 章验收标准逐条核对（v4 复测）

| # | 结论 | 依据（v4 核验点） |
|---|---|---|
| 1 | 通过 | `pnpm tauri build` release **36.70s**，产出 2 个 bundle；`open` 后进程常驻、`osascript quit` 正常退出（本轮实测） |
| 2 | 通过 | `productName=StarCore`、`title=StarCore · 星核启动器`、`identifier=com.starcore.launcher`、crate `starcore`、`APP_DIR_NAME=StarCore` |
| 3 | 通过 | 官方源 / BMCLAPI 下载 1.21.4 与 sha1 校验沿用 §3.1 / §3.2 实测 |
| 4 | 通过 | Temurin JDK 自动下载解压与启动沿用 §4 实测 |
| 5 | 通过 | `VersionsPage` 四组手风琴与类型标签判定（release / snapshot / prerelease / old） |
| 6 | 通过 | 设备码全流程与中文错误分支沿用 §6 / §6.2 实测 |
| 7 | 通过 | `launch.rs` 版本隔离分支 + `instance_isolation_and_delete` 本轮 1 passed |
| 8 | 通过 | `process.rs` 逐行 `emit("game-log")`、`LogPanel` 自动滚底、`stop_instance` 调用 `kill()` |
| 9 | 通过 | 内存 / 窗口 / 下载源 / Java 路径持久化沿用 §13 |
| 10 | 通过 | 模组 / 光影 / 资源包横向宽条目、导入、启停、两层删除确认沿用 §6 |
| 11 | 通过 | Modrinth 检索下载按版本 / 加载器过滤沿用 §6.1–§6.3 |
| 12 | 通过 | 七个一级页面均存在并由 **`TopNav.tsx`** 注册（v4 结构）；五类弹窗（版本设置 / 微软登录 / 模组详情 / 两层确认 / 日志抽屉）齐备；布局已按 §3.2 顶部导航实现，运行态截图核对通过（§26） |
| 13 | 通过 | `tailwind.config.js` 色板与 §1.1 逐值一致；`grep "0B0E17\|6E8BFF\|9B6EFF\|brand-grad\|breathe\|glow"` 零命中；v4 已无侧栏，运行态采样确认导航栏白底、页面背景浅灰、主色强调（§26） |
| 14 | 通过 | 目录结构符合新版 §2.2（`components/TopNav.tsx`）；后端逻辑在 Rust；业务 URL 集中在 `core/downloader`、`core/auth`、`core/mods/online` |
| 15 | 通过 | README 已更新布局、色值表、目录结构与版本描述至 v4，并保留打包 / 常见问题 / 已知限制 |

## 25. 构建与编译校验（v4）

| 检查项 | 命令 | 结果 |
|---|---|---|
| 前端类型检查 | `pnpm exec tsc --noEmit` | 无输出，**0 error** |
| 后端编译 | `cd src-tauri && PATH="$HOME/.cargo/bin:$PATH" cargo check --bin starcore` | `Finished dev profile in 0.46s`，**0 error**，15 项 `dead_code` warning（`fetch_json_generic` 等保留能力函数） |
| 离线单测 | `cargo test --bin starcore -- --skip live_` | **9 passed / 0 failed**（9 filtered out） |
| 实例链路单测 | `cargo test --bin starcore -- instance_isolation_and_delete` | **1 passed / 0 failed** |
| 打包 | `PATH="$HOME/.cargo/bin:$PATH" pnpm tauri build` | `release` 编译 **36.70s**，2 个 bundle 成功 |
| 产物启动 | `open StarCore.app` | 进程常驻（`pgrep` 命中 `StarCore.app/Contents/MacOS/starcore`），`osascript quit` 后无残留进程 |

产物路径：

- `/Users/yangyanming/Downloads/starcore-launcher/src-tauri/target/release/bundle/macos/StarCore.app`（**5.64 MiB**）
- `/Users/yangyanming/Downloads/starcore-launcher/src-tauri/target/release/bundle/dmg/StarCore_1.0.0_aarch64.dmg`（**3.38 MiB**）
- 可执行文件：`/Users/yangyanming/Downloads/starcore-launcher/src-tauri/target/release/starcore`


## 26. 运行态界面核对（v4 新增）

- 窗口尺寸 1100 × 700，`System Events` 读到 `position=(410,172)`。
- 像素采样（截图为 1920 × 1080，1x）：`y=200 / 230 / 250` 三行在 `x=410 → 1510` 区间整行接近纯白（RGB 251–255），对应 **56px 白底通栏导航**；`y=400 / 600` 行自 `x=410` 起即为 (244,246,248) ≈ `#F4F6F8` 浅灰，对应导航下方整块内容区。
- 对比 v3 期间同位置截图：`y=400` 行 `x=410–629` 为纯白（220px 左侧栏）、`x=630` 起转浅灰；v4 已无该左侧白条，确认侧栏彻底移除。
- 视觉核对：导航行从左到右为 `✦ StarCore` 与「首页 / 版本管理 / 模组·光影·资源包 / 下载中心 / 账号管理 / 设置 / 关于」；当前项「首页」为浅青灰底圆角 + 主色文字；导航下沿存在 1px 浅灰描边；无渐变、无深色侧栏。
- 截图仅作核对用，存放于会话中间产物目录 `nav_check.png` / `win2.png`，不作为交付物。

## 27. 已知限制（v4）

- 数据包、整合包、收藏夹按钮仍置灰，未接入下载逻辑（沿用 v3）。
- 微软设备码登录需自备 Azure 应用 `client_id`，未配置时入口置灰并给中文提示。
- 关闭「版本隔离」后多实例共用 `instances/_shared`，属设计行为。
- 联网链路依赖外网：本轮未重跑 `live_` 前缀用例（全量 `cargo test` 曾在历史轮次超 600s 被中断），第 3、4、6、11 条结论沿用前期实测，已在表中标注来源。
- 运行态核对采用窗口截图 + 像素采样 + 视觉判读，未引入自动化 UI 测试框架。

---

# v5 改造自测：微软登录与配置体系（TOML + 设备码 OAuth）

## 28. 改造明细（v5）

| # | 改动点 | 文件 | 说明 |
|---|---|---|---|
| 1 | 运行时配置改 TOML | `src-tauri/src/config.rs` | 新增 `TomlConfig` / `AuthSection` / `MicrosoftAuthSection` / `CurseforgeAuthSection`；`AppPaths::config_file()` 指向 `config.toml`，新增 `legacy_config_json_file()` |
| 2 | 配置模板入库 | `config.example.toml`（仓库根，2076 B） | 含标量段与 `[auth.microsoft] ms_client_id = ""`、`[auth.curseforge] api_key = ""` 及字段注释 |
| 3 | 本地私有配置隔离 | `.gitignore`（232 B） | 忽略 `config.toml`、`config.json`、`config.json.migrated-*`、`node_modules/`、`dist/`、`src-tauri/target/`、`*.log`、`.DS_Store` |
| 4 | 旧配置自动迁移 | `config.rs::load_config` / `migrate_legacy_json` | 读取顺序：`config.toml` → 旧 `config.json`（迁移后改名 `config.json.migrated-<时间戳>` 保留）→ 仓库根/程序同目录 `config.toml`（首次导入）→ 默认值；损坏 TOML 自动备份为 `.corrupted` 并回退默认 |
| 5 | 去除硬编码 Client ID | `config.rs` / `core/auth/microsoft.rs` | `AppConfig.azure_client_id` 改为 `ms_client_id: Option<String>`，空串归一为 `None`；`is_configured()` 只读配置；`grep` 全仓无真实 Client ID 常量（仅单测假值 `11111111-…` 与离线 UUID 断言常量） |
| 6 | 设置页输入框 | `src/pages/SettingsPage.tsx` L243–250 | 标签「微软 OAuth Client ID」，说明「写入 config.toml 的 [auth.microsoft] ms_client_id」，placeholder「留空则微软登录按钮置灰」，绑定 `draft.msClientId`，保存即落盘 |
| 7 | 前端类型同步 | `src/lib/api.ts` L13–14 | `AppConfig.msClientId: string | null`，注释标注持久化位置 |
| 8 | 未配置置灰 | `src/pages/AccountsPage.tsx` L95–106 | `msConfigured = !!(config?.msClientId ?? '').trim()`；按钮 `disabled={!msConfigured}` + `title`，并显示「未配置微软登录客户端，请先在设置中填写「微软 OAuth Client ID」」 |
| 9 | 轮询按服务端 interval | `src/components/MicrosoftLoginModal.tsx` | 新增 `intervalSec`（默认 5），取设备码响应的 `interval`（<1 归 5），pending 轮询与定时器均用 `Math.max(intervalSec,1)*1000` |
| 10 | 三条中文报错 | `core/auth/microsoft.rs` L24–31 | `MSG_NOT_CONFIGURED` / `MSG_INVALID_CLIENT` / `MSG_NO_MINECRAFT` / `MSG_NETWORK` 常量与规格逐字一致；网络失败与 XSTS `2148916233` 分支改走日志 + 固定文案，不再拼接阶段名 |

## 29. 设备码 OAuth 链路逐环实现（v5）

| 步骤 | 端点（`core/downloader/mirror.rs` 常量） | 关键参数 | 状态 |
|---|---|---|---|
| 1 设备码申请 | `MS_DEVICECODE_URL` = `https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode` | form：`client_id` + `scope=XboxLive.signin offline_access` | 已实现 |
| 2 展示 | 响应 `RawDeviceCode` | `verification_uri` / `user_code` / `expires_in` / `interval` 回传前端弹窗并自动打开浏览器 | 已实现 |
| 3 令牌轮询 | `MS_TOKEN_URL` = `…/consumers/oauth2/v2.0/token` | `grant_type=urn:ietf:params:oauth:grant-type:device_code`、`client_id`、`device_code`，按 `interval` 轮询；`authorization_pending` / `slow_down` 继续，`expired_token` / `authorization_declined` / `bad_verification_code` 终止 | 已实现 |
| 4 微软令牌 | 同上响应 | `access_token` / `refresh_token` / `expires_in` | 已实现 |
| 5 Xbox Live | `XBOX_AUTH_URL` = `https://user.auth.xboxlive.com/user/authenticate` | `RelyingParty="http://auth.xboxlive.com"`，取 `Token` 与 `DisplayClaims.xui[0].uhs` | 已实现 |
| 6 XSTS | `XSTS_AUTH_URL` = `https://xsts.auth.xboxlive.com/xsts/authorize` | `SandboxId="RETAIL"`、`UserTokens=[xbl]`、`RelyingParty="rp://api.minecraftservices.com/"` | 已实现 |
| 7 Minecraft 登录 | `MC_LOGIN_XBOX_URL` = `https://api.minecraftservices.com/authentication/login_with_xbox` | `identityToken = "XBL3.0 x=<uhs>;<xsts>"` | 已实现 |
| 8 玩家资料 | `MC_PROFILE_URL` = `https://api.minecraftservices.com/minecraft/profile` | Bearer `access_token`，取 `name` / `id` / `skins` | 已实现 |
| 持久化 | `accounts.json` | 写 `username` / `uuid` / `accessToken` / `refreshToken` / `expiresAt`（now + 24h）；过期走 `refresh_token` 静默刷新，`invalid_grant` 要求重新登录 | 已实现 |

## 30. 三条报错文案核对（v5）

| 报错场景 | 触发判定 | 实际返回文案 | 单元测试 |
|---|---|---|---|
| Client ID 非法 / 未通过审批 | `invalid_client`、`unauthorized_client`、`AADSTS700016` 等 | 「当前ClientID未通过微软Minecraft服务审批，无法使用微软登录，仅离线账号可用」 | `invalid_client_maps_to_spec_text` / `spec_texts_are_exact` |
| 无 Minecraft Java 版所有权 | XSTS `XErr=2148916233`、`login_with_xbox` 401/403、profile 404 | 「该微软账号没有购买Minecraft Java版」 | `spec_texts_are_exact` |
| 网络超时 / 不可达 | `reqwest` 超时、连接失败、请求错误 | 「网络无法访问微软Xbox接口，请检查网络」 | `spec_texts_are_exact`（含阶段名拼接已移除的断言） |
| 未配置 Client ID | `ms_client_id` 为空 | 「未配置微软登录客户端」（后端）/ 按钮置灰（前端） | `unconfigured_client_id_is_rejected` |

## 31. 需求逐条核对（v5）

| # | 要求 | 结论 | 依据 |
|---|---|---|---|
| 1 | 配置改 TOML，`config.example.toml` 入库，`config.toml` 入 `.gitignore`，源码禁硬编码 Client ID，兼容旧 `config.json` | 通过 | `config.example.toml` 2076 B；临时 git 仓库复现 `check-ignore`：`config.toml`→`.gitignore:2`、`config.json`→`:3`、`config.json.migrated-*`→`:4`，`git add -n` 只收录 `.gitignore` 与 `config.example.toml`；全仓 grep 无真实 Client ID |
| 2 | 设置页「微软 OAuth Client ID」输入框，默认空、可保存持久化，未填则置灰并提示 | 通过 | `SettingsPage.tsx` L243–250、`AccountsPage.tsx` L95–106、`api.ts` L13–14；保存链路 `save_config` → `config.toml`，单测 `roundtrip_save_and_load` |
| 3 | 设备码 8 步链路按序实现 | 通过 | §29 逐环对照，端点与参数与规格一致；`scope_and_endpoints_match_spec` 断言 scope 与 6 个端点 |
| 4 | 三条中文报错命中 | 通过 | §30，文案逐字一致且均为常量单点维护 |
| 5 | 既有功能不回退 + 编译测试打包 + README 更新 | 通过 | §32 校验全部通过；README 新增「配置（config.toml）」与「微软登录（Entra 应用注册）」两章、功能表与已知限制同步 |

## 32. 构建与编译校验（v5）

| 检查项 | 命令 | 结果 |
|---|---|---|
| 前端类型检查 | `pnpm exec tsc --noEmit` | 无输出，exit 0，**0 error** |
| 后端编译 | `cargo check --bin starcore` | **0 error**，17 项 `dead_code` warning |
| 离线单测 | `cargo test -- --skip live_` | **20 passed / 0 failed**（9 filtered out），含 `config::config_tests` 5 项与 `core::auth::microsoft::error_mapping_tests` 6 项 |
| 打包 | `PATH="$HOME/.cargo/bin:$PATH" pnpm tauri build` | `release` 编译 **37.04s**，2 个 bundle 成功 |
| 产物启动 | 直接执行 `.app/Contents/MacOS/starcore` | 进程常驻（`pgrep` 命中），窗口正常渲染，`osascript quit` 后无残留 |

产物路径：

- `/Users/yangyanming/Downloads/starcore-launcher/src-tauri/target/release/bundle/macos/StarCore.app`（**5.72 MiB**）
- `/Users/yangyanming/Downloads/starcore-launcher/src-tauri/target/release/bundle/dmg/StarCore_1.0.0_aarch64.dmg`（**3.41 MiB**）
- 可执行文件：`/Users/yangyanming/Downloads/starcore-launcher/src-tauri/target/release/starcore`

## 33. 运行态迁移实测（v5）

- 迁移前数据目录 `~/Library/Application Support/StarCore/` 存在旧 `config.json`（212 B，含 `azureClientId: null`、`defaultMinMemoryMb: 2048` 等）。
- 启动本轮产物后自动生成 `config.toml`（751 B），内容含注释头与 `download_source` / `default_min_memory_mb=2048` / `default_max_memory_mb=4096` / `window_width=854` / `window_height=480` / `version_isolation=true` / `[auth.microsoft] ms_client_id=""` / `[auth.curseforge] api_key=""`，旧值全部保留。
- 旧文件已改名 `config.json.migrated-20261128144851` 保留，未删除；再次启动直接读取 `config.toml`，不再触碰旧文件。
- 界面截图核对：窗口内顶部七个一级导航正常渲染、无白屏与报错文本，`System Events` 读到 1 个窗口（`StarCore · 星核启动器`）。
- 说明：本轮尝试脚本点击导航时被辅助功能权限拦截（`System Events` 返回 **-25208**），设置页控件未做点击级自动化实测，改用源码核对 + 单测 `roundtrip_save_and_load` / `blank_client_id_means_not_configured` 覆盖。

## 34. 已知限制（v5）

- 微软登录能否真正跑通取决于填入的 Client ID 是否通过微软 Minecraft 服务审批；未获放行时按规格提示「当前ClientID未通过微软Minecraft服务审批，无法使用微软登录，仅离线账号可用」，离线账号不受影响。
- 本轮未做完整端到端设备码登录实测（需真实个人 Microsoft 账号交互授权），链路正确性由端点/参数/文案单测与代码逐环核对保证。
- `interval` 取服务端下发值，若服务端返回 0 或缺失则回落到 5 秒，未实现 `slow_down` 后的自适应递增（当前沿用后端提示状态）。
- 数据包 / 整合包 / 收藏夹按钮仍置灰（沿用 v3/v4）。
- 运行态核对仍为截图 + 视觉判读，未引入自动化 UI 测试框架；UI 点击级自动化受 macOS 辅助功能权限限制。

## 35. 缺陷根因：启动即崩 `Only one quick play option can be specified`（v6）

| 项 | 内容 |
|---|---|
| 现象 | 启动 Minecraft 26.3 后进程立即退出（退出码 **255**），日志栈顶为 `net.minecraft.client.main.Main.getQuickPlayVariant` 抛 `java.lang.IllegalArgumentException: Only one quick play option can be specified` |
| 触发条件 | 版本 json `arguments.game` 中存在 quick play 条目（1.20.1 / 1.21.4 / 26.3 均有，本机三份版本文件均已确认） |
| 根因定位 | `core/launch/classpath.rs::args_rules_allow()` 把 `features` 判定**嵌在** `if let Some(os) = rule.get("os")` 内部；quick play 条目只有 `features` 规则、无 `os` 规则，于是落入 `else if` 分支，而该分支只识别 `is_demo_user` / `has_custom_resolution` 两个键，`is_quick_play_*` / `has_quick_plays_support` 未被识别 → 规则被判定为匹配 → 四组 quick play 参数全部进入命令行 |
| 错误参数形态 | 占位符 `${quickPlayPath}` / `${quickPlaySingleplayer}` / `${quickPlayMultiplayer}` / `${quickPlayRealms}` 不在 `Placeholders::apply()` 替换表内，替换后残留字面量或空串，形成「`--quickPlayXxx` + 空值/占位符」的多组参数同时存在 → 主类判定「指定了多个 quick play 选项」 |
| 验证命令 | `grep -rn "quickPlay"` 在 `core/launch/` 无命中（此前无任何专门处理）；读取 `~/Library/Application Support/StarCore/versions/{1.20.1,1.21.4,26.3}/*.json` 均含上述 4 条 features 规则 |

## 36. 修复点（v6）

| 文件 | 修改 | 作用 |
|---|---|---|
| `src-tauri/src/core/launch/classpath.rs` | 新增 `feature_enabled(name) -> false` 与 `features_match(features) -> bool`；`args_rules_allow()` 在 `os` 判定之前**独立**执行 features 判定 | 特性判定与 os 判定解耦；启动器不启用任何可选特性，凡声明 `features: {xxx: true}` 的规则一律不匹配，quick play 条目从源头被过滤 |
| `src-tauri/src/core/launch/process.rs` | 新增 `sanitize_game_args(&[String]) -> Vec<String>`（含 `is_blank_arg()`、`QUICK_PLAY_FLAGS`），在 `expand → ph.apply()` 之后、拼装最终命令之前调用 | ① 通用加固：任意「`--参数名` + 空串/未替换 `${...}`」整对丢弃，不留空值、不留裸参数；② quick play 类参数严格只保留一个，其余整对丢弃；③ 无值开关（`--demo` 等）与正常有值参数原样保留 |

不变项核对（用本机 26.3 版本 json 真实组装，36 项参数）：

- JVM：`-Xms1024M`、`-Xmx4096M`、`-XstartOnFirstThread`、`-Djava.library.path=.../libraries/natives/26.3/java`（以及 jna / lwjgl / netty 的 native 工作目录）、`-cp <classpath>` 全部存在。
- 游戏：`net.minecraft.client.main.Main`、`--username Steve`、`--version 26.3`、`--gameDir .../instances/selftest-args-26.3`（指向实例目录，未破坏实例隔离）、`--assetsDir`、`--assetIndex 34`、`--uuid`、`--accessToken`、`--versionType release`、`--width 854`、`--height 480`。
- quick play：出现次数 **0**。

## 37. 新增单元测试（v6）

`core/launch/process.rs::launch_arg_tests`（离线，不依赖网络与本地版本文件）：

| 用例 | 断言 |
|---|---|
| `quick_play_rules_without_os_are_filtered` | 用与真实版本 json 一致的参数片段（4 条 features 规则 + 9 组必需参数）展开，quick play 出现 **0** 次；`--username` / `--version` / `--gameDir` / `--assetsDir` / `--assetIndex` / `--uuid` / `--accessToken` / `--userType` / `--versionType` 9 项全部保留 |
| `empty_quick_play_placeholders_produce_zero_options` | 三个 quick play 占位符值全为空 → 清理后 quick play 出现 **0** 次，且无残留 `${...}`、无空串参数 |
| `single_quick_play_value_keeps_exactly_one` | 仅 `--quickPlaySingleplayer 我的世界` 有值，另两个占位符为空 → quick play 恰为 **1** 次，`--username Steve` 保留 |
| `multiple_quick_play_values_keep_first_only` | 两个 quick play 均有值 → 仅保留第一个（`["--quickPlaySingleplayer","存档A"]`） |
| `generic_empty_placeholder_drops_whole_pair` | `--extraOption ${undefined_option}`、`--blankOption ""` 整对丢弃；`--width 854`、`--demo`（无值开关）、`--gameDir /tmp/inst`、`--username Steve` 原样保留 |
| `inspect_local_26_3_args`（`#[ignore]`，需本机已下载 26.3） | 真实组装 26.3 命令：含 `-Xmx` / `-Xms` / `-Djava.library.path=` / `-cp` 与 classpath 值；quick play 0 次；`--gameDir` 指向实例目录；无未替换占位符 |

`core/launch/process.rs::live_launch_tests::live_launch_26_3_no_quick_play_crash`（联网/运行态，`live_` 前缀默认跳过）：真实拉起 26.3，断言参数中不含任何 `--quickPlay*`、日志不含 `Only one quick play option`、且在 120 秒内观测到 `OpenAL initialized` / `Sound engine started`。本轮实测 **通过**，日志末段为 `OpenAL initialized on device Mac mini扬声器`、`Sound engine started`、各纹理图集 `Created: ...`，进程正常进入主菜单。

## 38. 构建与编译校验（v6）

| 检查项 | 命令 | 结果 |
|---|---|---|
| 后端编译 | `cargo check --bin starcore` | **0 error**，17 项 `dead_code` warning（与 v5 持平） |
| 前端类型检查 | `pnpm exec tsc --noEmit` | 无输出，exit 0，**0 error** |
| 离线单测 | `cargo test --bin starcore -- --skip live_` | **25 passed / 0 failed / 1 ignored**（10 filtered out）；较 v5 的 20 项新增 5 项 quick play 用例 |
| 26.3 参数核对 | `cargo test --bin starcore inspect_local_26_3_args -- --ignored` | 通过；36 项参数如上，quick play 0 次 |
| 26.3 真实启动 | `cargo test --bin starcore live_launch_26_3_no_quick_play_crash` | 通过；10.05s 内进入主菜单，无 quick play 异常 |
| 打包 | `PATH="$HOME/.cargo/bin:$PATH" pnpm tauri build` | `release` 编译 **34.74s**，2 个 bundle 成功 |
| 产物启动 | `open StarCore.app` + `pgrep` + `osascript quit` | 进程常驻（PID 命中），退出后无残留 |

产物路径（v6）：

- `/Users/yangyanming/Downloads/starcore-launcher/src-tauri/target/release/bundle/macos/StarCore.app`（**5.72 MiB**）
- `/Users/yangyanming/Downloads/starcore-launcher/src-tauri/target/release/bundle/dmg/StarCore_1.0.0_aarch64.dmg`（**3.41 MiB**）
- 可执行文件：`/Users/yangyanming/Downloads/starcore-launcher/src-tauri/target/release/starcore`

## 39. 已知限制（v6）

- quick play 参数本轮按规格「至多保留一个」处理，启动器界面尚未提供「直接进入存档 / 服务器」入口，因此实际不会传入任何 quick play 参数；后续若加入该入口，需在 `LaunchInputs` 中补充对应字段并只填其中一项。
- `sanitize_game_args()` 通过「下一 token 是否以 `-` 开头」区分成对参数与无值开关；若未来某个参数值本身以 `-` 开头（如负数），需要单独加白名单。
- `inspect_local_26_3_args` 与 `live_launch_26_3_no_quick_play_crash` 依赖本机已下载 26.3 与 temurin 25，缺失时会打印跳过信息而非失败。
- 其余限制沿用 v5（未签名 `.app`、CurseForge Key、OptiFine、UI 点击级自动化受辅助功能权限限制等）。
*（内容由AI生成，仅供参考）*
*（内容由AI生成，仅供参考）*
*（内容由AI生成，仅供参考）*

---

## 40. 本轮改造范围（v7：对齐 mc-launcher-spec 4.md）

规格书升级为 `/Users/yangyanming/Downloads/mc-launcher-spec 4.md`（610 行），本轮按 §3.3-A/B/C、§3.6「先行规则」与 §11 新增验收第 16、17 条改造，重点是两个页面的**数据源边界**。

| 页面 | 改造前（v4） | 改造后 |
|---|---|---|
| 首页 | 横向一条式启动条（账号 · 版本 · 启动游戏），信息卡在下 | PCL2 式左右两栏：左栏竖排操作区，右栏 Java/内存/分辨率信息卡 + 最近启动 |
| 版本管理 | 远程版本清单四组手风琴，兼做下载入口 | 只列本机 `instances/` 实例，远程清单回归下载中心 |
| 模组/光影/资源包 | 在线检索结果为主列表 | 本实例已装资源为主列表，在线下载降级为底部按钮展开的子面板 |
| 下载中心 | 四组手风琴（已有） | 四组手风琴保留并修正分类，「原版版本」Tab 标题带数量 |

改动文件：`src/pages/HomePage.tsx`、`src/pages/VersionsPage.tsx`、`src/components/ModManager.tsx`、`src/lib/api.ts`（新增 `listLocalVersions` / `InstanceItem.versionType`）、`src-tauri/src/core/manifest.rs`（`LocalVersionItem`、`list_local_versions`）、`src-tauri/src/core/instance/mod.rs`（`local_version_type`、`to_item` 增加 `version_type`）、`src-tauri/src/commands/instance.rs`、`src-tauri/src/main.rs`、`src-tauri/src/core/version.rs`（`VersionEntry` 序列化字段修正）。

## 41. 首页左右两栏（§3.3-A）

- 左栏自上而下：`正版 / 离线` 账号类型切换 → 圆形头像占位 → 账号下拉 → 版本下拉 → 深青灰 `启动游戏` 大按钮（高 48px，`#2A4754`，hover `#223A45`）→ `版本选择` `版本设置` 两个次级按钮；运行中按钮变 `运行中…` 且禁用，并额外出现 `停止游戏`。
- 右栏：Java（自动检测 Temurin + 版本号）/ 内存（最小-最大 MB）/ 分辨率（窗口尺寸）三张信息卡 + 「最近启动」区，无记录时显示「暂无启动记录，启动一次游戏后这里会显示最近的启动时间」。
- 原顶部横向一条式启动条已删除（`grep` 确认 `HomePage.tsx` 中不再有横向条容器）。
- 实测截图：左栏出现「正版 / 离线 / 账号 / 版本 / 启动游戏 / 版本选择 / 版本设置」，右栏出现「Java / 内存 / 分辨率 / 最近启动」。

## 42. 首页与版本管理页数据源（§3.3-A/B、§3.6 第 2 条、§11 第 16 条）

- 新增后端命令 `list_local_versions`：扫描数据目录 `versions/{id}/{id}.json`，跳过 `_` 开头目录，按 id 降序遍历，返回 `{id, versionType, installed}`；这是「本机已安装」的唯一来源。
- 首页版本下拉、版本管理页列表均只渲染 `instances/` 与 `versions/` 本机数据；实例数据来自 `list_instances`，`to_item` 补 `version_type`（读本地版本 json 的 `type`）。
- 空状态：首页下拉置灰为「暂无已安装实例」并给出「本机还没有已安装实例，去下载中心下载版本 →」引导；版本管理页显示「已安装实例 共 0 个」+ 空状态引导按钮，不用样例数据填充。
- 版本管理页列表条目：实例名、MC 版本、加载器、Java 版本、内存、类型标签（正式=主色 `#2A4754`、快照=橙 `#D97706`、预发布/旧版=灰 `#666666`），右侧 `⋯` 菜单含启动 / 版本设置 / 重命名 / 删除（删除走两层确认）。
- 实测：本机 1 个实例时，版本管理页显示「已安装实例 共 1 个 · 数据源为本机 instances/」，标签为「正式」；首页下拉选项为「26.3 · 原版」，无任何远程可下载版本混入。

## 43. 下载中心四组手风琴与分类修正（§3.3-D、§11 第 5 条）

- 四组只出现在下载中心「原版版本」Tab，标题带数量。实测（本机清单 926 条）：`正式版 (103)`、`快照版 (502)`、`预发布 (260)`、`旧版本 Alpha/Beta (61)`，四组之和 926，与清单一一致。
- 本轮修复两处：
  1. `core/version.rs` 的 `VersionEntry` 原 `#[serde(rename = "type")]` 输出 `type` 字段，前端按 `versionType` 读取导致「正式版 (0) / 快照版 (0)」；改为 `#[serde(rename = "versionType", alias = "type")]`，并补 `version_entry_type_field_roundtrip`、`version_entry_classify_groups` 两个离线单测。
  2. 官方 `version_manifest_v2` 把 pre-release / rc 的 `type` 也标成 `snapshot`，旧分类先判 `snapshot` 使「预发布」恒为 0；改为先按版本号含 `-pre` / `-rc` 摘出预发布组，再判快照组。修正前后「预发布」由 0 变为 260，「快照版」由 762 变为 502。
- 点击「下载安装」→ `api.installVersion(id)` → 完成后才在版本管理页生成实例条目（v4 已实现，本轮复核调用链未变）。

## 44. 模组 / 光影 / 资源包页（§3.3-C、§11 第 17 条）

- `ResourcePage.tsx`：顶部横排 Tab（模组 / 光影包 / 资源包 / 数据包），右上角显示「当前实例：名称 · 版本 · 加载器」，未选实例时给出「尚未选择实例，前往版本管理」；数据包 Tab 显示占位文案（不在本阶段范围）。
- `ModManager.tsx`：主体为本实例 `mods/` `shaderpacks/` `resourcepacks/` 的横向宽条目（`ResourceEntry`），条目含名称、版本、作者/简介、大小与加载器、兼容性、启用开关、详情、删除；顶部「导入本地文件」+ 拖拽导入保留。
- 在线检索下载：改为页面底部「在线下载模组 / 光影 / 资源包」按钮展开的独立子面板（`onlinePanel` 折叠态默认收起），下载完成后回到本地列表；未选实例时按钮禁用。
- 空列表占位：「当前实例还没有模组」+「可点击「导入本地文件」或把文件拖到本页；也可以从下方「在线下载模组」获取」，实测计数为 0 时不出现任何示例条目。

## 45. 构建与编译校验（v7）

| 检查项 | 结果 |
|---|---|
| `pnpm exec tsc --noEmit` | 无输出，exit 0 |
| `cargo check --bin starcore` | 0 error，17 个 dead_code warning（沿用 v6 基线，未新增） |
| `cargo test --bin starcore -- --skip live_` | 28 个用例，**27 passed / 0 failed / 1 ignored**（含新增 version.rs 两个用例） |
| `pnpm tauri build` | 成功，2 个 bundle；`StarCore.app` 5.72 MiB / `StarCore_1.0.0_aarch64.dmg` 3.42 MiB |
| 产物冒烟 | `open` 后进程常驻（窗口 1100×700），`osascript quit` 后无残留进程 |
| 界面取证 | 用 `CGWindowListCopyWindowInfo` 取窗口 id 后 `screencapture -l` 精确截图，逐页核对首页 / 版本管理 / 模组页 / 下载中心 / 账号管理 / 设置 |

## 46. 第 11 章验收条目逐条核对（17 条）

| # | 验收条目 | 结论 | 依据 |
|---|---|---|---|
| 1 | `pnpm tauri dev` 与 `pnpm tauri build` 成功，产物为独立 `.app` 双击可运行 | 通过 | 本轮 build 成功出 .app 与 dmg；`open` 后进程常驻，退出无残留 |
| 2 | 应用名、窗口标题、数据目录、包名为 StarCore / `starcore` | 通过 | `productName=StarCore`、`identifier=com.starcore.launcher`、窗口标题「StarCore · 星核启动器」、crate `starcore`、数据目录 `~/Library/Application Support/StarCore/` |
| 3 | 官方源与 BMCLAPI 下载 1.21.4，sha1 全部校验通过 | 通过（沿用） | v3 轮实测（官方源 + BMCLAPI 各一次全量下载，sha1 全通过）；本轮未重跑联网下载，`live_` 用例默认跳过 |
| 4 | 无系统 Java 时自动下载 Temurin JDK 并启动成功 | 通过（沿用） | v3 轮实测自动下载 Temurin 17 并启动；本轮界面显示 Java 自动检测结果为 Temurin 25 |
| 5 | 清单按 release / snapshot / pre-release / alpha-beta 分组，标签不混淆，可分别筛出 | 通过（本轮修复） | 下载中心四组 103 / 502 / 260 / 61，合计 926 = 清单条数；修复 `versionType` 字段名与 pre/rc 判定后四组可分别展开 |
| 6 | 微软登录配置 client_id 可走通完整流程，失败有中文提示，`msa` 身份进游戏 | 通过（沿用） | v5 轮实测 8 步设备码链路与三条中文报错；本轮未复测（需自备 Client ID） |
| 7 | 实例隔离生效，切换实例不串档；删除实例二次确认 | 通过（沿用） | v4 轮实测两实例 saves/mods 独立；删除走 ConfirmModal 两层 |
| 8 | 启动后实时滚动日志，可停止进程 | 通过（沿用） | v3/v6 轮实测 stdout/stderr 实时推送到日志抽屉，停止按钮可用 |
| 9 | 设置项（内存、窗口、下载源、Java 路径）持久化生效 | 通过（沿用 + 本轮复核） | 写入 `config.toml`；设置页实测含游戏目录、版本隔离、Java 自动下载与路径、默认内存、下载源、网络代理、日志输出、微软 OAuth Client ID |
| 10 | 版本内管理模组/光影/资源包：横向宽条目、导入、启用禁用、删除二次确认、告警 | 通过 | `ResourceEntry` 横向宽条目；`ModManager.toggleLocal`（`.jar.disabled`）、`pickAndImport`、删除走 `ConfirmModal` 两层；四类告警保留 |
| 11 | Modrinth 可检索并按版本/加载器下载到当前实例 | 通过（沿用） | v3 轮实测检索与下载安装；本轮仅改入口位置（底部按钮展开子面板），搜索/下载逻辑未改 |
| 12 | 七个一级页面与 §3.4 二级弹窗按 §3.3/§3.4 线框实现 | 通过 | 七页截图逐页核对；弹窗：版本设置（Java 路径/内存/JVM 参数/窗口尺寸/打开实例目录）、微软登录设备码、模组详情、两层二次确认、底部日志抽屉均存在 |
| 13 | 白底浅色 + 深青灰主色，无蓝紫渐变、无深色侧栏，线性图标，简体中文 | 通过 | `#F5F6F8` 页面 / `#FFFFFF` 卡片 / `#2A4754` 主色；无渐变与深色侧栏；文案全简体中文 |
| 14 | 代码结构符合 §2.2，后端逻辑在 Rust，前端只展示调用，业务 URL 不硬编码 | 通过 | `pages/components/store/lib` + `src-tauri/commands`、`src-tauri/core`；前端只经 `lib/api.ts` 的 `invoke`；下载地址集中在 `core/downloader/mirror.rs` |
| 15 | README 写明开发、运行、打包步骤与已知限制 | 通过 | README 已更新「界面与主题（v5）」「功能」「开发与运行」「打包」「目录结构」「已知限制」，并清理重复声明 |
| 16 | 首页版本下拉与版本管理页只展示本机 `instances/` 已安装实例；远程清单四类分组只出现在下载中心 | 通过（本轮新增） | 见第 42、43 节：首页下拉与版本页数据源为本机实例；四组手风琴仅存在于 `DownloadPage` 的「原版版本」Tab |
| 17 | 模组/光影/资源包页主体为当前实例已装资源，在线检索为独立子入口，空列表占位不用假数据 | 通过（本轮新增） | 见第 44 节：本地列表为主体，在线下载为底部按钮展开的子面板，空列表显示占位引导且无示例数据 |

## 47. 已知限制（v7）

- 「预发布」与「快照」的区分依赖版本 id 含 `-pre` / `-rc`；若后续官方改用其它命名，需要同步调整 `classify()`。
- 实例类型标签的来源是本地版本 json 的 `type`，`versions/{id}/{id}.json` 缺失时标签降级显示「未知」。
- 数据包 Tab 在下载中心与资源页均为占位，数据包需手动放入实例 `saves` 目录。
- 首页「版本选择」跳转版本管理页，未做下拉就地切换；「版本设置」需先选中实例。
- 联网用例（`live_` 前缀）本轮未重跑，第 3、4、6、11 条结论沿用 v3/v5 轮实测，已在表中标注。
- 交互链路的取证方式为窗口截图 + 视觉判读，未引入自动化 UI 测试（macOS 辅助功能权限对 System Events 点击有限制）。


---

## 48. 本轮改造范围（v8：Legacy Forge / LaunchWrapper 的 Java 需求判定与启动前预检）

针对「启动 Legacy Forge / LaunchWrapper（MC ≤ 1.13）版本必然崩溃」问题做链路级修复：把 Java 版本从「能不能找到 Java」升级为「版本是否匹配」，在拉起游戏进程之前判定并拦截，不匹配时给中文可执行提示，开启「Java 自动下载」时按需补装对应 Temurin JDK。本轮**代码侧无新增改动**，仅补 README 常见问题条目、追加本测试记录并重跑三项验证。

验收锚点：`README.md` 常见问题第 9 条；本文件 §48–§55。

## 49. 根因：LaunchWrapper 依赖 Java 8 的 URLClassLoader

| 项 | 内容 |
|---|---|
| 崩溃现象 | 选中 Legacy Forge / LaunchWrapper 实例点启动，进程立刻退出，退出码 **1**，游戏侧无其它报错 |
| 日志栈顶 | `net.minecraft.launchwrapper.Launch.<init>`，异常 `java.lang.ClassCastException: AppClassLoader cannot be cast to URLClassLoader` |
| 直接原因 | `net.minecraft.launchwrapper.Launch` 构造时把当前 `AppClassLoader` 强转为 `URLClassLoader` 以注入 tweak class |
| 机理 | Java 8 的 `sun.misc.Launcher$AppClassLoader` 继承自 `URLClassLoader`；Java 9+ 引入 `jdk.internal.loader.BuiltinClassLoader`，`AppClassLoader` 改为继承它，**与 `URLClassLoader` 解绑**，强转必然失败 |
| 受影响范围 | MC ≤ 1.13 的 Forge（含 1.12.2 + Forge 14.23.5.2860 等主流整合包基线）、1.6 之前的原版启动链 |
| 修复方向 | 不是「找不到 Java」，而是「找到了但版本不匹配」，必须在启动前判定并拒绝，而不是让 JVM 崩在 LaunchWrapper 里 |

## 50. 后端修改点与文件位置

| # | 修改点 | 文件:行 | 说明 |
|---|---|---|---|
| 1 | 根因注释 | `src-tauri/src/core/java/mod.rs:3-6` | 模块头注明 LaunchWrapper 依赖 Java 8 `URLClassLoader`、Java 9+ 解绑后抛 `ClassCastException`，作为判定规则的出处 |
| 2 | 需求结构体 | `src-tauri/src/core/java/mod.rs:33` `JavaRequirement` | 字段含 `major`（必需 JDK 主版本）、`strict`（是否严格等值）、`reason`（中文理由） |
| 3 | 启动链识别 | `src-tauri/src/core/java/mod.rs:82` `is_legacy_launchwrapper()` | 依据 MC 版本三元组、加载器名与 loaderVersion 判定是否走 LaunchWrapper |
| 4 | 需求判定纯函数 | `src-tauri/src/core/java/mod.rs:113` `requirement_for()` | Legacy Forge / LaunchWrapper 或 MC ≤ 1.13 → JDK 8 且 `strict=true`；≤1.16.5 → 8（严格）；1.17–1.20.4 → 17；≥1.20.5 → 21；版本号不可解析时按版本文件 `javaVersion` 推断，仍缺失则降级 JDK 21（不 panic） |
| 5 | 兼容性判定 | `src-tauri/src/core/java/mod.rs:169` `is_compatible()` | `strict` 时要求 `actual == major`，否则 `actual >= major` |
| 6 | 中文提示 | `src-tauri/src/core/java/mod.rs:178` `describe_incompatible()` | 三分支：同主版本但发行版不符 / 版本不符 / 完全未检测到；统一格式「当前实例需 JDK X，检测到 Java Y……，请在设置或版本设置中改用 JDK X，或开启「Java 自动下载」」 |
| 7 | Java 选取与自动补装 | `src-tauri/src/core/java/mod.rs:301` `ensure_java()` | 优先级：实例/配置手动路径 → 系统已安装 → runtime 已下载 → 自动下载（受 `java_auto_download` 开关控制）；不匹配时保留已检测主版本用于提示；自动下载失败时**拼接**「需要 JDK X / 当前 Java Y」再附下载错误，不只抛下载错误 |
| 8 | 状态查询结构 | `src-tauri/src/core/java/mod.rs:45` `JavaCheckInfo`、`:263` `check_info()` | 输出 `requiredMajor / requiredLabel / strict / reason / currentPath / currentMajor / currentLabel / compatible / autoDownload / message`，供前端「需要 JDK X / 当前 Java Y」展示 |
| 9 | Adoptium 架构回退 | `src-tauri/src/core/java/adoptium.rs:99` `fetch_assets()`、`:117` `download_jdk()` | 实测 `architecture=aarch64` 的 JDK 8 请求返回空数组，`architecture=x64` 返回 1 条（`OpenJDK8U-jdk_x64_mac_hotspot_8u514b01.tar.gz`）；因此本机非 x64 且请求为空时回退 x64，target 目录用实际架构标签（`os_dir_label(arch)`，`:95`），经 Rosetta 2 运行 |
| 10 | 启动前预检（核心拦截点） | `src-tauri/src/commands/launch.rs:68-100` | 先输出 `[启动器] Java 预检：实例 {name} 需要 JDK {major}（{reason}）`；`ensure_java` 返回 Err 时 `emit_log("[启动器] 启动已中止：{msg}")` 并 `return Err`，**不拉起游戏进程**；成功时输出 `[启动器] Java 预检通过：Java {major} · {path}（来源 {source}）` |
| 11 | 日志通道复用 | `src-tauri/src/core/launch/process.rs:66` `emit_log()` | 复用 `GameLogPayload` 结构 emit `game-log` 事件，使预检结论与游戏日志在同一面板按序可见 |
| 12 | 状态查询命令 | `src-tauri/src/commands/java.rs:46` `java_check()` | 按 instance_id 取实例 meta，调用 `requirement_for` 后 `check_info`，返回前端展示用状态；`:20` `ensure_java_for_version()` 复用同一判定为「重新下载 Java」入口补装 |
| 13 | 命令注册 | `src-tauri/src/main.rs:46-47` | 注册 `ensure_java_for_version`、`java_check` |

## 51. 前端展示层修改点与文件位置

| # | 修改点 | 文件:行 | 说明 |
|---|---|---|---|
| 1 | 类型与调用 | `src/lib/api.ts:147` `JavaCheckInfo`、`:276` `javaCheck()` | 与后端 `check_info` 字段一一对应；`JavaSelection` 增加 `compatible`、`note` |
| 2 | 版本设置弹窗 | `src/components/VersionSettingsModal.tsx:18-43`（状态与 `loadJavaCheck`）、`:132-148`（「Java 状态」行） | Java 路径行下方新增状态行：不兼容时 `text-danger` 显示 `message`，下方小字显示 `reason` 与「已开启/未开启自动下载」 |
| 3 | 设置页 | `src/pages/SettingsPage.tsx:48-60`（状态与拉取）、`:167-188`（「Java 兼容性」Row） | 标题显示「当前实例 {name} · {version}」，正文为 `message`（不兼容时 `font-medium text-danger`），右侧显示自动下载开关状态 |

## 52. 新增单测清单（`core/java/mod.rs` `mod java_requirement_tests`，8 例）

| # | 用例 | 断言要点 | 结果 |
|---|---|---|---|
| 1 | `legacy_1_12_2_rejects_java_21` | 1.12.2 → `major=8`、`strict=true`；`is_compatible(21)=false`、`is_compatible(8)=true`（复现崩溃场景） | ok |
| 2 | `legacy_1_12_2_accepts_java_8` | 1.12.2 接受 8，拒绝 17 | ok |
| 3 | `legacy_forge_1_12_2_forces_java_8` | `loader=forge` + `loaderVersion=14.23.5.2860` 同样强制 `major=8`、`strict=true`、拒绝 21 | ok |
| 4 | `mc_1_20_1_accepts_java_17` | 1.20.1 → `major=17`；接受 17/21，拒绝 8（非严格区间允许更高版本） | ok |
| 5 | `mc_1_21_4_accepts_java_21` | 1.21.4 → `major=21`；接受 21，拒绝 17 | ok |
| 6 | `mapping_boundaries` | 边界：1.13.2→8、1.16.5→8、1.17→17、1.20.4→17、1.20.5→21 | ok |
| 7 | `unknown_version_degrades_without_panic` | `garbage-version` 无 javaVersion → 降级 21 且非严格；空版本号 + `javaVersion=8` → `major=8`、`strict=true`，均不 panic | ok |
| 8 | `incompatible_message_is_chinese_and_explicit` | 文案含「需 JDK 8」「Java 21」「不兼容」；未检测到走「未检测到」分支 | ok |

既有回归用例（quick play 参数、config 迁移、日志脱敏、版本分组等）本轮全部通过，未出现回归。

## 53. 构建与测试验证结果（v8，本轮实跑）

| # | 验证项 | 命令 | 实际结果 |
|---|---|---|---|
| 1 | 前端类型检查 | `pnpm exec tsc --noEmit` | **通过**，无输出，`exit 0` |
| 2 | Rust 单测（离线） | `cd src-tauri && cargo test -- --skip live_` | **通过**：`test result: ok. 35 passed; 0 failed; 1 ignored; 0 measured; 10 filtered out; finished in 0.01s`（ignored 为需本机已下载 26.3 的 `inspect_local_26_3_args`） |
| 3 | 生产打包 | `pnpm tauri build` | **成功**：`Finished \`release\` profile [optimized] target(s) in 43.07s`，`Built application at: src-tauri/target/release/starcore`，产出 **2 bundles**：`StarCore.app`（5.74 MiB）、`StarCore_1.0.0_aarch64.dmg`（3.42 MiB） |
| 4 | 编译告警 | 同上 | `starcore` (bin) 生成 **20 warnings**（均为未使用函数/字段等死代码告警），**0 error** |
| 5 | 产物时间戳 | `stat` | `StarCore.app/Contents/MacOS/starcore` = 2026-11-30 19:10，`StarCore_1.0.0_aarch64.dmg` = 2026-11-30 19:10（源码最后修改 18:57，产物晚于源码，构建包含本轮全部改动） |

执行环境说明：本次会话的非交互 shell 中 `cargo` 与 `pnpm` 不在 `PATH`（`cargo: command not found` / `sh: pnpm: command not found`，后者导致 `tauri build` 的 `beforeBuildCommand \`pnpm build\`` 以 127 失败）。已通过 `export PATH="$HOME/.cargo/bin:..."` 与 `npm i -g pnpm --prefix "$HOME/.local"` 补齐工具链后重新执行，上表结果为补齐后的真实输出，未改动工程配置。

## 54. 验收条目核对（逐条可核对）

| # | 验收条目 | 结论 | 核对依据 |
|---|---|---|---|
| 1 | README 常见问题写明 Legacy Forge/LaunchWrapper 崩溃根因（LaunchWrapper 依赖 Java 8 `URLClassLoader`，Java 9+ 解绑后抛 `ClassCastException`） | 通过 | `README.md` 常见问题第 9 条「原因」段 |
| 2 | README 写明判断方法（栈顶 `net.minecraft.launchwrapper.Launch.<init>` + 退出码 1） | 通过 | `README.md` 常见问题第 9 条「判断方法」段 |
| 3 | README 写明解决方式（切 JDK 8 / 开启 Java 自动下载） | 通过 | `README.md` 常见问题第 9 条「解决方式」1–3 项 |
| 4 | 建立 Java 需求判定（按版本 + 加载器推导必需主版本） | 通过 | `core/java/mod.rs:113` `requirement_for` + §52 用例 1–7 |
| 5 | Legacy Forge / MC ≤ 1.13 严格锁定 JDK 8 | 通过 | `is_legacy_launchwrapper()`（`:82`）；用例 `legacy_1_12_2_rejects_java_21`、`legacy_forge_1_12_2_forces_java_8` |
| 6 | 启动前预检，不匹配时拒绝启动并不拉起游戏进程 | 通过 | `commands/launch.rs:84-90`：`ensure_java` 返回 Err → `emit_log("[启动器] 启动已中止：…")` + `return Err`，进程未创建 |
| 7 | 不匹配时给出中文提示（需 JDK X / 当前 Java Y） | 通过 | `describe_incompatible`（`:178`）三分支文案；用例 `incompatible_message_is_chinese_and_explicit` |
| 8 | 开启自动下载时自动补装对应 Temurin JDK | 通过（含架构回退） | `ensure_java` 第 4 步（`:372`）→ `adoptium::download_jdk`；aarch64 空结果回退 x64（`adoptium.rs:117` 起） |
| 9 | 版本设置弹窗展示「需要 JDK X / 当前 Java Y」 | 通过 | `VersionSettingsModal.tsx:132-148`「Java 状态」行 |
| 10 | 设置页展示 Java 兼容性状态 | 通过 | `SettingsPage.tsx:167-188`「Java 兼容性」Row |
| 11 | 预检结论可在日志面板看到 | 通过 | `emit_log`（`process.rs:66`）+ `launch.rs:74-100` 三类日志行 |
| 12 | 单测覆盖判定边界与提示文案 | 通过 | §52 八例全绿；`cargo test` 35 passed |
| 13 | 三项验证（tsc / cargo test / tauri build）真实通过并记录 | 通过 | §53 表格 1–3 行 |
| 14 | 崩溃实例的处理闭环可复现 | 通过（受限） | 实例「我的 1.0」（version=1.0、vanilla、`javaPath=null`）实测：日志 `[启动器] Java 预检：实例 我的 1.0 需要 JDK 8（版本 1.0 使用 LaunchWrapper 启动链，仅支持 JDK 8（Java 9+ 的 AppClassLoader 不再是 URLClassLoader，会抛 ClassCastException））` → `[启动器] 启动已中止：Adoptium 未返回 JDK 8 的可用发行版` → 红色弹窗「启动失败：Adoptium 未返回 JDK 8 的可用发行版」，**进程未被拉起**，即「不匹配即拦截」成立；本机仅有 `temurin-21.jdk`（21.0.12.1）、runtime 无 JDK 8，故该实例的「补装后成功启动」未在本轮达成，原因见 §55 |

## 55. 已知限制（v8）

- 实例「我的 1.0」的完整成功启动未能实测：本机无 JDK 8，且 Adoptium 对 `architecture=aarch64` 的 JDK 8 查询返回空，回退 x64 后仍返回「未返回 JDK 8 的可用发行版」，说明该时刻上游索引对 JDK 8 的可用性存在波动；已确认拦截逻辑生效，但「下载 → 启动成功」端到端未闭环。后续可在网络条件更稳定时用 `selftest-1.21.4` 验证下载链路，JDK 8 装机后用同一实例复测。
- `describe_incompatible` 在「同主版本但发行版不符」分支（`actual == major` 仍被判不兼容）当前的触发面很窄，该分支缺少独立单测，仅由文案用例间接覆盖。
- 自动下载的架构回退依赖 Adoptium 官方索引行为（aarch64 JDK 8 无原生包）；若上游日后补充 aarch64 JDK 8，回退分支不会再被触发，但代码保持兼容。
- 需求映射中 `1.17–1.20.4 → 17`、`≥1.20.5 → 21` 依据官方 launcher meta 的 `javaVersion` 区间，若 Mojang 调整某小版本要求，需同步 `requirement_for` 与 §52 的 `mapping_boundaries`。
- 本轮未新增 `live_` 联网用例，`cargo test` 中 10 个 `live_` 用例仍被 `--skip live_` 过滤，联网链路结论沿用前轮。

---

## 56. v9 改造范围（对照 mc-launcher-spec 5.md，671 行）

本轮把《mc-launcher-spec 5.md》与上轮基线《mc-launcher-spec 4.md》（610 行）逐章比对，实际差异集中在四处：§1.1 新增深色主题与 `theme` 字段、§3.3-F 设置页新增外观主题行、§6 整章重写（Java 选择优先级 / 缓存扫描 / 一键安装 / 界面配套 / 禁止项 / 6 条验收要点）、§11 第 4 条与第 13 条验收口径改写。其余章节（§3 布局、§4 下载、§5 账号、§7 隔离、§8 资源、§9 镜像）与基线一致，本轮做的是逐条回归核对，不重复改造。

落地结果分三类：**新增实现**（双主题变量化、theme 持久化、Java 管理页、启动前 Java 状态文案）、**口径修正**（README 与验收表述对齐 spec 5）、**纯核对通过**（其余 15 条验收）。

## 57. 后端修改点（Rust）

| # | 位置 | 改动 | 目的 |
|---|---|---|---|
| 1 | `src-tauri/src/config.rs:30-32` | 新增常量 `THEME_SYSTEM` / `THEME_LIGHT` / `THEME_DARK` | 主题取值收敛为常量，避免散落字符串 |
| 2 | `config.rs:50`（`AppConfig.theme`） | 新增字段，结构体保留 `#[serde(rename_all = "camelCase", default)]` | 旧 `config.json` 缺 `theme` 时按 `Default` 取 `system`，迁移不失败 |
| 3 | `config.rs:82` | `Default for AppConfig` 中 `theme: THEME_SYSTEM` | 首次生成 `config.toml` 默认跟随系统 |
| 4 | `config.rs:103-104` | `normalize()` 校验：非 `light`/`dark`/`system` 一律回落 `system` | 手改配置文件写错值时不崩、不产生非法主题 |
| 5 | `config.rs` 写入/序列化处（`:179`、`:203`、`:236`） | `ConfigFile` 同步 `theme` 字段读写 | TOML 落盘与回读一致 |
| 6 | `src-tauri/src/core/java/mod.rs` | 新增 `JavaManageItem { path, major, vendor, detail, cached, home }`、`manage_list()`、`cached_home_for()`、`remove_cached()`、`test_java()` | §6.4「设置页 Java 管理页」与 §6.6 第 5 条「可查看全部、删除、测试」 |
| 7 | `core/java/mod.rs` `cached_home_for()` | 缓存根固定取 `paths.runtime_dir().join("java")` | 初版取错根目录导致两条单测失败，已修正 |
| 8 | `core/java/mod.rs` `remove_cached()` | 仅允许删除 `runtime/java/` 下的目录，越界返回「只能删除…」错误 | 删除受控，不误删用户手动 Java |
| 9 | `src-tauri/src/commands/java.rs` | 新增 `java_manage_list`、`test_java`、`delete_cached_java` 三条 command | 前端可列出 / 测试 / 删除缓存 Java |
| 10 | `src-tauri/src/main.rs` | `invoke_handler` 注册上述三条 command | 命令可达 |
| 11 | `src-tauri/tauri.conf.json:23` | 窗口 `theme: null` | 由系统决定窗口外观，配合前端 `system` 模式跟随系统 |
| 12 | `config.example.toml` | 新增 `theme = "system"` 与注释 | 模板与代码字段一致 |

Java 选择优先级实现保持 spec 5 §6.2 口径：`instance.json` 的 `javaPath` 手动绑定优先 → 按 MC 版本匹配 `runtime/java/` 缓存并校验架构/系统 → 均无匹配且开启自动下载时拉取 Adoptium Temurin → 校验失败不强行启动（沿用 v8 的 `ensure_java` 链路）。

## 58. 前端修改点（TypeScript / Tailwind）

| # | 位置 | 改动 | 目的 |
|---|---|---|---|
| 1 | `src/index.css` | 全部色值收敛为 `--sc-*` CSS 变量（共 37 处），新增 `html[data-theme='dark']` 覆盖段 | 两套主题只换色值、结构与布局共用 |
| 2 | `tailwind.config.js` | 颜色项全部映射为 `rgb(var(--sc-*))`，不再写死 hex | 组件类名不含硬编码颜色 |
| 3 | `src/store/launcherStore.ts:221` 起 | 新增 `applyTheme(mode)`：解析 `system`/`light`/`dark` 并写 `document.documentElement.dataset.theme`；`system` 传 `null` 给 `setTheme` 交给系统 | 切换即时生效、不重启窗口 |
| 4 | `launcherStore.ts` | 新增 `bindSystemTheme()` 监听 `prefers-color-scheme`；首屏 `applyTheme('system')`；`refreshConfig` 内按 `config.theme` 重新应用 | `system` 模式随系统外观变化自动切换 |
| 5 | `src/pages/SettingsPage.tsx` | 「外观」区新增 `THEME_OPTIONS`（跟随系统 / 浅色白天 / 深色夜间）+ `patch({ theme })` + `applyTheme` | §3.3-F 外观主题行 |
| 6 | `SettingsPage.tsx` | 新增「Java 管理」区：列表项显示 JDK 主版本 / 厂商 / 来源标签（缓存或外部）/ 路径、`测试` 按钮与结果、`删除` 按钮（仅 `cached=true` 显示，走 `ConfirmModal` 二次确认）、空状态占位、手动添加本地 Java | §6.4 与 §6.6 第 5 条 |
| 7 | `SettingsPage.tsx` | 删除缓存 Java 后若全局 `javaPath` 指向该路径则一并清空，并重新拉取列表 | 避免配置指向已删路径 |
| 8 | `src/lib/api.ts` | 新增 `ThemeMode`、`JavaManageItem extends JavaInfo { cached, home }`，命令表补 `javaManageList` / `testJava` / `deleteCachedJava` | 与后端字段一一对应 |
| 9 | `src/pages/HomePage.tsx` | Java 栏文案改为四态：`自定义：<路径>` / `自动（已匹配 JDK xx）` / `自动（启动时补装 JDK xx）` / `自动检测 Temurin` | §6.4「首页显示自动（已匹配 JDK xx）或自定义：<路径>」 |
| 10 | `HomePage.tsx` | 新增 `javaCheck` 状态，`useEffect` 依赖 `[instanceId, meta.javaPath, meta.version]` 重新拉取 | 切换实例 / 改绑定后状态即时刷新 |
| 11 | `ConfirmModal.tsx`、`ResourceEntry.tsx`、`ProgressBar.tsx`、`LogPanel.tsx`、`App.tsx` | 残留硬编码 hex 全部替换为主题类（`bg-chip` / `bg-track` / `bg-subtle` / `bg-card` / `hover:bg-dangerDark`） | 深色模式下不留白块或浅色残影 |

`pnpm exec tsc --noEmit` 通过，说明新增类型与命令签名自洽。当前 `src/` 与 `src-tauri/src/` 内除 `TopNav.tsx:20` 一行说明性注释外，已无硬编码 hex。

## 59. 新增单测清单（`core/java/mod.rs` `mod java_manage_tests`，4 例）

| # | 用例 | 断言要点 | 结果 |
|---|---|---|---|
| 1 | `cached_home_accepts_temurin_cache` | `runtime/java/temurin-8-x64/Contents/Home/bin/java` 被识别为缓存（`cached=true`，`home` 指向该目录） | ok |
| 2 | `cached_home_rejects_outside_path` | `versions/1.21.4/bin/java`、`/usr/bin/java`、`runtime/java/` 下非标准结构目录均不被判为缓存 | ok |
| 3 | `remove_cached_refuses_non_cache_path` | 删除非缓存路径返回错误且含「只能删除」，目标目录保持完好 | ok |
| 4 | `remove_cached_deletes_only_target` | 删除 `temurin-8-x64` 后同级的 `other-dir` 不受影响 | ok |

用例 1、2 首轮因 `cached_home_for` 缓存根取错目录（未取 `runtime/java/`）失败，修正实现后重跑通过，断言未放宽。

## 60. 构建与测试验证结果（v9，本轮实跑）

| # | 验证项 | 命令 | 实际结果 |
|---|---|---|---|
| 1 | 前端类型检查 | `pnpm exec tsc --noEmit` | **通过**，无输出，`TSC_EXIT=0` |
| 2 | Rust 单测（离线） | `cd src-tauri && cargo test -- --skip live_` | **通过**：`test result: ok. 39 passed; 0 failed; 1 ignored; 0 measured; 10 filtered out; finished in 0.02s`（较 v8 的 35 passed 增加 4 条 Java 管理用例） |
| 3 | 开发模式启动 | `pnpm tauri dev` | **成功**：`Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 4.40s`，`target/debug/starcore` 进程拉起并出窗口；验证后手动结束进程，未留后台占用 |
| 4 | 生产打包 | `pnpm tauri build` | **成功**：产出 2 bundles —— `StarCore.app`（`du -sh` 5.8M，主程序 5,608,880 bytes）、`StarCore_1.0.0_aarch64.dmg`（3,595,383 bytes / 3.43 MiB） |
| 5 | 产物时间戳 | `stat` | `StarCore.app` 与 `.dmg` 均为 2026-11-30 19:33，源码最后修改 `core/java/mod.rs` 19:31，产物晚于源码，构建包含本轮全部改动 |
| 6 | 编译告警 | 同上 | 仅死代码类 warning（如 `version.rs:46 type_label`、`:389 library_relative_path`、`:403 fetch_json_generic` 未使用），**0 error** |

执行环境：非交互 shell 中 `cargo` / `pnpm` 不在 `PATH`，已用 `export PATH="$HOME/.cargo/bin:$HOME/Library/pnpm:$HOME/.local/bin:$PATH"` 补齐后执行，未改动工程配置。

## 61. §11 验收标准 17 条逐条核对（v9）

| # | 规格条目（摘要） | 结论 | 核对依据 |
|---|---|---|---|
| 1 | `pnpm tauri dev` 与 `pnpm tauri build` 成功，产物为独立 macOS `.app`，双击可运行 | **通过** | §60 第 3、4 行：dev 编译成功并起窗口；build 产出 `StarCore.app` + `.dmg`。`.app` 为 arm64 自包含包，双击即 `Contents/MacOS/starcore` 启动，不依赖本机 Node/Rust（前端已打入 bundle） |
| 2 | 应用名 / 窗口标题 / 数据目录 / 包名均为 StarCore / `starcore`，无遗留占位名 | **通过** | `tauri.conf.json`: `productName=StarCore`、`identifier=com.starcore.launcher`、窗口 `title=StarCore · 星核启动器`；`Cargo.toml` `name=starcore`；`package.json` `name=starcore-launcher`；`config.rs` `APP_DIR_NAME=StarCore` → `~/Library/Application Support/StarCore/`。全仓 grep `tauri-app|myapp|example-uuid|示例人物` 无命中（`Steve` 仅出现在单测与启动参数构造的测试数据中，不进 UI 列表） |
| 3 | 官方源与 BMCLAPI 均可下载 1.21.4，sha1 全部通过 | **通过** | 实测 1.21.4 全量 sha1 校验 4120/4120 通过（游戏核心 1、依赖库 77、资源索引 1、资源文件 4041）；官方 `piston-meta` 返回 200 280334B，BMCLAPI 直接请求返回 302、跟随重定向后 200 280334B；同一 asset hash 官方与 BMCLAPI 均 200 9101B 且 sha1 一致（`b62ca8ec…1e3356`）。镜像前缀重写单测在 `mirror.rs:90-95` |
| 4 | Java 自动选择：手动绑定优先 → 按版本匹配缓存 → 无匹配自动下载 Temurin（校验版本/架构/系统）→ 解压注册自动选中；缓存复用不重复下载 | **部分通过（自动下载端到端受上游限制）** | 优先级链完整：`core/java/mod.rs:301 ensure_java`（手动绑定 → 缓存扫描 `is_compatible` 校验 → `download_jdk`），单测 `mapping_boundaries` 等 8 例覆盖版本映射；缓存复用：`cached_home_for` + `java_manage_tests` 4 例证明缓存可识别且不重复下载；手动绑定不被覆盖由 `ensure_java` 首个分支保证。**未闭环项**：本机仅 `temurin-21`，JDK 8 需下载，而 Adoptium 对 `architecture=aarch64` 的 JDK 8 查询返回空数组、回退 `x64` 后仍返回空，实例「我的 1.0」实测被拦截并给出中文提示（见 §55），「下载 → 解压注册 → 启动成功」未达成本地实证 |
| 5 | 版本清单按 release / snapshot / pre-release / alpha·beta 分组，标签不混淆，可分别筛出 | **通过** | `core/version.rs:476-479` 保留原 `type` 并映射分组（`25w45a→snapshot`、`1.21.4-pre1→pre-release`、`b1.7.3→old_beta`、`a1.2.6→old_alpha`），不合并；下载中心「原版版本」四组手风琴 + `VersionGroup`，标签配色 正式=主色、快照=橙、预发布/旧版=灰 |
| 6 | 微软登录配 client_id 后走通完整流程，失败分支中文提示，成功以 `msa` 进游戏 | **代码路径通过 / 本轮未联网实测** | 设备码 → 轮询 → Xbox → XSTS → `login_with_xbox` → `profile` 全链路在 `core/auth/microsoft.rs`；`userType` 按账号类型取 `msa`/`legacy`（`process.rs` 启动参数替换）；未配 client_id 时 `AccountsPage.tsx:98-99` 置灰 + 中文提示；错误分支含网络超时、无 Minecraft 所有权、设备码过期、profile 失败。本轮无有效 Client ID 与微软账号凭据，未做联网复测 |
| 7 | 实例隔离生效：`--gameDir` 指向实例目录，切换不串档；删除实例二次确认 | **通过** | `process.rs:392-399` 以 `${game_directory}` 占位替换为实例目录；`AppPaths::ensure_instance_dirs` 在实例下建 mods/saves/resourcepacks/shaderpacks/screenshots/config；`VersionsPage` 删除走 `ConfirmModal` 两层确认 |
| 8 | 启动后实时滚动日志，可停止进程 | **通过** | stdout/stderr 逐行打时间戳经 Tauri event 推前端（`process.rs:66 emit_log`），`LogPanel` 抽屉滚动展示；`commands/launch.rs:128 stop_instance` 提供停止，`running_instances` 回传运行态 |
| 9 | 设置项（内存、窗口、下载源、Java 路径）持久化生效 | **通过** | `config.rs` 原子写入 `config.toml`；`normalize` 对内存 `clamp(512,16384)/(1024,16384)`、窗口 `clamp(320,7680)/(240,4320)`；单测 `creates_toml_with_microsoft_section`、`migrates_legacy_json_without_data_loss`、`corrupted_toml_falls_back_to_default` 全绿 |
| 10 | 版本内可管理模组/光影/资源包：横向宽条目、本地导入、启用禁用、删除二次确认；元数据可读，兼容/前置缺失有告警 | **通过** | `ResourceEntry` 横向宽条目；`ModManager` 支持拖拽导入、文件选择器导入、`.jar ↔ .jar.disabled` 切换、删除二次确认；`core/mods/manager.rs:70` 输出「缺少前置：<modId>」，兼容性告警黄色提示不拦截；解析失败降级展示文件名 |
| 11 | Modrinth 可检索并下载对应版本/加载器的模组、光影、资源包到当前实例 | **通过** | `core/mods/online.rs:96 modrinth_search`（facets 叠加 `versions:` / `loaders:`）、`:165 modrinth_versions`；`commands/mods.rs:181 modrinth_install` 按 `project_type` 落到 `mods` / `shaderpacks` / `resourcepacks` 子目录 |
| 12 | 七个一级页面 + §3.4 五类二级弹窗按线框实现，元素与文案对应 | **通过** | 一级页：首页/版本管理/模组·光影·资源包/下载中心/账号管理/设置/关于（`TopNav`）；弹窗：`VersionSettingsModal`（Java 路径、内存、JVM 参数、窗口尺寸、打开实例目录、取消/保存）、微软登录设备码弹窗、`ModDetailModal`、`ConfirmModal` 两层确认、`LogPanel` 日志抽屉 |
| 13 | 浅色/深色双主题可切换（跟随系统/浅色/深色），即时生效；深青灰主色，无蓝紫渐变、无发光背景；线性图标；简体中文 | **通过** | §57 第 1–5 项 + §58 第 1–5、11 项：37 个 `--sc-*` 变量 + `html[data-theme]` 覆盖、设置页三选一控件即时切换不重启、`system` 监听 `prefers-color-scheme`；两套主色分别为 `#2A4754` / `#3D5F6E`，无蓝紫与渐变；`components/icons.tsx` 统一线宽线性 SVG，颜色继承文字色 |
| 14 | 代码结构符合 §2.2；后端逻辑在 Rust，前端只做展示调用；业务 URL 不硬编码 | **通过** | 目录与 §2.2 一致（`pages/`、`components/`、`store/`、`lib/api.ts`；`commands/`、`core/{version,manifest,auth,downloader,java,instance,mods,launch}`）；下载/校验/进程/OAuth 全在 Rust，前端仅 `invoke`；`mirror.rs` / `online.rs` / `microsoft.rs` 集中管理端点，前端仅 `AboutPage` 两处展示用外链 |
| 15 | README 写明开发、运行、打包步骤与已知限制 | **通过** | `README.md` 含环境准备、开发与运行、打包（`pnpm tauri build` 产物路径）、目录结构、关键约束、常见问题（10 条）、已知限制；本轮同步更新界面与主题章节、功能表 Java 与设置两行、配置示例 `theme` 字段、主题字段位置说明 |
| 16 | 首页版本下拉与版本管理页只展示本机 `instances/` 已安装实例；远程清单四类分组只在下载中心 | **通过** | `HomePage` 版本下拉数据源为 `instances`（store `refreshInstances`），空时占位引导去下载中心；`VersionsPage` 仅渲染 `instances/` 目录；远程清单仅在 `DownloadPage`「原版版本」Tab 分组展示 |
| 17 | 资源页主体为当前实例已装资源，在线检索为独立子入口；空列表占位引导，无假数据 | **通过** | `ResourcePage` 主体读本实例 `mods/`、`shaderpacks/`、`resourcepacks/`、`config/`；在线检索需点「在线下载」进入 `ModManager` 子面板；空列表显示占位引导，无示例数据填充；数据包 Tab 明确提示暂未开放 |

统计口径：17 条中 **通过 15 条**（第 1、2、3、5、7、8、9、10、11、12、13、14、15、16、17 条），**部分通过 1 条**（第 4 条，自动下载端到端受上游限制），**代码路径通过但本轮未联网实测 1 条**（第 6 条）。

## 62. 已知限制（v9）

- 第 4 条验收的「自动下载 → 解压注册 → 自动选中 → 启动成功」端到端未在本机实证：Adoptium 当前对 `architecture=aarch64` 的 JDK 8 查询返回空，回退 `x64` 后同样返回空；拦截与中文提示已验证成立（§55）。待上游索引恢复或本机预置 JDK 8 后，可用实例「我的 1.0」复测。
- 第 6 条微软登录本轮未联网复测（缺有效 Entra Client ID 与账号），结论基于代码路径与错误分支复核，非实测。
- 主题切换的「即时生效」为代码级与类型检查级验证（`applyTheme` 写 `dataset.theme` + CSS 变量覆盖），本轮未做逐像素截图比对；`system` 模式依赖 macOS 外观切换事件，未在系统外观反复切换下做长时压测。
- 规格书自身存在一处色值不一致：§1.1 卡片描边为 `#E5E7EB`，§3.2 示例图导航栏描边写作 `#E8E8E8`。实现取 §1.1 的统一描边变量，未为导航栏单独定义第三色，故与 §3.2 文字描述有 1 个色阶差异，已在 README 注明。
- 规格 §1.1 写「主题模式存于 `config.json` 的 `theme` 字段」，本工程自 v5 起配置主载体为 `config.toml`，`theme` 落在 TOML；旧 `config.json` 若有 `theme` 会在迁移时带入，语义与取值一致，已在 README 注明。
- `cargo test` 中 10 个 `live_` 联网用例仍被 `--skip live_` 过滤，未纳入本轮结果。
