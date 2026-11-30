---
AIGC:
    Label: "1"
    ContentProducer: 001191440300708461136T1XGW3
    ProduceID: 84b07ee867b510758d7216074c102d78_4f123ac3eb1d11f1b0c5525400cd780f
    ReservedCode1: YIqR6Hn4wg5kGk6DyPDv1e3hZ9JpIOgCSzk+u+ruhtdd9kEL6jmAgpnaY65wY9i1j5ELqmiD1L+SSX3c+gtoxJEo/UtiSO951oNFZTjPdCSitSW3YbWtOIaFr0MmIlgtSrWgV3q3azr6QWZP0JMXlS6c2Qo3nfOl8fFGZKe3F0DKOkaEwR3gdBjgNvM=
    ContentPropagator: 001191440300708461136T1XGW3
    PropagateID: 84b07ee867b510758d7216074c102d78_4f123ac3eb1d11f1b0c5525400cd780f
    ReservedCode2: YIqR6Hn4wg5kGk6DyPDv1e3hZ9JpIOgCSzk+u+ruhtdd9kEL6jmAgpnaY65wY9i1j5ELqmiD1L+SSX3c+gtoxJEo/UtiSO951oNFZTjPdCSitSW3YbWtOIaFr0MmIlgtSrWgV3q3azr6QWZP0JMXlS6c2Qo3nfOl8fFGZKe3F0DKOkaEwR3gdBjgNvM=
---









# StarCore 星核启动器

StarCore Launcher 是一个面向 Minecraft Java 版的桌面启动器，技术栈为 **Tauri 2（Rust 后端）+ React 18 + TypeScript + Vite + TailwindCSS（前端）**。

- 中文界面名：星核启动器
- 应用名 / `.app` 显示名：StarCore
- Rust crate / 包名：`starcore`
- 窗口标题：`StarCore · 星核启动器`
- 数据目录（macOS）：`~/Library/Application Support/StarCore/`

---

## 界面与主题（v9：浅色 / 深色双主题 + 顶部横向导航 + 首页左右两栏）

主题模式存于 `config.toml` 的 `theme` 字段，取值 `system`（跟随系统，默认）/ `light`（白天）/ `dark`（夜间），在「设置 → 外观主题」切换，**即时生效、不重启窗口**；`system` 模式监听 `prefers-color-scheme` 变化自动跟随系统。两套主题共用同一套结构与布局，只替换色值（前端色值全部收敛为 `src/index.css` 中的 CSS 变量 `--sc-*`，由 `html[data-theme]` 切换，`tailwind.config.js` 只映射变量、不再写死 hex）。

**浅色（白天模式）**

| 用途 | 色值 |
|---|---|
| 页面背景 | `#FFFFFF` |
| 卡片 / 导航栏底色 | `#FFFFFF` |
| 卡片悬浮底（仅 hover 局部） | `#F3F5F6` |
| 卡片描边 / 分割线 | `#E5E7EB` |
| 主强调色（深青灰） | `#2A4754`，hover `#223A45` |
| 成功 / 运行中、警告、危险 | `#16A34A` / `#D97706` / `#D64545` |
| 标题文字 / 次要文字 | `#111820` / `#606770` |

**深色（夜间模式）**

| 用途 | 色值 |
|---|---|
| 页面背景 | `#17191C` |
| 卡片 / 导航栏底色 | `#212428` |
| 卡片悬浮底（仅 hover 局部） | `#2A2E33` |
| 卡片描边 / 分割线 | `#34393F` |
| 主强调色（按钮填充提亮版） | `#3D5F6E`，hover `#4A7080` |
| 成功 / 运行中、警告、危险 | `#22c55e` / `#f59e0b` / `#ef4444` |
| 标题文字 / 次要文字 | `#F3F4F6` / `#9CA3AF` |

- 品牌主色家族固定为深青灰系，两套主题都**不含亮蓝 / 蓝紫 / 主色渐变 / 发光粒子背景**；颜色只用于按钮、选中 Tab、类型标签、进度条、状态圆点等局部组件，页面背景与大卡片不做主色大面积填充。
- 图标为统一线宽的简约线性 SVG（`components/icons.tsx`），颜色继承文字色，深色模式下随文字反相，不固定白底。

