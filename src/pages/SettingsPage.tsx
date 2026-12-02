import { useEffect, useState } from 'react'
import { api, errText, type AppConfig, type JavaCheckInfo, type JavaManageItem, type ThemeMode } from '../lib/api'
import { applyTheme, useLauncher } from '../store/launcherStore'
import { IconFolder } from '../components/icons'
import ConfirmModal from '../components/ConfirmModal'

/** 外观主题选项（规格 §1.1：system 跟随系统 / light 白天 / dark 夜间） */
const THEME_OPTIONS: { value: ThemeMode; label: string }[] = [
  { value: 'system', label: '跟随系统' },
  { value: 'light', label: '浅色' },
  { value: 'dark', label: '深色' },
]

function Toggle({ checked, onChange }: { checked: boolean; onChange: (v: boolean) => void }) {
  return (
    <button
      type="button"
      onClick={() => onChange(!checked)}
      className={`relative h-5 w-9 shrink-0 rounded-full transition-colors duration-150 ${
        checked ? 'bg-primary' : 'bg-track'
      }`}
      aria-pressed={checked}
    >
      <span
        className={`absolute top-0.5 h-4 w-4 rounded-full bg-white transition-all duration-150 ${
          checked ? 'left-[18px]' : 'left-0.5'
        }`}
      />
    </button>
  )
}

function Row({ label, desc, children }: { label: string; desc?: string; children: React.ReactNode }) {
  return (
    <div className="flex items-center gap-4 border-b border-line px-4 py-3 last:border-b-0">
      <div className="w-[150px] shrink-0">
        <div className="text-[13px] text-text">{label}</div>
        {desc ? <div className="mt-0.5 text-[11px] text-muted">{desc}</div> : null}
      </div>
      <div className="flex min-w-0 flex-1 items-center gap-3">{children}</div>
    </div>
  )
}

