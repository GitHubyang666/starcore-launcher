import { useCallback, useEffect, useState } from 'react'
import { api, errText, type InstanceItem } from '../lib/api'
import { useLauncher } from '../store/launcherStore'
import ConfirmModal from '../components/ConfirmModal'
import { IconDots, IconPlus, IconRefresh } from '../components/icons'

function typeTag(versionType: string, version?: string): { text: string; cls: string } {
  const t = (versionType || '').toLowerCase()
  const v = (version || '').toLowerCase()
  // 官方把 pre-release / rc 的 type 也标成 snapshot，这里按版本号再摘一层，避免标签混淆
  const isPre = v.includes('-pre') || v.includes('-rc')
  if (t === 'release') return { text: '正式', cls: 'tag-release' }
  if (t === 'snapshot') return isPre ? { text: '预发布', cls: 'tag-pre' } : { text: '快照', cls: 'tag-snapshot' }
  if (t === 'old_beta') return { text: '旧版 Beta', cls: 'tag-old' }
  if (t === 'old_alpha') return { text: '旧版 Alpha', cls: 'tag-old' }
  if (isPre) return { text: '预发布', cls: 'tag-pre' }
  return { text: '未知', cls: 'tag-old' }
}

/**
 * 版本管理页（规格 §3.3-B）：只展示本机 instances/ 已安装实例，
 * 不使用远程版本清单填充；远程清单只在下载中心「原版版本」Tab。
 */
