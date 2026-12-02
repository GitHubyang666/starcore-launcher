import { create } from 'zustand'
import {
  api,
  errText,
  onDownloadProgress,
  onGameExit,
  onGameLog,
  type AccountStore,
  type AppConfig,
  type InstanceItem,
  type ProgressPayload,
  type RunningInfo,
  type ThemeMode,
  type VersionManifest,
} from '../lib/api'

export type Page =
  | 'home'
  | 'versions'
  | 'resources'
  | 'download'
  | 'accounts'
  | 'settings'
  | 'about'

export interface Notice {
  id: number
  type: 'success' | 'error' | 'info'
  text: string
}

export interface LogLine {
  instanceId: string
  time: string
  text: string
}

interface LauncherState {
  page: Page
  instanceId: string | null
  config: AppConfig | null
  accounts: AccountStore
  instances: InstanceItem[]
  manifest: VersionManifest | null
  running: RunningInfo[]
  logs: LogLine[]
  progress: Record<string, ProgressPayload>
  busy: Record<string, boolean>
  notices: Notice[]
  logOpen: boolean
  versionSettingsId: string | null

  init: () => Promise<void>
  setPage: (page: Page, instanceId?: string | null) => void
  setInstanceId: (id: string | null) => void
  openVersionSettings: (id: string | null) => void
  setLogOpen: (open: boolean) => void
  notify: (type: Notice['type'], text: string) => void
  dismiss: (id: number) => void

  refreshConfig: () => Promise<void>
  saveConfig: (next: AppConfig) => Promise<boolean>
  refreshAccounts: () => Promise<void>
  refreshInstances: () => Promise<void>
  refreshRunning: () => Promise<void>
  loadManifest: (force?: boolean) => Promise<void>
  appendLog: (line: LogLine) => void
  clearLogs: () => void
  setBusy: (key: string, value: boolean) => void
}

const emptyAccounts: AccountStore = { accounts: [], currentId: null }

function clock(input?: string): string {
  const d = input ? new Date(input) : new Date()
  if (Number.isNaN(d.getTime())) return '--:--:--'
  return `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}:${String(
    d.getSeconds(),
  ).padStart(2, '0')}`
}

let wired = false
let noticeSeq = 0

export const useLauncher = create<LauncherState>((set, get) => ({
  page: 'home',
  instanceId: null,
  config: null,
  accounts: emptyAccounts,
  instances: [],
  manifest: null,
  running: [],
  logs: [],
  progress: {},
  busy: {},
  notices: [],
  logOpen: false,
  versionSettingsId: null,

  init: async () => {
    bindSystemTheme()
    await Promise.all([
      get().refreshConfig(),
      get().refreshAccounts(),
      get().refreshInstances(),
      get().refreshRunning(),
      get().loadManifest(),
    ])
    if (wired) return
    wired = true
    await onDownloadProgress((p) => {
      set((s) => ({ progress: { ...s.progress, [p.category]: p } }))
    })
    await onGameLog((p) => {
      get().appendLog({
        instanceId: p.instanceId,
        time: clock(p.timestamp),
        text: p.line,
      })
    })
    await onGameExit((p) => {
      get().appendLog({
        instanceId: p.instanceId,
        time: clock(),
        text: `游戏进程已退出，退出码 ${p.code}`,
      })
      void get().refreshRunning()
    })
  },

  setPage: (page, instanceId) =>
    set((s) => ({ page, instanceId: instanceId === undefined ? s.instanceId : instanceId })),

  setInstanceId: (id) => set({ instanceId: id }),

  openVersionSettings: (id) => set({ versionSettingsId: id }),

  setLogOpen: (open) => set({ logOpen: open }),

  notify: (type, text) => {
    const id = ++noticeSeq
    set((s) => ({ notices: [...s.notices, { id, type, text }] }))
    setTimeout(() => get().dismiss(id), 6000)
  },

  dismiss: (id) => set((s) => ({ notices: s.notices.filter((n) => n.id !== id) })),

  refreshConfig: async () => {
    try {
      const config = await api.getConfig()
      applyTheme(config.theme)
      set({ config })
    } catch (e) {
      get().notify('error', `读取配置失败：${errText(e)}`)
    }
  },

  saveConfig: async (next) => {
    try {
      const config = await api.saveConfig(next)
      set({ config })
      return true
    } catch (e) {
      get().notify('error', `保存配置失败：${errText(e)}`)
      return false
    }
  },

  refreshAccounts: async () => {
    try {
      const accounts = await api.listAccounts()
      set({ accounts })
    } catch (e) {
      get().notify('error', `读取账号失败：${errText(e)}`)
    }
  },

  refreshInstances: async () => {
    try {
      const instances = await api.listInstances()
      const current = get().instanceId
      const exists = current && instances.some((i) => i.id === current)
      set({ instances, instanceId: exists ? current : (instances[0]?.id ?? null) })
    } catch (e) {
      get().notify('error', `读取实例失败：${errText(e)}`)
    }
  },

  refreshRunning: async () => {
    try {
      const running = await api.runningInstances()
      set({ running })
    } catch {
      set({ running: [] })
    }
  },

  loadManifest: async (force = false) => {
    set((s) => ({ busy: { ...s.busy, manifest: true } }))
    try {
      const manifest = await api.fetchManifest(force)
      set({ manifest })
    } catch (e) {
      get().notify('error', `读取版本清单失败：${errText(e)}`)
    } finally {
      set((s) => ({ busy: { ...s.busy, manifest: false } }))
    }
  },

  appendLog: (line) => set((s) => ({ logs: [...s.logs, line].slice(-3000), logOpen: true })),

  clearLogs: () => set({ logs: [] }),

  setBusy: (key, value) => set((s) => ({ busy: { ...s.busy, [key]: value } })),
}))

// ---------- 外观主题（规格 §1.1） ----------

const DARK_QUERY = '(prefers-color-scheme: dark)'

/** 把主题模式解析为浅色/深色并写入 html[data-theme]，切换立即生效、无需重启窗口 */
export function applyTheme(mode: ThemeMode | undefined) {
  const target = mode ?? 'system'
  const dark = target === 'dark' || (target === 'system' && window.matchMedia(DARK_QUERY).matches)
  document.documentElement.dataset.theme = dark ? 'dark' : 'light'
  // 同步原生窗口外观（标题栏），system 模式交回系统控制
  void (async () => {
    try {
      const { getCurrentWindow } = await import('@tauri-apps/api/window')
      await getCurrentWindow().setTheme(target === 'system' ? null : target)
    } catch {
      /* 非 Tauri 环境（浏览器预览）忽略 */
    }
  })()
}

let themeBound = false

/** system 模式下跟随系统外观变化自动切换 */
function bindSystemTheme() {
  if (themeBound) return
  themeBound = true
  window.matchMedia(DARK_QUERY).addEventListener('change', () => {
    const mode = useLauncher.getState().config?.theme
    if (!mode || mode === 'system') applyTheme(mode)
  })
}

/** 首屏尽早应用主题，避免配置返回前出现白屏闪烁 */
applyTheme('system')