- 布局为**顶部横向导航栏 + 下方主内容区**：导航栏高 56px，卡片底色 + 底部 1px 描边（统一使用 §1.1 的描边色 `#E5E7EB`；规格 §3.2 示例图另有 `#E8E8E8` 写法，实现取 §1.1 的统一定义），左侧 `✦ StarCore` 标识，右侧横排七个一级页面；下方内容区整块承载页面（纯白背景、卡片白底），统一内边距 24px、卡片纵向间距 16px；导航栏不做左侧竖排，无深色侧栏、无蓝紫渐变、无发光粒子。
- 七个一级页面：首页 / 版本管理 / 模组·光影·资源包 / 下载中心 / 账号管理 / 设置 / 关于。当前项为主色文字 + 浅青灰底圆角。
- 页面内二级分类（如下载中心的原版版本 / Mod / 整合包 / 数据包 / 资源包 / 光影包）一律为**内容区顶部横排 Tab**，不做左侧竖排二级菜单。
- 首页为 **PCL2 式左右两栏**（v7）：左栏竖排操作区，自上而下为「正版 / 离线」账号类型切换 → 头像占位 → 账号下拉 → 版本下拉 → 深青灰 `启动游戏` 大按钮 → `版本选择` / `版本设置` 次级按钮；右栏为信息主区，含 Java / 内存 / 分辨率三张信息卡与最近启动记录，无数据时显示占位文字。原横向一条式启动条已取消。
- 首页版本下拉的数据源**只有本机 `instances/` 已安装实例**；无实例时下拉置灰为「暂无已安装实例」并给出前往下载中心的引导链接，不会填入任何远程可下载版本。
- 版本管理页（v7）只展示本机 `instances/` 已安装实例：顶部「新建实例」「导入本地版本」「刷新」，列表每条含实例名、MC 版本、加载器、Java 版本、内存与类型标签（正式=主色、快照=橙、预发布/旧版=灰），条目右侧 `⋯` 菜单含启动 / 版本设置 / 重命名 / 删除；无实例时显示空状态引导，不填充样例数据。
- 远程版本清单的四组手风琴（正式版 / 快照版 / 预发布 / 旧版本 Alpha·Beta）**只出现在下载中心「原版版本」Tab**，点击下载安装后才在版本管理页生成实例条目。
- 模组 / 光影 / 资源包页主体为当前实例已装资源列表（数据源是本实例的 `mods/` `shaderpacks/` `resourcepacks/`），在线检索下载降级为页面底部「在线下载模组 / 光影 / 资源包」按钮展开的独立子面板，下载完成后回到本地列表；空列表显示占位引导，不使用假数据。
- 二级弹窗：版本设置、微软登录（设备码）、模组详情、两层二次确认、底部日志抽屉，均为白底卡片、遮罩半透明、圆角 12px。
- 主按钮深青灰纯色填充白字，次按钮白底 + 描边 + 主色文字；不使用渐变按钮。
- 卡片圆角 10–12px，投影 `0 1px 3px rgba(16,24,40,0.08)`；交互过渡 150ms。
- 字体：界面 PingFang SC / Noto Sans CJK 回退系统无衬线；日志等宽（SF Mono / JetBrains Mono / Menlo）。

---

## 功能

