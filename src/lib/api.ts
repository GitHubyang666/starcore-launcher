import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'

// ---------- 类型 ----------

export type ThemeMode = 'system' | 'light' | 'dark'

export interface AppConfig {
  /** 外观主题（规格 §1.1）：system 跟随系统 / light 白天 / dark 夜间 */
  theme: ThemeMode
  javaPath: string | null
  downloadSource: 'official' | 'bmclapi'
  defaultMinMemoryMb: number
  defaultMaxMemoryMb: number
  windowWidth: number
  windowHeight: number
  /** 微软 OAuth Client ID：持久化在 config.toml 的 [auth.microsoft] ms_client_id，留空则微软登录置灰 */
  msClientId: string | null
  curseforgeApiKey: string
  /** 版本隔离：开启时各实例独立 gameDir，关闭时共用 instances/_shared */
  versionIsolation: boolean
  /** 网络代理：none / system / custom */
  networkProxy: string
  /** 自定义代理地址（networkProxy = custom 时生效） */
  networkProxyUrl: string | null
  /** 是否把启动器日志写入 logs/launcher.log */
  logOutput: boolean
  /** 缺少合格 Java 时是否自动下载 Temurin JDK */
  javaAutoDownload: boolean
}

export interface VersionEntry {
  id: string
  versionType: string
  url: string
  time: string
  releaseTime: string
  sha1: string
  complianceLevel: number
}

export interface VersionManifest {
  latest: { release: string; snapshot: string }
  versions: VersionEntry[]
}

export interface InstallReport {
  version: string
  gameOk: boolean
  librariesTotal: number
  assetsTotal: number
  errors: string[]
}

export interface ProgressPayload {
  category: string
  done: number
  total: number
  percent: number
  currentFile: string
  failed: number
  finished: boolean
}

export interface Account {
  id: string
  username: string
  uuid: string
  accountType: string
  accessToken: string
  refreshToken: string | null
  expiresAt: number | null
  avatar: string | null
  createdAt: string
}

export interface AccountStore {
  accounts: Account[]
  currentId: string | null
}

export interface DeviceCodePayload {
  deviceCode: string
  userCode: string
  verificationUri: string
  expiresIn: number
  interval: number
  message: string
}

export interface LoginPollResult {
  status: 'pending' | 'success' | 'error' | string
  message: string
  account: Account | null
  store: AccountStore | null
}

export interface InstanceMeta {
  name: string
  version: string
  loader: string
  loaderVersion: string | null
  javaPath: string | null
  minMemoryMb: number
  maxMemoryMb: number
  windowWidth: number
  windowHeight: number
  activeShaderpack: string | null
  resourcePacks: string[]
  createdAt: string
  lastPlayedAt: string | null
  icon: string | null
  jvmArgs: string | null
}

export interface InstanceItem {
  id: string
  dir: string
  meta: InstanceMeta
  modCount: number
  loaderLabel: string
  /** 版本 type（release / snapshot / old_beta / old_alpha），取自本机版本 json */
  versionType: string
}

/** 本机 versions/ 已下载的游戏版本（不含远程清单） */
export interface LocalVersionItem {
  id: string
  versionType: string
  installed: boolean
}

export interface JavaInfo {
  path: string
  major: number
  vendor: string
  detail: string
}

/** 设置页 Java 管理列表项（cached = 本启动器自动下载缓存，可删除） */
export interface JavaManageItem extends JavaInfo {
  cached: boolean
  home: string | null
}

export interface JavaSelection {
  path: string
  major: number
  required: number
  source: string
  detail: string
  compatible: boolean
  note: string | null
}

/** 实例 Java 需求与实际 Java 状态（「需要 JDK X / 当前 Java Y」） */
export interface JavaCheckInfo {
  requiredMajor: number
  requiredLabel: string
  strict: boolean
  reason: string
  currentPath: string | null
  currentMajor: number | null
  currentLabel: string | null
  compatible: boolean
  autoDownload: boolean
  message: string
}

export interface FabricLoaderOption {
  version: string
  stable: boolean
}