/** 设置页（规格 §3.3-F）：分组卡片 + 统一控件样式，保存后持久化到 config.toml */
export default function SettingsPage() {
  const config = useLauncher((s) => s.config)
  const notify = useLauncher((s) => s.notify)
  const refreshConfig = useLauncher((s) => s.refreshConfig)
  const instanceId = useLauncher((s) => s.instanceId)
  const instances = useLauncher((s) => s.instances)

  const [draft, setDraft] = useState<AppConfig | null>(config)
  const [dataDir, setDataDir] = useState('')
  const [saving, setSaving] = useState(false)
  const [javaCheck, setJavaCheck] = useState<JavaCheckInfo | null>(null)
  const [javaList, setJavaList] = useState<JavaManageItem[]>([])
  const [javaTest, setJavaTest] = useState<Record<string, string>>({})
  const [javaToDelete, setJavaToDelete] = useState<JavaManageItem | null>(null)
  const [deletingJava, setDeletingJava] = useState(false)

  const loadJavaList = async () => {
    try {
      setJavaList(await api.javaManageList())
    } catch (e) {
      notify('error', `读取 Java 列表失败：${errText(e)}`)
    }
  }

  useEffect(() => {
    void loadJavaList()
    // 仅首次进入设置页加载一次，之后用「刷新」按钮手动更新
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  const currentInstance = instances.find((i) => i.id === instanceId) ?? null

  // 「需要 JDK X / 当前 Java Y」状态：跟随当前实例与配置刷新
  useEffect(() => {
    if (!instanceId) {
      setJavaCheck(null)
      return
    }
    let alive = true
    void api
      .javaCheck(instanceId)
      .then((v) => {
        if (alive) setJavaCheck(v)
      })
      .catch(() => {
        if (alive) setJavaCheck(null)
      })
    return () => {
      alive = false
    }
  }, [instanceId, config])

  useEffect(() => {
    setDraft(config)
  }, [config])

  useEffect(() => {
    void (async () => {
      try {
        setDataDir(await api.getDataDir())
      } catch {
        setDataDir('')
      }
    })()
  }, [])

  if (!draft) {
    return <div className="card px-4 py-10 text-center text-[12px] text-muted">配置加载中…</div>
  }

  const patch = (p: Partial<AppConfig>) => setDraft((d) => (d ? { ...d, ...p } : d))

  const pickJava = async () => {
    try {
      const path = await api.pickJavaFile()
      if (path) patch({ javaPath: path })
    } catch (e) {
      notify('error', `选择 Java 失败：${errText(e)}`)
    }
  }

  const openDataDir = async () => {
    try {
      await api.openPath(`${dataDir}/instances`)
    } catch (e) {
      notify('error', `打开目录失败：${errText(e)}`)
    }
  }

  const testOne = async (path: string) => {
    setJavaTest((m) => ({ ...m, [path]: '测试中…' }))
    try {
      const label = await api.testJava(path)
      setJavaTest((m) => ({ ...m, [path]: `可用：${label}` }))
    } catch (e) {
      setJavaTest((m) => ({ ...m, [path]: `不可用：${errText(e)}` }))
    }
  }

  const confirmDeleteJava = async () => {
    const target = javaToDelete
    if (!target) return
    setDeletingJava(true)
    try {
      const msg = await api.deleteCachedJava(target.path)
      notify('success', msg)
      // 若全局 Java 路径正指向被删除的缓存，同步清空，避免下次启动指向不存在的文件
      if (target.home && draft.javaPath && draft.javaPath.startsWith(target.home)) {
        patch({ javaPath: null })
      }
      setJavaToDelete(null)
      setJavaTest((m) => {
        const next = { ...m }
        delete next[target.path]
        return next
      })
      await loadJavaList()
    } catch (e) {
      notify('error', `删除失败：${errText(e)}`)
    } finally {
      setDeletingJava(false)
    }
  }

  const save = async () => {
    if (draft.defaultMaxMemoryMb < draft.defaultMinMemoryMb) {
      notify('error', '最大内存不能小于最小内存')
      return
    }
    if (draft.networkProxy === 'custom' && !draft.networkProxyUrl) {
      notify('error', '自定义代理需填写代理地址')
      return
    }
    setSaving(true)
    try {
      await api.saveConfig(draft)
      await refreshConfig()
      notify('success', '设置已保存')
    } catch (e) {
      notify('error', `保存失败：${errText(e)}`)
    } finally {
      setSaving(false)
    }
  }

  return (
    <div className="space-y-4">
      <section className="card">
        <Row label="外观主题" desc="切换即时生效，无需重启窗口">
          <div className="inline-flex rounded-lg border border-line p-0.5">
            {THEME_OPTIONS.map((opt) => (
              <button
                key={opt.value}
                type="button"
                onClick={() => {
                  patch({ theme: opt.value })
                  applyTheme(opt.value)
                }}
                className={`rounded-md px-3 py-1 text-[12px] transition-colors duration-150 ${
                  draft.theme === opt.value
                    ? 'bg-primary font-medium text-white'
                    : 'text-muted hover:bg-subtle hover:text-text'
                }`}
              >
                {opt.label}
              </button>
            ))}
          </div>
          <span className="text-[12px] text-muted">
            {draft.theme === 'system' ? '当前跟随系统外观' : draft.theme === 'light' ? '当前浅色' : '当前深色'}
          </span>
        </Row>
      </section>

      <section className="card">
        <Row label="游戏目录" desc="实例与存档的根目录">
          <span className="min-w-0 flex-1 truncate font-mono text-[12px] text-muted">
            {dataDir || '—'}/instances
          </span>
          <button className="btn-ghost" onClick={() => void openDataDir()}>
            <IconFolder size={13} />
            打开目录
          </button>
        </Row>
        <Row label="版本隔离" desc="开启后各实例独立存档与模组">
          <Toggle checked={draft.versionIsolation} onChange={(v) => patch({ versionIsolation: v })} />
          <span className="text-[12px] text-muted">{draft.versionIsolation ? '开启' : '关闭'}</span>
        </Row>
      </section>

      <section className="card">
        <Row label="Java 自动下载" desc="缺少合格 Java 时自动下载 Temurin">
          <Toggle checked={draft.javaAutoDownload} onChange={(v) => patch({ javaAutoDownload: v })} />
          <span className="text-[12px] text-muted">{draft.javaAutoDownload ? '开启' : '关闭'}</span>
        </Row>
        <Row label="Java 路径" desc="留空则自动检测">
          <span className="min-w-0 flex-1 truncate font-mono text-[12px] text-muted">
            {draft.javaPath ?? '自动检测 / 自动下载'}
          </span>
          <button className="btn-ghost" onClick={() => void pickJava()}>
            选择…
          </button>
          {draft.javaPath ? (
            <button className="btn-ghost" onClick={() => patch({ javaPath: null })}>
              清除
            </button>
          ) : null}
        </Row>
        <Row
          label="Java 兼容性"
          desc={
            currentInstance
              ? `当前实例 ${currentInstance.meta.name} · ${currentInstance.meta.version}`
              : '未选择实例'
          }
        >
          <span
            className={`min-w-0 flex-1 truncate text-[12px] ${
              javaCheck && !javaCheck.compatible ? 'font-medium text-danger' : 'text-muted'
            }`}
            title={javaCheck?.reason ?? ''}
          >
            {currentInstance
              ? javaCheck
                ? javaCheck.message
                : '检测中…'
              : '在启动页选择实例后显示'}
          </span>
          {javaCheck ? (
            <span className="shrink-0 text-[11px] text-muted">
              {javaCheck.autoDownload ? '自动下载已开启' : '自动下载已关闭'}
            </span>
          ) : null}
        </Row>
      </section>

      <section className="card">
        <Row label="Java 管理" desc="本机检测到的全部 Java，含自动下载缓存">
          <span className="min-w-0 flex-1 text-[12px] text-muted">
            共 {javaList.length} 个（缓存 {javaList.filter((j) => j.cached).length} 个）
          </span>
          <button className="btn-ghost" onClick={() => void loadJavaList()}>
            刷新
          </button>
        </Row>
        {javaList.length === 0 ? (
          <div className="px-4 py-6 text-center text-[12px] text-muted">
            未检测到 Java 运行时，可开启「Java 自动下载」或手动选择 Java 路径
          </div>
        ) : (
          <div className="border-t border-line">
            {javaList.map((j) => (
              <div
                key={j.path}
                className="flex items-center gap-3 border-b border-line px-4 py-3 last:border-b-0"
              >
                <div className="min-w-0 flex-1">
                  <div className="flex items-center gap-2 text-[13px] text-text">
                    <span>JDK {j.major}</span>
                    <span className="truncate text-[11px] text-muted">{j.vendor}</span>
                    <span
                      className={`shrink-0 rounded-full px-1.5 py-0.5 text-[10px] ${
                        j.cached ? 'bg-chip text-primary' : 'bg-subtle text-muted'
                      }`}
                    >
                      {j.cached ? '自动下载缓存' : '系统安装'}
                    </span>
                  </div>
                  <div className="mt-0.5 truncate font-mono text-[11px] text-muted" title={j.path}>
                    {j.path}
                  </div>
                  {javaTest[j.path] ? (
                    <div
                      className={`mt-0.5 text-[11px] ${
                        javaTest[j.path].startsWith('不可用') ? 'text-danger' : 'text-success'
                      }`}
                    >
                      {javaTest[j.path]}
                    </div>
                  ) : null}
                </div>
                <button className="btn-ghost" onClick={() => void testOne(j.path)}>
                  测试
                </button>
                {j.cached ? (
                  <button className="btn-ghost text-danger" onClick={() => setJavaToDelete(j)}>
                    删除
                  </button>
                ) : null}
              </div>
            ))}
          </div>
        )}
      </section>

      <ConfirmModal
        open={javaToDelete !== null}
        title="删除缓存的 Java"
        message={`将从 runtime/java 中删除 ${javaToDelete?.home ?? javaToDelete?.path ?? ''}（JDK ${
          javaToDelete?.major ?? ''
        }）。删除后再次启动需要该版本 Java 的实例时会重新自动下载。`}
        confirmText="删除"
        pending={deletingJava}
        onCancel={() => setJavaToDelete(null)}
        onConfirm={() => void confirmDeleteJava()}
      />

      <section className="card">
        <Row label="默认内存" desc="新建实例的默认值（MB）">
          <span className="w-[46px] text-right text-[12px] text-muted">最小</span>
          <input
            type="range"
            min={512}
            max={16384}
            step={512}
            value={draft.defaultMinMemoryMb}
            onChange={(e) => patch({ defaultMinMemoryMb: Number(e.target.value) })}
            className="flex-1 accent-primary"
          />
          <input
            className="input w-[86px] text-center"
            value={draft.defaultMinMemoryMb}
            onChange={(e) => patch({ defaultMinMemoryMb: Number(e.target.value) || 0 })}
          />
          <span className="w-[46px] text-right text-[12px] text-muted">最大</span>
          <input
            type="range"
            min={1024}
            max={32768}
            step={512}
            value={draft.defaultMaxMemoryMb}
            onChange={(e) => patch({ defaultMaxMemoryMb: Number(e.target.value) })}
            className="flex-1 accent-primary"
          />
          <input
            className="input w-[86px] text-center"
            value={draft.defaultMaxMemoryMb}
            onChange={(e) => patch({ defaultMaxMemoryMb: Number(e.target.value) || 0 })}
          />
        </Row>
        <Row label="窗口尺寸" desc="游戏窗口初始大小">
          <span className="text-[12px] text-muted">宽</span>
          <input
            className="input w-[92px] text-center"
            value={draft.windowWidth}
            onChange={(e) => patch({ windowWidth: Number(e.target.value) || 0 })}
          />
          <span className="text-[12px] text-muted">高</span>
          <input
            className="input w-[92px] text-center"
            value={draft.windowHeight}
            onChange={(e) => patch({ windowHeight: Number(e.target.value) || 0 })}
          />
        </Row>
      </section>

      <section className="card">
        <Row label="下载源">
          <label className="flex items-center gap-1.5 text-[12px] text-text">
            <input
              type="radio"
              checked={draft.downloadSource === 'official'}
              onChange={() => patch({ downloadSource: 'official' })}
              className="accent-primary"
            />
            官方 Mojang
          </label>
          <label className="flex items-center gap-1.5 text-[12px] text-text">
            <input
              type="radio"
              checked={draft.downloadSource === 'bmclapi'}
              onChange={() => patch({ downloadSource: 'bmclapi' })}
              className="accent-primary"
            />
            BMCLAPI 镜像
          </label>
        </Row>
        <Row label="网络代理">
          <select
            className="input w-[132px]"
            value={draft.networkProxy}
            onChange={(e) => patch({ networkProxy: e.target.value })}
          >
            <option value="none">无</option>
            <option value="system">系统代理</option>
            <option value="custom">自定义</option>
          </select>
          {draft.networkProxy === 'custom' ? (
            <input
              className="input flex-1 font-mono text-[12px]"
              placeholder="http://127.0.0.1:7890"
              value={draft.networkProxyUrl ?? ''}
              onChange={(e) => patch({ networkProxyUrl: e.target.value || null })}
            />
          ) : (
            <span className="text-[11px] text-muted">
              {draft.networkProxy === 'system' ? '跟随系统代理设置' : '直连网络'}
            </span>
          )}
        </Row>
        <Row label="日志输出" desc="写入 logs/launcher.log">
          <Toggle checked={draft.logOutput} onChange={(v) => patch({ logOutput: v })} />
          <span className="text-[12px] text-muted">{draft.logOutput ? '开启' : '关闭'}</span>
        </Row>
      </section>

      <section className="card">
        <Row label="微软 OAuth Client ID" desc="写入 config.toml 的 [auth.microsoft] ms_client_id">
          <input
            className="input flex-1 font-mono text-[12px]"
            placeholder="留空则微软登录按钮置灰"
            value={draft.msClientId ?? ''}
            onChange={(e) => patch({ msClientId: e.target.value || null })}
          />
        </Row>
        <Row label="CurseForge Key" desc="留空时 CurseForge 标签置灰">
          <input
            className="input flex-1 font-mono text-[12px]"
            placeholder="可空"
            value={draft.curseforgeApiKey ?? ''}
            onChange={(e) => patch({ curseforgeApiKey: e.target.value })}
          />
        </Row>
      </section>

      <div className="flex items-center justify-end gap-2">
        <button
          className="btn-ghost"
          onClick={() => {
            setDraft(config)
            applyTheme(config?.theme)
          }}
          disabled={saving}
        >
          还原
        </button>
        <button className="btn-primary" onClick={() => void save()} disabled={saving}>
          {saving ? '保存中…' : '保存设置'}
        </button>
      </div>
    </div>
  )
}