| 模块 | 能力 |
|---|---|
| 版本下载 | 拉取官方版本清单（缓存 + 后台刷新），在**下载中心「原版版本」Tab**按 **正式版 / 快照版 / 预发布 / 旧版本 Alpha·Beta** 四组手风琴分组展示（标题带数量）（`type` 原样保留 `release` / `snapshot` / 预发布标记 / `old_beta` / `old_alpha`，不合并成一类）；下载 client jar、依赖库、资源文件，并发 8、失败重试 3 次、sha1 校验、Range 断点续传 |
| 下载源 | 官方 Mojang / BMCLAPI 镜像一键切换（`mirror.rs` 统一前缀重写） |
| Java | 扫描系统 Java 并解析主版本；选择优先级为**实例手动绑定（`instance.json` 的 `javaPath`）→ 按 MC 版本匹配 `runtime/java/` 缓存 JDK → 无匹配时自动下载 Temurin**（按 §6.1 映射：≤1.16.5→8，1.17–1.20.4→17，≥1.20.5→21）；扫描缓存时校验 CPU 架构（arm64 / x64）与操作系统，不兼容不选用；已有缓存直接复用、不重复下载；手动绑定不会被自动逻辑覆盖；下载解压后自动注册选中，校验失败不强行启动。设置页「Java 管理」可查看全部缓存 Java（版本 / 架构 / 来源 / 路径）、测试可用性、删除缓存、手动添加本地 Java |
| 账号 | 离线账号（`OfflinePlayer:<name>` 的 MD5 按 `UUID.nameUUIDFromBytes` 规则生成 v3 UUID）；微软正版**设备码登录全流程可跑通**（申请设备码 → 打开校验网址 → 按 interval 轮询令牌 → Xbox / XSTS / Minecraft 认证 → 拉取玩家资料 → 写入账号，成功后以 `msa` 身份启动），Client ID 从 `config.toml` 读取，未配置时入口置灰并提示「未配置微软登录客户端」 |
| 实例 | 每实例独立目录（mods / saves / resourcepacks / shaderpacks / screenshots），元数据 `instance.json`，新建 / 重命名 / 删除（两层确认）；设置页「版本隔离」关闭时多实例共用 `instances/_shared` 游戏目录 |
| 启动 | 组装 JVM / 游戏参数（含 `arguments` 与旧版 `minecraftArguments` 双路径、natives 解压、classpath 拼接、实例自定义 JVM 参数），`--gameDir` 指向实例目录，实时把 stdout/stderr 推送到日志抽屉，可停止进程 |
| 模组 | 本地扫描 + `fabric.mod.json` / `mods.toml` / `neoforge.mods.toml` 元数据解析；启用禁用（后缀切换 `.jar.disabled`）；本地导入；删除（两层确认）；加载器不兼容、MC 版本不匹配、缺少前置、重复模组四类告警 |
| 光影 / 资源包 | 本地列表、设为当前光影、取消、导入、删除、打开目录；`pack.mcmeta` 解析；未装 Iris/OptiFine 时给出提示 |
| 在线源 | Modrinth 搜索 / 版本列表 / 下载安装（按实例 MC 版本 + 加载器过滤）；CurseForge 无 API Key 时置灰 |
| Fabric | 拉取 Fabric meta，合并 profile json，安装加载器库（在线源模式） |
| 设置 | **外观主题（跟随系统 / 浅色白天 / 深色夜间，即时生效）**、Java 路径（自动检测 / 手动选择）、**Java 管理（缓存列表 / 测试 / 删除 / 手动添加）**、Java 自动下载开关、内存上下限、窗口尺寸、下载源、版本隔离开关、网络代理（无 / 系统 / 自定义 http·https·socks5）、日志输出开关、数据目录查看与打开、「微软 OAuth Client ID」与 CurseForge Key 填写；统一写入 `config.toml` |

---

## 环境准备

- Node.js 20 LTS 及以上（开发机实测 v22.12.0）
- pnpm 9（`npm i -g pnpm`）
- Rust 工具链（rustup，stable，rustc ≥ 1.77）
- Xcode Command Line Tools（macOS 构建必需）

```bash
# Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

# 前端依赖
pnpm install
```

---

## 开发与运行

```bash
# 开发模式（Vite dev server + Tauri 窗口）
pnpm tauri dev

# 仅前端（浏览器调试，不带 Rust 后端）
pnpm dev

# 类型检查 + 前端构建
pnpm build
```

首次启动会在 `~/Library/Application Support/StarCore/` 下生成 `config.toml`、`accounts.json` 与各资源子目录。

---

## 配置（config.toml）

运行时配置为 TOML 格式，模板见仓库根目录 [`config.example.toml`](config.example.toml)。

```bash
# 从模板生成本地私有配置（config.toml 已在 .gitignore 中，不入库）
cp config.example.toml config.toml
```

```toml
# 标量配置在前
theme = "system"                 # system（跟随系统，默认）/ light / dark
download_source = "official"
default_min_memory_mb = 2048
default_max_memory_mb = 4096
version_isolation = true

# 表段在后（TOML 语法要求）
[auth.microsoft]
ms_client_id = ""

[auth.curseforge]
api_key = ""
```

读取顺序（每次启动）：

1. 数据目录 `~/Library/Application Support/StarCore/config.toml`
2. 旧版 `config.json`（存在时自动迁移为 TOML，旧文件改名 `config.json.migrated-<时间戳>` 保留，不丢数据）
3. 仓库根 / 程序同目录的 `config.toml`（首次启动导入一次，便于开发者本地调试）
4. 内置默认值

