import { useCallback, useEffect, useRef, useState } from 'react'
import { open } from '@tauri-apps/plugin-dialog'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import {
  api,
  errText,
  fmtSize,
  type ModMeta,
  type ModrinthHit,
  type PackItem,
} from '../lib/api'
import { useLauncher } from '../store/launcherStore'
import FilterBar from './FilterBar'
import ResourceEntry from './ResourceEntry'
import ConfirmModal from './ConfirmModal'
import ModDetailModal from './ModDetailModal'

export type ResourceKind = 'mod' | 'shaderpack' | 'resourcepack'

interface Props {
  kind: ResourceKind
  instanceId: string | null
  /** 下载中心复用：只展示在线检索，不展示本地列表 */
  onlineOnly?: boolean
  /** 当前实例的 MC 版本 / 加载器，用于在线过滤与展示 */
  gameVersion?: string | null
  loader?: string | null
  /** 本地列表刷新完成后回调（页面用于显示计数） */
  onCountChange?: (n: number) => void
}

const kindLabel: Record<ResourceKind, string> = {
  mod: '模组',
  shaderpack: '光影包',
  resourcepack: '资源包',
}

function accepted(kind: ResourceKind, path: string): boolean {
  const lower = path.toLowerCase()
  if (kind === 'mod') return lower.endsWith('.jar') || lower.endsWith('.jar.disabled')
  if (kind === 'shaderpack') return lower.endsWith('.zip') || lower.endsWith('.jar')
  return lower.endsWith('.zip')
}

/**
 * 模组 / 光影 / 资源包管理（规格 §3.3-C）
 * 主体 = 当前实例已安装资源列表；在线检索下载收在页面底部按钮展开的独立子面板中。
 */
