import { useEffect, useMemo, useState } from 'react'
import { api, errText, type VersionEntry } from '../lib/api'
import { useLauncher } from '../store/launcherStore'
import VersionGroup from '../components/VersionGroup'
import ModManager from '../components/ModManager'
import ProgressBar from '../components/ProgressBar'

type TabKey = 'vanilla' | 'mod' | 'modpack' | 'datapack' | 'resourcepack' | 'shaderpack'

const tabs: { key: TabKey; label: string }[] = [
  { key: 'vanilla', label: '原版版本' },
  { key: 'mod', label: 'Mod' },
  { key: 'modpack', label: '整合包' },
  { key: 'datapack', label: '数据包' },
  { key: 'resourcepack', label: '资源包' },
  { key: 'shaderpack', label: '光影包' },
]

type GroupKey = 'release' | 'snapshot' | 'prerelease' | 'old'

const groupsMeta: Record<GroupKey, { title: string; tag: string; tagClass: string }> = {
  release: { title: '正式版', tag: '正式', tagClass: 'tag-release' },
  snapshot: { title: '快照版', tag: '快照', tagClass: 'tag-snapshot' },
  prerelease: { title: '预发布', tag: '预发布', tagClass: 'tag-pre' },
  old: { title: '旧版本 Alpha/Beta', tag: '旧版', tagClass: 'tag-old' },
}

function classify(v: VersionEntry): GroupKey {
  const t = (v.versionType || '').toLowerCase()
  const id = v.id.toLowerCase()
  // 官方清单把 pre-release / rc 也标为 snapshot，必须先按 id 摘出来，否则快照与预发布混在一起
  const isPre = id.includes('-pre') || id.includes('-rc')
  if (t === 'release') return 'release'
  if (t === 'old_beta' || t === 'old_alpha') return 'old'
  if (t === 'snapshot') return isPre ? 'prerelease' : 'snapshot'
  if (isPre) return 'prerelease'
  return 'snapshot'
}

function requiredJdk(version: string | undefined): number {
  if (!version) return 21
  const m = version.match(/(\d+)\.(\d+)(?:\.(\d+))?/)
  if (!m) return 21
  const major = Number(m[1])
  const minor = Number(m[2])
  const patch = Number(m[3] ?? 0)
  if (major === 1 && minor <= 16) return 8
  if (major === 1 && minor <= 20 && !(minor === 20 && patch >= 5)) return 17
  return 21
}

const categoryLabel: Record<string, string> = {
  game: '游戏核心 jar',
  libraries: '依赖库',
  assets: '资源文件',
  java: 'Java 运行时',
  online: '在线资源',
}