> **主题字段位置**：规格书 §1.1 写作「存于 `config.json` 的 `theme` 字段」，本工程自 v5 起配置主载体已迁为 TOML，因此 `theme` 落在 `config.toml`；旧版 `config.json` 中若已有 `theme`，迁移时会一并带入 TOML，语义与取值（`system` / `light` / `dark`）与规格一致。

> **源码中不存在任何硬编码 Client ID**：微软登录只从 `config.toml` 的 `[auth.microsoft] ms_client_id` 读取。设置页「微软 OAuth Client ID」保存后同样写入该字段，二者等价。

---

## 微软登录（Entra 应用注册）

微软正版登录使用 **OAuth 2.0 设备码流程**，需要一个自己的 Entra 应用来充当客户端。本仓库不内置 Client ID，请按以下步骤自行申请（免费，无需信用卡），耗时约 3 分钟。

1. 浏览器打开 <https://entra.microsoft.com> 并登录（任意个人 Microsoft 账号即可）。
2. 左侧进入 **标识 → 应用注册**，点 **新建注册**。
3. 名称填 `StarCore Launcher`；**受支持的帐户类型**选择 **「任何组织目录中的帐户和个人 Microsoft 帐户」**（第三项）。
4. 点 **注册**。在应用概览页复制 **应用程序(客户端) ID**。
   - ⚠️ 复制的是「应用程序(客户端) ID」，**不是**「目录(租户) ID」，也不是「对象 ID」。
5. 左侧 **管理 → 认证** → **添加平台** → 选择 **「移动和桌面应用」**；在「自定义重定向 URI」中填入
   `https://login.microsoftonline.com/common/oauth2/nativeclient`，点 **配置**。
6. 同一页面下拉到 **高级设置**，把 **「允许公共客户端流」** 选为 **是**（设备码流程必需），点 **保存**。
7. 把复制的 Client ID 填入启动器 **设置 → 微软 OAuth Client ID**，或在 `config.toml` 中写：

   ```toml
   [auth.microsoft]
   ms_client_id = "你的应用程序(客户端) ID"
   ```

8. 回到「账号管理」，点「添加微软账号」，按弹窗显示的 `aka.ms/devicelogin` 地址与代码完成授权。

**关于 API 权限**：不需要在「API 权限」页手动添加任何 Xbox 相关权限。设备码请求会动态携带 scope `XboxLive.signin offline_access`，Xbox Live / XSTS / Minecraft 的令牌交换由启动器在本地完成。

**关于 Minecraft 服务审批**：微软对调用 `api.minecraftservices.com` 的应用有额外白名单。若出现「当前ClientID未通过微软Minecraft服务审批，无法使用微软登录，仅离线账号可用」，说明该 Client ID 未被放行，此时仍可正常使用离线账号。

### 登录链路（8 步）

| 步骤 | 请求 | 说明 |
|---|---|---|
| 1 | `POST https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode` | 携带 `client_id` 与固定 scope `XboxLive.signin offline_access` |
| 2 | 上一步响应 | 返回 `verification_uri` / `user_code` / `expires_in` / `interval`，弹窗展示并自动打开浏览器 |
| 3 | `POST https://login.microsoftonline.com/consumers/oauth2/v2.0/token` | 按服务端下发的 `interval` 轮询，携带 `device_code` 与 `grant_type=urn:ietf:params:oauth:grant-type:device_code` |
| 4 | 上一步响应 | 拿到微软 `access_token` / `refresh_token` |
| 5 | `POST https://user.auth.xboxlive.com/user/authenticate` | `RelyingParty=http://auth.xboxlive.com`，换取 Xbox Live 令牌 |
| 6 | `POST https://xsts.auth.xboxlive.com/xsts/authorize` | `RelyingParty` 固定 `rp://api.minecraftservices.com/`，`SandboxId=RETAIL` |
| 7 | `POST https://api.minecraftservices.com/authentication/login_with_xbox` | `identityToken=XBL3.0 x=<uhs>;<xsts_token>` |
| 8 | `GET https://api.minecraftservices.com/minecraft/profile` | 得到玩家名 / UUID / 皮肤，写入账号并持久化 token |

`access_token` 过期后用 `refresh_token` 静默刷新；刷新失败（`invalid_grant`）提示重新登录。

