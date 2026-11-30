# starcore-launcher
StarCore · 星核启动器 —— 源码包说明
================================================
生成日期：2026-11-30
压缩包：StarCore-starcore-launcher-src-20261130.zip
体积：1,684,788 字节（约 1.61 MB）
内容：129 个文件 / 30 个目录（已通过 zip 完整性校验）
技术栈：Tauri 2.x + React 18 + TypeScript + Vite + Rust（crate 名 starcore）
产品名：StarCore；应用标识：com.starcore.launcher
平台：macOS 10.15+（Apple Silicon 构建产物），代码结构同时兼容 Windows / Linux 构建

------------------------------------------------
一、解压后目录结构
------------------------------------------------
starcore-launcher/
├── package.json              前端依赖与脚本（包名 starcore-launcher）
├── pnpm-lock.yaml            依赖锁定文件（建议使用 pnpm 安装）
├── pnpm-workspace.yaml
├── index.html                前端入口
├── vite.config.ts            Vite 配置
├── tailwind.config.js        Tailwind 配置
├── postcss.config.js
├── tsconfig.json / tsconfig.node.json
├── README.md                 完整文档（功能、配置、微软登录、打包、常见问题）
├── SELF-TEST.md              自测记录（含验收核对清单）
├── config.example.toml       运行时配置模板
├── .gitignore
├── public/                   静态资源目录（工程内为空，保留占位）
├── src/                      前端源码（React + TS）
│   ├── App.tsx / main.tsx / index.css
│   ├── pages/                页面：Home / Versions / Download / Resource / Accounts / Settings / About
│   ├── components/           组件：TopNav、VersionGroup、VersionSettingsModal、ModManager、
│   │                          ModDetailModal、MicrosoftLoginModal、LogPanel、FilterBar、
│   │                          ProgressBar、ConfirmModal、ResourceEntry、icons
│   ├── lib/api.ts            与 Rust 后端通信的调用封装
│   └── store/launcherStore.ts 全局状态（Zustand）
└── src-tauri/                Rust 后端（Tauri 2）
    ├── Cargo.toml / Cargo.lock / build.rs
    ├── tauri.conf.json       窗口、打包、权限配置
    ├── icons/                应用图标
    └── src/
        ├── main.rs
        ├── commands/         命令层：account、download、instance、java、launch、mods、config
        └── core/             业务核心：
            ├── auth/         microsoft（设备码 OAuth）、offline（离线登录）
            ├── downloader/   fetcher、mirror（下载与镜像回退）
            ├── instance/     版本实例管理
            ├── java/         detect、adoptium（JDK 检测与自动下载）
            ├── launch/       classpath、process、mod（启动链路）
            ├── manifest、version、logging
            └── mods/         manager、metadata、online（模组管理）

说明：源码包内所有 Rust 模块以目录层级组织，上表已按实际文件归并展示。

------------------------------------------------
二、已排除的构建与依赖产物
------------------------------------------------
为使包体保持精简，以下内容未包含在 zip 中，解压后需自行生成：
- node_modules/            前端依赖（体积约 97 MB）
- src-tauri/target/        Rust 编译产物（约 4.5 GB）
- dist/                    前端构建输出
- .git/                    版本库历史
- temp_backup_v5/          旧文件备份（*.bak）
- src-tauri/err.txt        编译告警日志残留
- *.dmg / *.app / .DS_Store  安装包与系统文件

注意：包内不含 config.toml 与 accounts.json（均被 .gitignore 排除），也不含任何部署凭据或密钥。

------------------------------------------------
三、构建与运行命令
------------------------------------------------
环境要求
- Node.js 20 LTS 及以上（开发机实测 v22.12.0）
- pnpm 9（npm i -g pnpm）
- Rust 工具链（rustup，stable，rustc ≥ 1.77）
- Xcode Command Line Tools（macOS 构建必需）

1) 安装依赖
   cd starcore-launcher
   pnpm install

2) 开发调试
   pnpm tauri dev        开发模式（Vite dev server + Tauri 窗口）
   pnpm dev              仅前端，浏览器调试（不带 Rust 后端）

3) 类型检查与构建
   pnpm build            等价于 tsc --noEmit && vite build
   cd src-tauri && cargo test -- --skip live_    后端单元测试（跳过联网用例）

4) 打包安装程序
   pnpm tauri build
   macOS 产物：src-tauri/target/release/bundle/macos/StarCore.app
               以及同名 .dmg 安装包

提示：若 cargo / pnpm 提示 command not found，需先补齐 PATH：
   export PATH="$HOME/.cargo/bin:$HOME/Library/pnpm:$HOME/.local/bin:$PATH"

------------------------------------------------
四、首次运行与配置
------------------------------------------------
首次启动会在 ~/Library/Application Support/StarCore/ 下生成 config.toml、accounts.json
与各资源子目录。可从模板生成本地私有配置：

   cp config.example.toml config.toml

主要配置项（TOML，标量在前、表段在后）：
   theme = "system"                 主题：system / light / dark
   download_source = "official"     下载源
   default_min_memory_mb = 2048     默认最小内存
   default_max_memory_mb = 4096     默认最大内存
   version_isolation = true         版本隔离

   [auth.microsoft]
   ms_client_id = ""                微软 OAuth Client ID（需自行注册 Entra 应用）
   [auth.curseforge]
   api_key = ""

读取顺序：数据目录 config.toml → 旧版 config.json（自动迁移为 TOML）→ 仓库根/程序同目录
config.toml（首次导入一次）→ 内置默认值。

源码中不存在任何硬编码 Client ID；微软正版登录使用 OAuth 2.0 设备码流程，需在
https://entra.microsoft.com 自行注册应用（免费，约 3 分钟），详见 README.md
「微软登录（Entra 应用注册）」章节。

------------------------------------------------
五、验证与自测
------------------------------------------------
- SELF-TEST.md 记录了本次交付前的逐项验收核对结果（含规格书各章节核对清单）。
- 建议本地复核：pnpm exec tsc --noEmit（类型零错误）、cargo test -- --skip live_（单测通过）、
  pnpm tauri build（可产出 StarCore.app 与 dmg）。
- 本机已验证构建产物：StarCore.app 约 5.8 MB，StarCore_1.0.0_aarch64.dmg 约 3.43 MB。

------------------------------------------------
六、已知限制
------------------------------------------------
- 微软登录依赖自建 Entra 应用；未配置 Client ID 时正版登录不可用，可改用离线登录。
- CurseForge 相关功能需自备 API Key。
- Java 运行时按需检测/下载，首次启动游戏前需保证网络可达（Adoptium 源）。
- 未包含 .git 历史，如需版本追溯请使用自有仓库。

详细功能说明、界面主题、错误提示对照与常见问题请查阅包内 README.md。

