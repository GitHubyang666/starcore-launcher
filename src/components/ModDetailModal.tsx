import { useEffect, useState } from 'react'
import { api, errText, type ModrinthHit, type ModrinthVersion } from '../lib/api'
import { useLauncher } from '../store/launcherStore'
import { IconClose } from './icons'

interface Props {
  open: boolean
  /** 在线检索结果；本地条目详情时可为空 */
  item: ModrinthHit | null
  kind: 'mod' | 'shaderpack' | 'resourcepack'
  instanceId: string | null
  gameVersion?: string | null
  loader?: string | null
  onClose: () => void
  onInstalled: () => void
}

const kindLabel: Record<Props['kind'], string> = {
  mod: '模组',
  shaderpack: '光影包',
  resourcepack: '资源包',
}

function fmtDate(iso: string): string {
  if (!iso) return '时间未知'
  const d = new Date(iso)
  if (Number.isNaN(d.getTime())) return iso.slice(0, 10)
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`
}

/** 模组详情弹窗（规格 §3.4-C）：图标、名称、来源、简介、兼容版本、加载器、依赖项、版本选择、安装 */
export default function ModDetailModal({
  open,
  item,
  kind,
  instanceId,
  gameVersion,
  loader,
  onClose,
  onInstalled,
}: Props) {
  const notify = useLauncher((s) => s.notify)
  const [versions, setVersions] = useState<ModrinthVersion[]>([])
  const [selected, setSelected] = useState('')
  const [loading, setLoading] = useState(false)
  const [installing, setInstalling] = useState(false)
  const [error, setError] = useState('')

  useEffect(() => {
    if (!open || !item) return
    setVersions([])
    setSelected('')
    setError('')
    setLoading(true)
    api
      .modrinthVersions(item.projectId, gameVersion || undefined, loader || undefined)
      .then((list) => {
        setVersions(list)
        if (list.length > 0) setSelected(list[0].id)
      })
      .catch((e) => setError(errText(e)))
      .finally(() => setLoading(false))
  }, [open, item, gameVersion, loader])

  if (!open || !item) return null

  const current = versions.find((v) => v.id === selected) ?? null

  const onInstall = async () => {
    if (!instanceId) {
      notify('error', '请先选择一个实例')
      return
    }
    if (!current || !current.downloadUrl || !current.fileName) {
      notify('error', '该版本没有可下载文件')
      return
    }
    setInstalling(true)
    try {
      await api.modrinthInstall(
        instanceId,
        kind,
        current.downloadUrl,
        current.fileName,
        current.sha1 ?? null,
      )
      notify('success', `${kindLabel[kind]} ${item.title} 已安装到当前实例`)
      onInstalled()
      onClose()
    } catch (e) {
      notify('error', `安装失败：${errText(e)}`)
      setError(errText(e))
    } finally {
      setInstalling(false)
    }
  }

  return (
    <div className="fixed inset-0 z-40 flex items-center justify-center bg-black/25 px-6">
      <div className="w-[560px] rounded-panel border border-line bg-card shadow-pop">
        <div className="flex items-start gap-3 border-b border-line px-4 py-3">
          {item.iconUrl ? (
            <img
              src={item.iconUrl}
              alt=""
              className="h-10 w-10 rounded-lg border border-line object-cover"
            />
          ) : (
            <div className="flex h-10 w-10 items-center justify-center rounded-lg border border-line bg-subtle text-[12px] font-medium text-primary">
              {item.title.slice(0, 2)}
            </div>
          )}
          <div className="min-w-0 flex-1">
            <div className="flex items-center gap-2">
              <span className="truncate text-[13px] font-semibold text-text">{item.title}</span>
              {current ? <span className="text-[12px] text-muted">{current.versionNumber}</span> : null}
            </div>
            <div className="mt-0.5 text-[11px] text-muted">
              {item.author || '未知作者'} · Modrinth
              {current ? ` · ${fmtDate(current.datePublished)}` : ''}
            </div>
          </div>
          <button className="text-muted hover:text-text" onClick={onClose} aria-label="关闭">
            <IconClose />
          </button>
        </div>

        <div className="space-y-3 px-4 py-4 text-[12px] text-text">
          <div className="leading-5">
            <span className="text-muted">简介：</span>
            {item.description || '无简介'}
          </div>
          <div>
            <span className="text-muted">兼容版本：</span>
            {current && current.gameVersions.length > 0
              ? current.gameVersions.slice(0, 8).join(' / ')
              : '—'}
          </div>
          <div>
            <span className="text-muted">加载器：</span>
            {current && current.loaders.length > 0 ? current.loaders.join(' / ') : '—'}
          </div>
          <div>
            <span className="text-muted">依赖项：</span>
            由 Modrinth 元数据决定，安装后如缺少前置会在资源列表给出告警
          </div>

          <div className="flex items-end gap-3 pt-1">
            <div className="w-[260px]">
              <label className="label">安装版本</label>
              <select
                className="input"
                value={selected}
                onChange={(e) => setSelected(e.target.value)}
                disabled={loading || versions.length === 0}
              >
                {versions.length === 0 ? (
                  <option value="">{loading ? '加载中…' : '没有可用版本'}</option>
                ) : (
                  versions.map((v, i) => (
                    <option key={v.id} value={v.id}>
                      {v.versionNumber}
                      {i === 0 ? '（最新）' : ''}
                    </option>
                  ))
                )}
              </select>
            </div>
            <div className="flex-1 text-[11px] text-muted">
              目标实例：{instanceId ?? '未选择'}
              {gameVersion ? ` · ${gameVersion}` : ''}
              {loader ? ` · ${loader}` : ''}
            </div>
          </div>

          {error ? <div className="text-[12px] text-danger">{error}</div> : null}
        </div>

        <div className="flex justify-end gap-2 border-t border-line px-4 py-3">
          <button className="btn-ghost" onClick={onClose} disabled={installing}>
            取消
          </button>
          <button className="btn-primary" onClick={onInstall} disabled={installing || !current}>
            {installing ? '安装中…' : '安装'}
          </button>
        </div>
      </div>
    </div>
  )
}