### 错误提示对照

| 触发条件 | 提示文案 |
|---|---|
| Client ID 未填写 | 未配置微软登录客户端（登录按钮置灰） |
| Client ID 非法 / 未通过审批（`AADSTS700016`、`invalid_client`、`unauthorized_client` 等） | 当前ClientID未通过微软Minecraft服务审批，无法使用微软登录，仅离线账号可用 |
| 账号无 Minecraft Java 版所有权（XSTS `XErr=2148916233`、`login_with_xbox` 401/403、profile 404） | 该微软账号没有购买Minecraft Java版 |
| 网络超时 / 不可达 | 网络无法访问微软Xbox接口，请检查网络 |

---

---

## 打包

```bash
# macOS .app（Apple Silicon）
pnpm tauri build --bundles app
# 产物：src-tauri/target/release/bundle/macos/StarCore.app

# 同时产出 dmg
pnpm tauri build

# Linux AppImage / Windows exe
pnpm tauri build --bundles appimage
pnpm tauri build --bundles nsis
```

图标源图位于 `src-tauri/icons/source.png`（1024×1024），重新导出各平台图标：

```bash
pnpm tauri icon src-tauri/icons/source.png
```

---

## 目录结构

```
starcore-launcher/
├─ config.example.toml          # 配置模板（入库）；本地 config.toml 已在 .gitignore
├─ .gitignore                   # 忽略 config.toml / config.json / 构建产物
├─ src/                         # React 前端
│  ├─ main.tsx / App.tsx / index.css
│  ├─ pages/                    # HomePage / VersionsPage / ResourcePage / DownloadPage / AccountsPage / SettingsPage / AboutPage
│  ├─ components/               # TopNav / ConfirmModal / LogPanel / ProgressBar / VersionGroup / ResourceEntry / FilterBar / ModManager / MicrosoftLoginModal / VersionSettingsModal / ModDetailModal / icons
│  ├─ store/launcherStore.ts    # zustand 状态
│  └─ lib/api.ts                # invoke 封装与事件订阅
└─ src-tauri/
   ├─ Cargo.toml                # package.name = "starcore"
   ├─ tauri.conf.json           # productName = "StarCore"
   ├─ icons/
   └─ src/
      ├─ main.rs                # 入口、AppState、命令注册
      ├─ config.rs              # AppPaths / AppConfig / TOML 读写与迁移 / 代理 / HTTP client
      ├─ commands/              # Tauri 命令层（mod / instance / account / download / java / launch / resource）
      └─ core/
         ├─ version.rs          # 清单与版本 json 解析、rules 判定
         ├─ manifest.rs         # 实例元数据读写
         ├─ auth/               # offline / microsoft（设备码 OAuth）
         ├─ downloader/         # fetcher（并发/重试/sha1/续传）、mirror（源替换）
         ├─ java/               # detect / adoptium
         ├─ instance/           # 实例目录布局
         ├─ mods/               # metadata / manager / online
         └─ launch/             # classpath / process
```

运行时数据目录：

```
StarCore/
├─ config.toml        # 运行时配置（TOML，本地私有）
├─ config.json.migrated-<时间戳>   # 由旧版 config.json 迁移后保留
├─ accounts.json
├─ runtime/          # 自动下载的 Temurin JDK
├─ versions/         # 版本 json 与 client jar
├─ libraries/        # 依赖库
├─ assets/           # 资源对象（objects/<两位前缀>/<hash>）
├─ instances/        # 各实例隔离目录
└─ logs/
```

---

## 关键约束

- 下载、校验、进程拉起全部在 Rust 后端完成，前端只负责展示与调用（`@tauri-apps/api` 的 `invoke`）。
- 所有业务 URL 集中在 `core/downloader/mirror.rs` 与各模块常量，前端无硬编码下载地址。
- **源码中不硬编码任何 Client ID / API Key**：微软 OAuth Client ID 只从 `config.toml` 的 `[auth.microsoft] ms_client_id` 读取，便于仓库公开托管。
- 日志中 accessToken 统一脱敏为 `***`。
- 模组 / 光影 / 资源包只写入实例目录，不触碰共享的 `versions` / `libraries` / `assets`。

---

## 常见问题