/** 下载中心（规格 §3.3-D）：顶部横排二级 Tab + 原版分组下载 + Java 运行时 + 三类进度 */
export default function DownloadPage() {
  const manifest = useLauncher((s) => s.manifest)
  const progress = useLauncher((s) => s.progress)
  const instanceId = useLauncher((s) => s.instanceId)
  const instances = useLauncher((s) => s.instances)
  const config = useLauncher((s) => s.config)
  const notify = useLauncher((s) => s.notify)
  const refreshInstances = useLauncher((s) => s.refreshInstances)

  const [tab, setTab] = useState<TabKey>('vanilla')
  const [openGroups, setOpenGroups] = useState<Record<GroupKey, boolean>>({
    release: true,
    snapshot: false,
    prerelease: false,
    old: false,
  })
  const [limit, setLimit] = useState(40)
  const [installing, setInstalling] = useState<string | null>(null)
  const [javaInfo, setJavaInfo] = useState<string>('检测中…')

  const instance = instances.find((i) => i.id === instanceId) ?? null
  const version = instance?.meta.version ?? manifest?.latest.release

  const groups = useMemo(() => {
    const out: Record<GroupKey, VersionEntry[]> = { release: [], snapshot: [], prerelease: [], old: [] }
    for (const v of manifest?.versions ?? []) out[classify(v)].push(v)
    return out
  }, [manifest])

  useEffect(() => {
    let alive = true
    void (async () => {
      try {
        const list = await api.detectJava()
        if (!alive) return
        setJavaInfo(
          list.length > 0
            ? `已检测到 Java ${list[0].major}（${list[0].path}）`
            : '未检测到可用 Java，启动时将自动下载 Temurin',
        )
      } catch (e) {
        if (alive) setJavaInfo(`Java 检测失败：${errText(e)}`)
      }
    })()
    return () => {
      alive = false
    }
  }, [])

  const installToInstance = async (v: VersionEntry) => {
    setInstalling(v.id)
    try {
      await api.installVersion(v.id)
      if (!instance || instance.meta.version !== v.id) {
        const name = `我的 ${v.id}`
        await api.createInstance(name, v.id, 'vanilla')
        notify('success', `已为 ${v.id} 创建实例「${name}」`)
        await refreshInstances()
      } else {
        notify('success', `${v.id} 已安装到当前实例`)
      }
    } catch (e) {
      notify('error', `下载安装失败：${errText(e)}`)
    } finally {
      setInstalling(null)
    }
  }

  const redownloadJava = async () => {
    if (!version) {
      notify('info', '暂无可用于判断 Java 版本的实例或版本清单')
      return
    }
    try {
      const selection = await api.ensureJava(version)
      setJavaInfo(`Java ${selection.major} 就绪（${selection.path}）`)
      notify('success', `Java ${selection.major} 已就绪`)
    } catch (e) {
      notify('error', `下载 Java 失败：${errText(e)}`)
    }
  }

  const progressRows = ['game', 'libraries', 'assets', 'java', 'online']
    .map((key) => ({ key, payload: progress[key] }))
    .filter((row) => row.payload)

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-4 border-b border-line">
        {tabs.map((t) => (
          <button key={t.key} className={`tab ${tab === t.key ? 'tab-active' : ''}`} onClick={() => setTab(t.key)}>
            {t.label}
          </button>
        ))}
        <div className="mb-2 ml-auto text-[11px] text-muted">
          {instance ? `安装目标：${instance.meta.name}` : '尚未选择实例'}
        </div>
      </div>

      {tab === 'vanilla' ? (
        <div className="space-y-3">
          {(Object.keys(groupsMeta) as GroupKey[]).map((key) => {
            const list = groups[key]
            const meta = groupsMeta[key]
            return (
              <VersionGroup
                key={key}
                title={meta.title}
                count={list.length}
                open={openGroups[key]}
                onToggle={() => setOpenGroups((s) => ({ ...s, [key]: !s[key] }))}
              >
                {list.length === 0 ? (
                  <div className="px-4 py-6 text-center text-[12px] text-muted">该分类暂无版本</div>
                ) : (
                  <>
                    {list.slice(0, limit).map((v) => (
                      <div key={v.id} className="row-item">
                        <span className="w-[140px] shrink-0 truncate text-[13px] font-medium text-text">{v.id}</span>
                        <span className="w-[96px] shrink-0 text-[12px] text-muted">{v.releaseTime.slice(0, 10)}</span>
                        <span className={meta.tagClass}>{meta.tag}</span>
                        <button
                          className="btn-ghost ml-auto"
                          disabled={installing !== null}
                          onClick={() => void installToInstance(v)}
                        >
                          {installing === v.id ? '下载中…' : '下载安装'}
                        </button>
                      </div>
                    ))}
                    {list.length > limit ? (
                      <button
                        className="w-full px-4 py-2 text-[12px] text-primary hover:bg-subtle"
                        onClick={() => setLimit((n) => n + 40)}
                      >
                        加载更多（已显示 {Math.min(limit, list.length)} / {list.length}）
                      </button>
                    ) : null}
                  </>
                )}
              </VersionGroup>
            )
          })}
        </div>
      ) : null}

      {tab === 'mod' || tab === 'shaderpack' || tab === 'resourcepack' ? (
        <ModManager
          key={tab}
          kind={tab}
          instanceId={instanceId}
          onlineOnly
          gameVersion={instance?.meta.version ?? null}
          loader={instance?.meta.loader ?? null}
        />
      ) : null}

      {tab === 'modpack' || tab === 'datapack' ? (
        <div className="card px-4 py-10 text-center text-[12px] text-muted">
          {tab === 'modpack' ? '整合包下载暂未开放，后续版本提供。' : '数据包下载暂未开放，后续版本提供。'}
        </div>
      ) : null}

      <section className="card px-4 py-3">
        <div className="flex items-center gap-3">
          <div className="min-w-0">
            <div className="text-[13px] font-medium text-text">Java 运行时</div>
            <div className="mt-0.5 truncate text-[11px] text-muted">{javaInfo}</div>
          </div>
          <div className="ml-auto text-[12px] text-muted">
            需要 JDK {requiredJdk(instance?.meta.version ?? version)} ·{' '}
            {config?.downloadSource === 'bmclapi' ? 'BMCLAPI 镜像' : '官方源'}
          </div>
          <button className="btn-ghost" onClick={() => void redownloadJava()}>
            重新下载 Java
          </button>
        </div>
      </section>

      <section className="card px-4 py-3">
        <div className="text-[13px] font-medium text-text">下载进度</div>
        {progressRows.length === 0 ? (
          <div className="py-6 text-center text-[12px] text-muted">暂无下载任务</div>
        ) : (
          <div className="mt-2 space-y-2.5">
            {progressRows.map((row) => {
              const p = row.payload!
              return (
                <div key={row.key} className="flex items-center gap-3">
                  <span className="w-[92px] shrink-0 text-[12px] text-text">
                    {categoryLabel[row.key] ?? row.key}
                  </span>
                  <span className="w-[86px] shrink-0 text-[11px] text-muted">
                    {p.done} / {p.total}
                  </span>
                  <div className="flex-1">
                    <ProgressBar
                      percent={p.percent}
                      tone={p.failed > 0 ? 'danger' : p.finished ? 'success' : 'primary'}
                    />
                  </div>
                  <span className="w-[42px] shrink-0 text-right text-[11px] text-muted">
                    {Math.round(p.percent)}%
                  </span>
                </div>
              )
            })}
          </div>
        )}
      </section>
    </div>
  )
}