export default function ModManager({
  kind,
  instanceId,
  onlineOnly = false,
  gameVersion,
  loader,
  onCountChange,
}: Props) {
  const notify = useLauncher((s) => s.notify)
  const [local, setLocal] = useState<(ModMeta | PackItem)[]>([])
  const [loading, setLoading] = useState(false)
  const [keyword, setKeyword] = useState('')
  const [versionFilter, setVersionFilter] = useState('')
  const [source, setSource] = useState('modrinth')
  const [typeFilter, setTypeFilter] = useState('all')
  const [online, setOnline] = useState<ModrinthHit[]>([])
  const [searching, setSearching] = useState(false)
  const [onlineError, setOnlineError] = useState('')
  const [detail, setDetail] = useState<ModrinthHit | null>(null)
  const [pendingDelete, setPendingDelete] = useState<string | null>(null)
  const [deleting, setDeleting] = useState(false)
  const [dragActive, setDragActive] = useState(false)
  const [onlinePanel, setOnlinePanel] = useState(onlineOnly)
  const refreshTick = useRef(0)

  const isMod = kind === 'mod'
  const showOnline = onlineOnly || onlinePanel

  const loadLocal = useCallback(async () => {
    if (!instanceId || onlineOnly) return
    setLoading(true)
    try {
      const list =
        kind === 'mod'
          ? await api.listMods(instanceId)
          : kind === 'shaderpack'
            ? await api.listShaderpacks(instanceId)
            : await api.listResourcepacks(instanceId)
      setLocal(list)
      onCountChange?.(list.length)
    } catch (e) {
      notify('error', `读取${kindLabel[kind]}列表失败：${errText(e)}`)
    } finally {
      setLoading(false)
    }
  }, [instanceId, kind, onlineOnly, notify, onCountChange])

  useEffect(() => {
    void loadLocal()
  }, [loadLocal])

  // 拖拽导入（规格 §3.3-C）
  useEffect(() => {
    if (!instanceId || onlineOnly) return
    let unlisten: (() => void) | undefined
    let disposed = false

    void (async () => {
      const un = await getCurrentWebview().onDragDropEvent((event) => {
        const payload = event.payload
        if (payload.type === 'over') {
          setDragActive(true)
          return
        }
        if (payload.type === 'leave') {
          setDragActive(false)
          return
        }
        if (payload.type === 'drop') {
          setDragActive(false)
          const paths = payload.paths.filter((p) => accepted(kind, p))
          if (paths.length === 0) {
            useLauncher.getState().notify('info', '拖入的文件类型与该分类不匹配')
            return
          }
          void importFiles(paths)
        }
      })
      if (disposed) un()
      else unlisten = un
    })()

    return () => {
      disposed = true
      unlisten?.()
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [instanceId, kind, onlineOnly])

  const importFiles = async (sources: string[]) => {
    const id = useLauncher.getState().instanceId
    if (!id) return
    try {
      const names =
        kind === 'mod'
          ? await api.importMods(id, sources)
          : kind === 'shaderpack'
            ? await api.importShaderpacks(id, sources)
            : await api.importResourcepacks(id, sources)
      useLauncher.getState().notify('success', `已导入 ${names.length} 个${kindLabel[kind]}文件`)
      refreshTick.current += 1
      await loadLocal()
    } catch (e) {
      useLauncher.getState().notify('error', `导入失败：${errText(e)}`)
    }
  }

  const pickAndImport = async () => {
    const picked = await open({
      multiple: true,
      directory: false,
      filters: [
        {
          name: kindLabel[kind],
          extensions: kind === 'mod' ? ['jar'] : kind === 'shaderpack' ? ['zip', 'jar'] : ['zip'],
        },
      ],
    })
    const sources = Array.isArray(picked) ? picked : picked ? [picked] : []
    if (sources.length === 0) return
    await importFiles(sources)
  }

  const doSearch = async () => {
    if (source === 'curseforge') {
      setOnlineError('CurseForge 需要配置 API Key，未配置时不可检索')
      setOnline([])
      return
    }
    if (!instanceId) {
      setOnlineError('请先在首页或版本管理页选择一个实例')
      setOnline([])
      return
    }
    setSearching(true)
    setOnlineError('')
    try {
      const res = await api.modrinthSearch(
        keyword.trim(),
        kind,
        versionFilter || gameVersion || undefined,
        loader || undefined,
      )
      setOnline(res.hits)
      if (res.hits.length === 0) setOnlineError('没有匹配的资源，可放宽筛选条件')
    } catch (e) {
      setOnline([])
      setOnlineError(`检索失败：${errText(e)}`)
    } finally {
      setSearching(false)
    }
  }

  const resetFilter = () => {
    setKeyword('')
    setVersionFilter('')
    setSource('modrinth')
    setTypeFilter('all')
    setOnline([])
    setOnlineError('')
  }

  const toggleLocal = async (item: ModMeta | PackItem) => {
    const id = useLauncher.getState().instanceId
    if (!id) return
    try {
      if (kind === 'mod') {
        const m = item as ModMeta
        await api.setModEnabled(id, m.fileName, !m.enabled)
      } else if (kind === 'shaderpack') {
        const p = item as PackItem
        await api.setActiveShaderpack(id, p.active ? '' : p.fileName)
      } else {
        notify('info', '资源包暂不支持在此处切换，请在游戏内启用')
        return
      }
      await loadLocal()
    } catch (e) {
      notify('error', `操作失败：${errText(e)}`)
    }
  }

  const confirmDelete = async () => {
    const id = useLauncher.getState().instanceId
    const fileName = pendingDelete
    if (!id || !fileName) return
    setDeleting(true)
    try {
      if (kind === 'mod') await api.deleteMod(id, fileName)
      else if (kind === 'shaderpack') await api.deleteShaderpack(id, fileName)
      else await api.deleteResourcepack(id, fileName)
      notify('success', '已删除')
      setPendingDelete(null)
      await loadLocal()
    } catch (e) {
      notify('error', `删除失败：${errText(e)}`)
    } finally {
      setDeleting(false)
    }
  }

  const versionOptions = [
    { value: '', label: gameVersion ? `全部（当前 ${gameVersion}）` : '全部' },
    ...(gameVersion ? [{ value: gameVersion, label: gameVersion }] : []),
  ]
  const sourceOptions = [
    { value: 'modrinth', label: 'Modrinth' },
    { value: 'curseforge', label: 'CurseForge' },
  ]
  const typeOptions = [
    { value: 'all', label: '全部' },
    ...(isMod
      ? [
          { value: 'fabric', label: 'Fabric' },
          { value: 'forge', label: 'Forge' },
          { value: 'neoforge', label: 'NeoForge' },
        ]
      : []),
  ]

  const localList = local.filter((item) => {
    if (!keyword.trim()) return true
    const name = ((item as ModMeta).name ?? '') as string
    const file = item.fileName ?? ''
    return `${name}${file}`.toLowerCase().includes(keyword.trim().toLowerCase())
  })

  return (
    <div className="space-y-4">
      {!onlineOnly ? (
        <div className="card overflow-hidden">
          <div className="flex items-center gap-2 border-b border-line px-4 py-2.5">
            <span className="text-[12px] font-medium text-text">已安装{kindLabel[kind]}</span>
            <span className="text-[11px] text-muted">共 {local.length} 个</span>
            {dragActive ? (
              <span className="ml-auto text-[11px] text-primary">松开以导入文件</span>
            ) : (
              <span className="ml-auto text-[11px] text-muted">支持拖拽文件到本页导入</span>
            )}
            <button className="btn-ghost ml-2" onClick={() => void pickAndImport()} disabled={!instanceId}>
              导入本地文件
            </button>
          </div>
          {!instanceId ? (
            <div className="px-4 py-10 text-center text-[12px] text-muted">
              请先在首页或版本管理页选择一个实例，再管理{kindLabel[kind]}
            </div>
          ) : loading ? (
            <div className="px-4 py-10 text-center text-[12px] text-muted">加载中…</div>
          ) : localList.length === 0 ? (
            <div className="flex flex-col items-center gap-2 px-4 py-10">
              <div className="text-[13px] font-medium text-text">当前实例还没有{kindLabel[kind]}</div>
              <div className="text-[12px] text-muted">
                可点击「导入本地文件」或把文件拖到本页；也可以从下方「在线下载{kindLabel[kind]}」获取
              </div>
            </div>
          ) : (
            localList.map((item) => {
              const m = item as ModMeta
              const p = item as PackItem
              const warnings = item.warnings ?? []
              const name = m.name ?? item.fileName
              const title = p.active ? `${name}（当前光影）` : name
              return (
                <ResourceEntry
                  key={item.fileName}
                  title={title}
                  versionLabel={m.version ?? undefined}
                  subtitle={
                    [m.authors?.length ? `作者 ${m.authors.join('、')}` : '', m.description ?? p.description ?? '']
                      .filter(Boolean)
                      .join(' · ') || item.fileName
                  }
                  meta={`${fmtSize(item.fileSize)}${m.loader ? ` · ${m.loader}` : ''}${
                    p.format ? ` · 格式 ${p.format}` : ''
                  }`}
                  compat={m.mcVersionConstraint ?? undefined}
                  enabled={kind === 'mod' ? m.enabled : p.active || p.enabled}
                  onToggle={() => void toggleLocal(item)}
                  onDetail={
                    kind === 'mod' && m.parseError
                      ? () => notify('info', `无法读取信息：${m.parseError}`)
                      : undefined
                  }
                  onDelete={() => setPendingDelete(item.fileName)}
                  warning={warnings.length > 0 ? warnings.join('；') : null}
                  icon={<span className="text-[11px] font-medium">{kindLabel[kind][0]}</span>}
                />
              )
            })
          )}
        </div>
      ) : null}

      {!onlineOnly ? (
        <button
          className="btn-ghost w-full justify-center"
          onClick={() => setOnlinePanel((v) => !v)}
          disabled={!instanceId}
        >
          {onlinePanel ? `收起在线下载${kindLabel[kind]}` : `在线下载${kindLabel[kind]}`}
        </button>
      ) : null}

      {showOnline ? (
        <>
          <FilterBar
            name={keyword}
            onName={setKeyword}
            version={versionFilter}
            onVersion={setVersionFilter}
            versionOptions={versionOptions}
            source={source}
            onSource={setSource}
            sourceOptions={sourceOptions}
            type={typeFilter}
            onType={setTypeFilter}
            typeOptions={typeOptions}
            onSearch={doSearch}
            onReset={resetFilter}
            onImport={undefined}
            loading={searching}
            hint={
              instanceId
                ? `在线来源 Modrinth，按当前实例版本与加载器过滤${loader ? `（${loader}）` : ''}`
                : '尚未选择实例，在线检索不可用'
            }
          />

          <div className="card overflow-hidden">
            <div className="flex items-center gap-2 border-b border-line px-4 py-2.5">
              <span className="text-[12px] font-medium text-text">在线{kindLabel[kind]}</span>
              <span className="text-[11px] text-muted">
                {online.length > 0 ? `检索到 ${online.length} 条` : '点击搜索获取 Modrinth 资源'}
              </span>
              {!onlineOnly ? (
                <button className="ml-auto text-[11px] text-muted hover:text-text" onClick={() => setOnlinePanel(false)}>
                  收起
                </button>
              ) : null}
            </div>
            {onlineError ? (
              <div className="px-4 py-8 text-center text-[12px] text-muted">{onlineError}</div>
            ) : online.length === 0 ? (
              <div className="px-4 py-8 text-center text-[12px] text-muted">
                暂无在线结果，填写条件后点击「搜索」
              </div>
            ) : (
              online.map((hit) => (
                <ResourceEntry
                  key={hit.projectId}
                  title={hit.title}
                  subtitle={[hit.author ? `作者 ${hit.author}` : '', hit.description]
                    .filter(Boolean)
                    .join(' · ')}
                  meta={`${hit.downloads.toLocaleString()} 次下载 · ${hit.categories.slice(0, 2).join(' / ')}`}
                  compat={
                    hit.versions.slice(-1)[0]
                      ? `${hit.versions.slice(-1)[0]} · ${hit.loaders.slice(0, 2).join('/')}`
                      : undefined
                  }
                  onAction={() => setDetail(hit)}
                  actionText="详情"
                  icon={<span className="text-[11px] font-medium">{kindLabel[kind][0]}</span>}
                />
              ))
            )}
          </div>
        </>
      ) : null}

      <ModDetailModal
        open={detail !== null}
        item={detail}
        kind={kind}
        instanceId={instanceId}
        gameVersion={versionFilter || gameVersion}
        loader={loader}
        onClose={() => setDetail(null)}
        onInstalled={() => void loadLocal()}
      />

      <ConfirmModal
        open={pendingDelete !== null}
        title="确认操作"
        message={`删除该${kindLabel[kind]}文件「${pendingDelete ?? ''}」吗？`}
        confirmText="删除"
        pending={deleting}
        onCancel={() => setPendingDelete(null)}
        onConfirm={() => void confirmDelete()}
      />
    </div>
  )
}