**1. 启动时报「未找到可用 Java」**
设置页点「重新下载 / 准备 Java」，或手动选择 JDK 路径；也可 `java -version` 确认系统 Java 主版本是否满足该 MC 版本要求。

**2. 下载很慢或 sha1 校验失败**
设置页切换为 BMCLAPI 镜像后重试。校验失败的单个文件会被删除重下，连续失败 3 次会在日志与提示中报告具体文件名。

**3. 提示版本文件不完整**
先删除 `~/Library/Application Support/StarCore/versions/<版本>/` 与对应 `assets` 索引后重新创建实例下载，或直接重新点「创建实例并下载」。

**4. 模组/光影不生效**
- 模组需与实例加载器一致（Fabric 实例只能装 Fabric 模组），列表中的黄色告警表示可能不兼容。
- 光影需要实例已安装 Iris（Fabric/NeoForge）或 OptiFine，光影页顶部会提示是否已检测到。
- 光影画质选项在游戏内「视频设置 → 光影」中调整，启动器不提供内嵌配置。

**5. CurseForge / 微软登录不可用**
打开「设置」，在「微软 OAuth Client ID」或「CurseForge Key」中填入对应凭据后保存（写入 `config.toml`）；未配置时对应入口置灰并提示「未配置微软登录客户端」，不影响其它功能。微软 Client ID 的申请步骤见上文「微软登录（Entra 应用注册）」。

**6. 删除实例会删掉已下载的游戏版本吗**
不会。实例目录独立；`versions` / `libraries` / `assets` 为共享资源，删除实例只移除该实例目录。

**7. 启动后立刻崩溃，日志提示 `Only one quick play option can be specified`（退出码 255）**
- 原因：1.20.1 及之后的版本 json 在 `arguments.game` 中带了 `--quickPlayPath` / `--quickPlaySingleplayer` / `--quickPlayMultiplayer` / `--quickPlayRealms` 四组条目的占位符参数，这些条目只有 `features` 规则、没有 `os` 规则。旧版 `args_rules_allow()` 把 `features` 判定嵌在 `os` 判定内部，导致这几组参数被整体放行，占位符值（如 `${quickPlaySingleplayer}`）替换为空后仍以「参数名 + 空值」形式传给游戏，主类 `net.minecraft.client.main.Main` 检测到多个 quick play 选项即抛 `IllegalArgumentException` 并退出。
- 已修复（v6）：
  1. `core/launch/classpath.rs` 的 `args_rules_allow()` 将 `features` 判定与 `os` 判定解耦，新增 `feature_enabled()` / `features_match()`，启动器不启用任何可选特性（demo / 自定义分辨率 / quick play），因此声明特性为 true 的规则一律不匹配。
  2. `core/launch/process.rs` 新增 `sanitize_game_args()` 做兜底清理：任何「`--参数名` + 空串 / 未替换占位符」的成对参数整对丢弃，不留空值也不留裸参数；quick play 类参数严格只保留一个；无值开关（如 `--demo`）与正常有值参数（`--username`、`--gameDir` 等）原样保留。
- 若使用旧版本启动器，请升级到本次构建；已在本地 26.3 实测进入主菜单，日志中不再出现该异常。

**8. 配置写在哪里，为什么仓库里没有 config.toml**
`config.toml` 是本地私有配置（含 Client ID / API Key），已加入 `.gitignore`，不入库。仓库只提供 `config.example.toml` 模板，复制后填写即可；旧版 `config.json` 会在首次启动时自动迁移为 TOML，原文件改名保留。