export interface ModMeta {
  fileName: string
  path: string
  enabled: boolean
  loader: string
  modId: string | null
  name: string | null
  version: string | null
  description: string | null
  authors: string[]
  mcVersionConstraint: string | null
  depends: Record<string, string>
  environment: string | null
  fileSize: number
  parseError: string | null
  warnings: string[]
}

export interface PackItem {
  fileName: string
  path: string
  fileSize: number
  name: string | null
  description: string | null
  format: number | null
  active: boolean
  enabled: boolean
  warnings: string[]
}

export interface ModrinthHit {
  projectId: string
  slug: string
  title: string
  description: string
  author: string
  iconUrl: string | null
  downloads: number
  follows: number
  categories: string[]
  versions: string[]
  loaders: string[]
  projectType: string
}

export interface ModrinthSearchResponse {
  hits: ModrinthHit[]
  totalHits: number
  offset: number
  limit: number
}

export interface ModrinthFile {
  url: string
  filename: string
  size: number
  sha1: string | null
  primary: boolean
}

export interface ModrinthVersion {
  id: string
  name: string
  versionNumber: string
  versionType: string
  gameVersions: string[]
  loaders: string[]
  datePublished: string
  downloadUrl: string | null
  fileName: string | null
  fileSize: number
  sha1: string | null
  changelog: string | null
}

export interface RunningInfo {
  instanceId: string
  pid: number
  version: string
  startedAt: string
}

export interface GameLogPayload {
  instanceId: string
  line: string
  timestamp: string
}

export interface GameExitPayload {
  instanceId: string
  code: number
}

// ---------- 命令封装 ----------