export default function VersionsPage() {
  const instances = useLauncher((s) => s.instances)
  const instanceId = useLauncher((s) => s.instanceId)
  const busy = useLauncher((s) => s.busy)
  const notify = useLauncher((s) => s.notify)
  const setPage = useLauncher((s) => s.setPage)
  const setInstanceId = useLauncher((s) => s.setInstanceId)
  const refreshInstances = useLauncher((s) => s.refreshInstances)
  const openVersionSettings = useLauncher((s) => s.openVersionSettings)
  const setLogOpen = useLauncher((s) => s.setLogOpen)

  const [menu, setMenu] = useState<string | null>(null)
  const [createOpen, setCreateOpen] = useState(false)
  const [createName, setCreateName] = useState('')
  const [createVersion, setCreateVersion] = useState('')
  const [createLoader, setCreateLoader] = useState('vanilla')
  const [creating, setCreating] = useState(false)
  const [localVersions, setLocalVersions] = useState<string[]>([])
  const [renameId, setRenameId] = useState<string | null>(null)
  const [renameValue, setRenameValue] = useState('')
  const [deleteId, setDeleteId] = useState<string | null>(null)
  const [deleting, setDeleting] = useState(false)

  const loadLocalVersions = useCallback(async () => {
    try {
      const list = await api.listLocalVersions()
      setLocalVersions(list.map((v) => v.id))
    } catch {
      setLocalVersions([])
    }
  }, [])

  useEffect(() => {
    void loadLocalVersions()
  }, [loadLocalVersions])

  const refresh = async () => {
    await refreshInstances()
    await loadLocalVersions()
  }

  const openCreate = () => {
    const guess = localVersions[0] ?? ''
    setCreateVersion(guess)
    setCreateName(guess ? `我的 ${guess}` : '')
    setCreateLoader('vanilla')
    setCreateOpen(true)
  }

  const submitCreate = async () => {
    const name = createName.trim()
    const version = createVersion.trim()
    if (!version) {
      notify('error', '请填写 Minecraft 版本（可先到下载中心下载该版本）')
      return
    }
    setCreating(true)
    try {
      let loaderVersion: string | undefined
      if (createLoader === 'fabric') {
        const options = await api.fabricLoaderVersions(version)
        loaderVersion = options[0]?.version
        if (!loaderVersion) throw new Error('未获取到可用的 Fabric 加载器版本')
      }
      const item = await api.createInstance(name || version, version, createLoader, loaderVersion)
      notify('success', `实例「${item.meta.name}」已创建，开始下载游戏文件`)
      setCreateOpen(false)
      await refreshInstances()
      try {
        const report = await api.installVersion(version)
        notify(
          report.errors.length > 0 ? 'error' : 'success',
          report.errors.length > 0
            ? `游戏文件下载完成但有 ${report.errors.length} 处失败：${report.errors[0]}`
            : `${version} 游戏文件下载完成`,
        )
      } catch (e) {
        notify('error', `游戏文件下载失败：${errText(e)}`)
      }
      await refresh()
    } catch (e) {
      notify('error', `创建实例失败：${errText(e)}`)
    } finally {
      setCreating(false)
    }
  }

  const onLaunch = async (item: InstanceItem) => {
    setInstanceId(item.id)
    try {
      await api.launchInstance(item.id)
      notify('success', `已启动 ${item.meta.name}`)
      setLogOpen(true)
    } catch (e) {
      notify('error', `启动失败：${errText(e)}`)
    }
  }

  const submitRename = async () => {
    const item = instances.find((i) => i.id === renameId)
    if (!item) return
    const name = renameValue.trim()
    if (!name) {
      notify('error', '实例名不能为空')
      return
    }
    try {
      await api.updateInstance(item.id, { ...item.meta, name })
      notify('success', '已重命名')
      setRenameId(null)
      await refreshInstances()
    } catch (e) {
      notify('error', `重命名失败：${errText(e)}`)
    }
  }

  const confirmDelete = async () => {
    const id = deleteId
    if (!id) return
    setDeleting(true)
    try {
      await api.deleteInstance(id)
      notify('success', '实例已删除')
      setDeleteId(null)
      if (instanceId === id) setInstanceId(null)
      await refreshInstances()
    } catch (e) {
      notify('error', `删除失败：${errText(e)}`)
    } finally {
      setDeleting(false)
    }
  }

  const importLocal = async () => {
    try {
      const dir = await api.getDataDir()
      await api.openPath(`${dir}/versions`)
      notify('info', '已打开共享版本目录，放入本地版本文件夹后点击「刷新」')
    } catch (e) {
      notify('error', `打开目录失败：${errText(e)}`)
    }
  }

  const deleteTarget = instances.find((i) => i.id === deleteId) ?? null

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-2">
        <button className="btn-primary" onClick={openCreate}>
          <IconPlus size={13} />
          新建实例
        </button>
        <button className="btn-ghost" onClick={() => void importLocal()}>
          导入本地版本
        </button>
        <button className="btn-ghost ml-auto" onClick={() => void refresh()} disabled={busy.instances}>
          <IconRefresh size={13} />
          {busy.instances ? '刷新中…' : '刷新'}
        </button>
      </div>

      <div className="card overflow-hidden">
        <div className="flex items-center gap-2 border-b border-line px-4 py-2.5">
          <span className="text-[12px] font-medium text-text">已安装实例</span>
          <span className="text-[11px] text-muted">共 {instances.length} 个 · 数据源为本机 instances/</span>
          <button className="ml-auto text-[11px] text-primary" onClick={() => setPage('download')}>
            去下载中心下载版本
          </button>
        </div>

        {instances.length === 0 ? (
          <div className="flex flex-col items-center gap-3 px-4 py-12">
            <div className="text-[13px] font-medium text-text">本机还没有已安装实例</div>
            <div className="max-w-[420px] text-center text-[12px] text-muted">
              请到下载中心「原版版本」下载一个 Minecraft 版本，安装完成后会自动生成实例；也可以用「新建实例」手动创建。
            </div>
            <div className="flex gap-2">
              <button className="btn-primary" onClick={() => setPage('download')}>
                前往下载中心
              </button>
              <button className="btn-ghost" onClick={openCreate}>
                新建实例
              </button>
            </div>
          </div>
        ) : (
          instances.map((item) => {
            const tag = typeTag(item.versionType, item.meta.version)
            const active = item.id === instanceId
            return (
              <div
                key={item.id}
                className={`row-item relative ${active ? 'bg-subtle' : ''}`}
                onClick={() => setInstanceId(item.id)}
              >
                <span className="w-[150px] shrink-0 truncate text-[13px] font-medium text-text">
                  {item.meta.name}
                </span>
                <span className="w-[110px] shrink-0 text-[12px] text-muted">{item.meta.version}</span>
                <span className="w-[100px] shrink-0 text-[12px] text-muted">{item.loaderLabel}</span>
                <span className="w-[150px] shrink-0 truncate text-[12px] text-muted">
                  {item.meta.javaPath ? item.meta.javaPath.split('/').pop() : 'Java 自动检测'}
                </span>
                <span className="w-[120px] shrink-0 text-[12px] text-muted">
                  {item.meta.minMemoryMb}–{item.meta.maxMemoryMb} MB
                </span>
                <span className={tag.cls}>{tag.text}</span>
                {active ? <span className="text-[11px] text-primary">当前实例</span> : null}
                <button
                  className="ml-auto rounded-md px-1.5 py-1 text-muted transition-colors duration-150 hover:bg-subtle hover:text-text"
                  onClick={(e) => {
                    e.stopPropagation()
                    setMenu(menu === item.id ? null : item.id)
                  }}
                  aria-label="更多操作"
                >
                  <IconDots size={14} />
                </button>
                {menu === item.id ? (
                  <>
                    <div className="fixed inset-0 z-10" onClick={() => setMenu(null)} />
                    <div className="absolute right-3 top-9 z-20 w-[132px] rounded-panel border border-line bg-card py-1 shadow-pop">
                      <button
                        className="menu-item"
                        onClick={() => {
                          setMenu(null)
                          void onLaunch(item)
                        }}
                      >
                        启动
                      </button>
                      <button
                        className="menu-item"
                        onClick={() => {
                          setMenu(null)
                          openVersionSettings(item.id)
                        }}
                      >
                        版本设置
                      </button>
                      <button
                        className="menu-item"
                        onClick={() => {
                          setMenu(null)
                          setRenameId(item.id)
                          setRenameValue(item.meta.name)
                        }}
                      >
                        重命名
                      </button>
                      <button
                        className="menu-item-danger"
                        onClick={() => {
                          setMenu(null)
                          setDeleteId(item.id)
                        }}
                      >
                        删除
                      </button>
                    </div>
                  </>
                ) : null}
              </div>
            )
          })
        )}
      </div>

      {createOpen ? (
        <div className="fixed inset-0 z-40 flex items-center justify-center bg-black/25 px-6">
          <div className="w-[420px] rounded-panel border border-line bg-card shadow-pop">
            <div className="border-b border-line px-4 py-3 text-[13px] font-semibold text-text">新建实例</div>
            <div className="space-y-3 px-4 py-4">
              <label className="block">
                <span className="label">实例名称</span>
                <input className="input" value={createName} onChange={(e) => setCreateName(e.target.value)} />
              </label>
              <label className="block">
                <span className="label">Minecraft 版本</span>
                <input
                  className="input"
                  list="starcore-local-versions"
                  value={createVersion}
                  onChange={(e) => setCreateVersion(e.target.value)}
                  placeholder="如 1.21.4"
                />
                <datalist id="starcore-local-versions">
                  {localVersions.slice(0, 60).map((v) => (
                    <option key={v} value={v} />
                  ))}
                </datalist>
                <div className="hint">
                  {localVersions.length > 0
                    ? '候选来自本机已下载版本；更完整的版本请到下载中心选择'
                    : '本机还没有已下载版本，可先到下载中心下载，或直接填写版本号'}
                </div>
              </label>
              <label className="block">
                <span className="label">加载器</span>
                <select className="input" value={createLoader} onChange={(e) => setCreateLoader(e.target.value)}>
                  <option value="vanilla">原版（vanilla）</option>
                  <option value="fabric">Fabric（自动安装最新加载器）</option>
                </select>
              </label>
              <div className="hint">创建后会自动下载该版本的游戏文件到共享目录，进度见下载中心。</div>
            </div>
            <div className="flex justify-end gap-2 border-t border-line px-4 py-3">
              <button className="btn-ghost" onClick={() => setCreateOpen(false)} disabled={creating}>
                取消
              </button>
              <button className="btn-primary" onClick={() => void submitCreate()} disabled={creating}>
                {creating ? '创建中…' : '创建'}
              </button>
            </div>
          </div>
        </div>
      ) : null}

      {renameId ? (
        <div className="fixed inset-0 z-40 flex items-center justify-center bg-black/25 px-6">
          <div className="w-[380px] rounded-panel border border-line bg-card shadow-pop">
            <div className="border-b border-line px-4 py-3 text-[13px] font-semibold text-text">重命名实例</div>
            <div className="px-4 py-4">
              <input className="input" value={renameValue} onChange={(e) => setRenameValue(e.target.value)} />
            </div>
            <div className="flex justify-end gap-2 border-t border-line px-4 py-3">
              <button className="btn-ghost" onClick={() => setRenameId(null)}>
                取消
              </button>
              <button className="btn-primary" onClick={() => void submitRename()}>
                保存
              </button>
            </div>
          </div>
        </div>
      ) : null}

      <ConfirmModal
        open={deleteId !== null}
        title="确认操作"
        message={`删除实例「${deleteTarget?.meta.name ?? ''}」吗？该实例的存档、模组与配置都会一并删除。`}
        confirmText="删除"
        pending={deleting}
        onCancel={() => setDeleteId(null)}
        onConfirm={() => void confirmDelete()}
      />
    </div>
  )
}