**9. 启动 Legacy Forge / LaunchWrapper 版本崩溃，提示 `ClassCastException: AppClassLoader cannot be cast to URLClassLoader`（退出码 1）**
- 原因：旧版 Forge（MC ≤ 1.13 的 `net.minecraftforge:forge:1.x-...`）与 1.6 之前的原版都靠 **LaunchWrapper** 启动，`net.minecraft.launchwrapper.Launch` 在构造时把当前 `AppClassLoader` 强制转换成 `URLClassLoader` 以注入 tweak class。Java 8 的 `AppClassLoader` 继承自 `URLClassLoader`，而 **Java 9+ 将 `AppClassLoader` 改继承 `BuiltinClassLoader`，与 `URLClassLoader` 解绑**，转换必然失败并抛 `ClassCastException`，虚拟机随即退出（退出码 1，游戏侧无其他报错）。
- 判断方法：日志栈顶出现 `net.minecraft.launchwrapper.Launch.<init>`（其下依次为 `Launch.main`、游戏主类），异常类型为 `java.lang.ClassCastException` 且信息含 `AppClassLoader cannot be cast to URLClassLoader`，进程退出码为 1；对应用例的加载器为 Forge / LaunchWrapper 且 MC 版本 ≤ 1.13。
- 解决方式：
  1. 在「版本设置」→「Java 路径」改用 **JDK 8**（Temurin 8 / Zulu 8 均可），保存后重新启动；
  2. 或打开「设置 → Java 自动下载」，启动器会按实例推导出「需要 JDK 8」，自动下载 Temurin 8 并复用本实例的 Java 路径；
  3. 已内置启动前预检：Java 主版本与实例要求不符时**直接拒绝启动**（不会拉起游戏进程），日志面板输出以 `[启动器] 启动已中止：` 开头的中文提示，版本设置弹窗与设置页的「Java 兼容性 / Java 状态」行同步显示「当前实例需 JDK X，检测到 Java Y（不兼容），请在设置或版本设置中改用 JDK X，或开启「Java 自动下载」」。
- 注意：macOS aarch64 上 Adoptium 无 JDK 8 原生包，启动器会自动回退到 x64 发行版，经 Rosetta 运行；若下载失败会同时给出「需要 JDK 8 / 当前 Java 21」与下载失败原因。

---

## 已知限制

- 微软正版登录需自备 Entra 应用（在设置页填写「微软 OAuth Client ID」后即可完整走通设备码流程）；未配置时入口置灰。源码不内置任何 Client ID，仓库开箱需按「微软登录（Entra 应用注册）」自行申请。
- 部分 Client ID 若未通过微软 Minecraft 服务审批，会提示「当前ClientID未通过微软Minecraft服务审批，无法使用微软登录，仅离线账号可用」，此时仍可使用离线账号。
- CurseForge 需要 API Key，未配置时置灰。
- OptiFine 未接入自动下载（非 Mojang 官方渠道）。
- 光影「当前光影」仅写入实例配置，实际生效仍依赖游戏内选择（不同版本透传方式不同）。
- 打包产物为未签名 `.app`，首次打开需在「系统设置 → 隐私与安全性」中允许。
- 下载中心「整合包 / 数据包」Tab 与资源页「数据包」Tab 目前为占位，点击会提示「后续版本提供」，不发起下载请求；数据包可手动放入实例 `saves` 目录。
- 「预发布」分组的判定：官方 `version_manifest_v2` 把 pre-release 与 rc 的 `type` 也标成 `snapshot`，因此分类时先按版本号是否含 `-pre` / `-rc` 摘出预发布组，再判快照组（此前版本只按 `type` 判定，会把预发布全塞进快照组）。
- 设置页「网络代理 → 系统代理」读取 `HTTPS_PROXY` / `HTTP_PROXY` / `ALL_PROXY` 环境变量，不解析 macOS 系统代理面板设置；自定义代理支持 `http://`、`https://`、`socks5://` 前缀。
- 关闭「版本隔离」后多实例共用 `instances/_shared` 游戏目录，此时存档与模组不再按实例隔离。
- **JDK 8 自动补装在 Apple Silicon 上存在上游限制**：Adoptium 对 `architecture=aarch64` 的 JDK 8 查询可能返回空，启动器会回退到 `x64` 发行版（经 Rosetta 2 运行）；若上游此刻整体无 JDK 8 可用，启动会以中文提示中止（不会拉起游戏）。此时可手动安装 Temurin 8 后在「设置 → Java 路径」指定，或在「Java 管理」中添加本地 JDK。
- **深色主题的窗口外观**：应用内配色即时切换的同时，`applyTheme` 会调用 `getCurrentWindow().setTheme()` 同步窗口主题（选「浅色 / 深色」时传对应值，选「跟随系统」时传 `null` 交给系统）；`tauri.conf.json` 的窗口 `theme` 为 `null`，即首次启动前由系统决定，不写死。
- **主题切换未做逐像素截图比对**：双主题的验证为构建通过 + CSS 变量覆盖 + 组件无硬编码色值（残留 hex 已清零），视觉细节仍建议人工过一遍两套主题下的每个页面。
*（内容由AI生成，仅供参考）*