export const api = {
  getConfig: () => invoke<AppConfig>('get_config'),
  saveConfig: (config: AppConfig) => invoke<AppConfig>('save_config', { config }),
  getDataDir: () => invoke<string>('get_data_dir'),
  openPath: (path: string) => invoke<void>('open_path', { path }),

  fetchManifest: (force = false) => invoke<VersionManifest>('fetch_version_manifest', { force }),
  installVersion: (version: string) => invoke<InstallReport>('install_version', { version }),
  isVersionInstalled: (version: string) => invoke<boolean>('is_version_installed', { version }),
  fabricLoaderVersions: (gameVersion: string) =>
    invoke<FabricLoaderOption[]>('fabric_loader_versions', { gameVersion }),
  installFabric: (gameVersion: string, loaderVersion: string) =>
    invoke<string>('install_fabric', { gameVersion, loaderVersion }),

  detectJava: () => invoke<JavaInfo[]>('detect_java_list'),
  javaManageList: () => invoke<JavaManageItem[]>('java_manage_list'),
  testJava: (path: string) => invoke<string>('test_java', { path }),
  deleteCachedJava: (path: string) => invoke<string>('delete_cached_java', { path }),
  ensureJava: (version: string) => invoke<JavaSelection>('ensure_java_for_version', { version }),
  javaCheck: (instanceId: string) => invoke<JavaCheckInfo>('java_check', { instanceId }),
  pickJavaFile: () => invoke<string | null>('pick_java_file'),

  listAccounts: () => invoke<AccountStore>('list_accounts'),
  addOfflineAccount: (username: string) => invoke<AccountStore>('add_offline_account', { username }),
  deleteAccount: (id: string) => invoke<AccountStore>('delete_account', { id }),
  setCurrentAccount: (id: string) => invoke<AccountStore>('set_current_account', { id }),
  microsoftStatus: () => invoke<boolean>('microsoft_login_status'),
  microsoftDeviceStart: () => invoke<DeviceCodePayload>('microsoft_login_start'),
  microsoftDevicePoll: (deviceCode: string) =>
    invoke<LoginPollResult>('microsoft_login_poll', { deviceCode }),
  microsoftRefresh: (id: string) => invoke<AccountStore>('microsoft_refresh_account', { id }),
  openUrl: (url: string) => invoke<void>('open_url', { url }),

  listInstances: () => invoke<InstanceItem[]>('list_instances'),
  listLocalVersions: () => invoke<LocalVersionItem[]>('list_local_versions'),
  createInstance: (name: string, version: string, loader?: string, loaderVersion?: string) =>
    invoke<InstanceItem>('create_instance', { name, version, loader, loaderVersion }),
  getInstance: (id: string) => invoke<InstanceItem>('get_instance', { id }),
  updateInstance: (id: string, meta: InstanceMeta) => invoke<InstanceItem>('update_instance', { id, meta }),
  deleteInstance: (id: string) => invoke<void>('delete_instance', { id }),
  instanceDirs: (id: string) => invoke<Record<string, string>>('instance_dirs', { id }),

  launchInstance: (id: string) => invoke<number>('launch_instance', { id }),
  stopInstance: (id: string) => invoke<void>('stop_instance', { id }),
  runningInstances: () => invoke<RunningInfo[]>('running_instances'),
  exportLog: (instanceId: string, lines: string[]) =>
    invoke<string>('export_log', { instanceId, lines }),

  listMods: (id: string) => invoke<ModMeta[]>('list_mods', { id }),
  setModEnabled: (id: string, fileName: string, enabled: boolean) =>
    invoke<string>('set_mod_enabled', { id, fileName, enabled }),
  deleteMod: (id: string, fileName: string) => invoke<void>('delete_mod', { id, fileName }),
  importMods: (id: string, sources: string[]) => invoke<string[]>('import_mods', { id, sources }),

  listShaderpacks: (id: string) => invoke<PackItem[]>('list_shaderpacks', { id }),
  setActiveShaderpack: (id: string, fileName: string | null) =>
    invoke<void>('set_active_shaderpack', { id, fileName }),
  deleteShaderpack: (id: string, fileName: string) =>
    invoke<void>('delete_shaderpack', { id, fileName }),
  importShaderpacks: (id: string, sources: string[]) =>
    invoke<string[]>('import_shaderpacks', { id, sources }),

  listResourcepacks: (id: string) => invoke<PackItem[]>('list_resourcepacks', { id }),
  deleteResourcepack: (id: string, fileName: string) =>
    invoke<void>('delete_resourcepack', { id, fileName }),
  importResourcepacks: (id: string, sources: string[]) =>
    invoke<string[]>('import_resourcepacks', { id, sources }),

  modrinthSearch: (query: string, projectType: string, gameVersion?: string, loader?: string) =>
    invoke<ModrinthSearchResponse>('modrinth_search', {
      query,
      projectType,
      gameVersion: gameVersion || null,
      loader: loader || null,
    }),
  modrinthVersions: (projectId: string, gameVersion?: string, loader?: string) =>
    invoke<ModrinthVersion[]>('modrinth_versions', {
      projectId,
      gameVersion: gameVersion || null,
      loader: loader || null,
    }),
  modrinthInstall: (
    id: string,
    projectType: string,
    url: string,
    fileName: string,
    sha1?: string | null,
  ) =>
    invoke<string>('modrinth_install', {
      id,
      projectType,
      url,
      fileName,
      sha1: sha1 || null,
    }),
  curseforgeStatus: () => invoke<boolean>('curseforge_status'),
}

// ---------- 事件 ----------

export const onDownloadProgress = (cb: (p: ProgressPayload) => void): Promise<UnlistenFn> =>
  listen<ProgressPayload>('download-progress', (e) => cb(e.payload))

export const onGameLog = (cb: (p: GameLogPayload) => void): Promise<UnlistenFn> =>
  listen<GameLogPayload>('game-log', (e) => cb(e.payload))

export const onGameExit = (cb: (p: GameExitPayload) => void): Promise<UnlistenFn> =>
  listen<GameExitPayload>('game-exit', (e) => cb(e.payload))

export function errText(e: unknown): string {
  if (typeof e === 'string') return e
  if (e instanceof Error) return e.message
  return JSON.stringify(e)
}

export function fmtSize(bytes: number): string {
  if (!bytes) return '0 B'
  const units = ['B', 'KB', 'MB', 'GB']
  let i = 0
  let v = bytes
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024
    i++
  }
  return `${v.toFixed(i === 0 ? 0 : 1)} ${units[i]}`
}

export function fmtTime(iso: string): string {
  if (!iso) return '-'
  const d = new Date(iso)
  if (Number.isNaN(d.getTime())) return iso
  const p = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}`
}
