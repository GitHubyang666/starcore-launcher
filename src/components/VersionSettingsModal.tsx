import { useEffect, useState } from 'react'
import { api, errText, type InstanceItem, type InstanceMeta, type JavaCheckInfo } from '../lib/api'
import { useLauncher } from '../store/launcherStore'
import { IconClose } from './icons'

interface Props {
  instanceId: string | null
  onClose: () => void
}

/** 版本设置弹窗（规格 §3.4-A）：仅作用于当前实例，保存写入 instance.json */
export default function VersionSettingsModal({ instanceId, onClose }: Props) {
  const notify = useLauncher((s) => s.notify)
  const refreshInstances = useLauncher((s) => s.refreshInstances)

  const [item, setItem] = useState<InstanceItem | null>(null)
  const [draft, setDraft] = useState<InstanceMeta | null>(null)
  const [javaCheck, setJavaCheck] = useState<JavaCheckInfo | null>(null)
  const [saving, setSaving] = useState(false)
  const [error, setError] = useState('')

  const loadJavaCheck = (id: string) => {
    void api
      .javaCheck(id)
      .then(setJavaCheck)
      .catch(() => setJavaCheck(null))
  }

  useEffect(() => {
    if (!instanceId) {
      setItem(null)
      setDraft(null)
      setJavaCheck(null)
      return
    }
    let alive = true
    void (async () => {
      try {
        const data = await api.getInstance(instanceId)
        if (!alive) return
        setItem(data)
        setDraft({ ...data.meta })
        loadJavaCheck(instanceId)
      } catch (e) {
        if (alive) setError(errText(e))
      }
    })()
    return () => {
      alive = false
    }
  }, [instanceId])

  if (!instanceId) return null

  const patch = (p: Partial<InstanceMeta>) => setDraft((d) => (d ? { ...d, ...p } : d))

  const pickJava = async () => {
    try {
      const path = await api.pickJavaFile()
      if (path) patch({ javaPath: path })
    } catch (e) {
      notify('error', `选择 Java 失败：${errText(e)}`)
    }
  }

  const openDir = async () => {
    try {
      const dirs = await api.instanceDirs(instanceId)
      await api.openPath(dirs.root)
    } catch (e) {
      notify('error', `打开目录失败：${errText(e)}`)
    }
  }

  const save = async () => {
    if (!draft) return
    if (draft.minMemoryMb < 512 || draft.maxMemoryMb < draft.minMemoryMb) {
      setError('最大内存需不小于最小内存，且最小不低于 512 MB')
      return
    }
    if (draft.windowWidth < 320 || draft.windowHeight < 240) {
      setError('窗口尺寸过小（宽 ≥ 320，高 ≥ 240）')
      return
    }
    setError('')
    setSaving(true)
    try {
      await api.updateInstance(instanceId, draft)
      await refreshInstances()
      notify('success', '版本设置已保存')
      onClose()
    } catch (e) {
      setError(errText(e))
    } finally {
      setSaving(false)
    }
  }

  return (
    <div className="fixed inset-0 z-40 flex items-center justify-center bg-black/25 px-6">
      <div className="w-[520px] rounded-panel border border-line bg-card shadow-pop">
        <div className="flex items-center justify-between border-b border-line px-4 py-3">
          <span className="text-[13px] font-semibold text-text">
            版本设置 · {item?.meta.version ?? ''}
            {item ? ` · ${item.meta.name}` : ''}
          </span>
          <button className="text-muted hover:text-text" onClick={onClose} aria-label="关闭">
            <IconClose />
          </button>
        </div>

        {!draft ? (
          <div className="px-4 py-10 text-center text-[12px] text-muted">{error || '加载中…'}</div>
        ) : (
          <div className="space-y-3 px-4 py-4">
            <div className="flex items-center gap-3">
              <span className="w-[74px] shrink-0 text-[12px] text-muted">Java 路径</span>
              <span className="min-w-0 flex-1 truncate font-mono text-[11px] text-muted">
                {draft.javaPath ?? '自动（Temurin 按版本匹配）'}
              </span>
              <button className="btn-ghost" onClick={() => void pickJava()}>
                选择…
              </button>
              {draft.javaPath ? (
                <button className="btn-ghost" onClick={() => patch({ javaPath: null })}>
                  自动
                </button>
              ) : null}
            </div>

            <div className="flex items-start gap-3">
              <span className="w-[74px] shrink-0 text-[12px] text-muted">Java 状态</span>
              <div className="min-w-0 flex-1">
                <div
                  className={`text-[12px] ${
                    javaCheck && !javaCheck.compatible
                      ? 'font-medium text-danger'
                      : 'text-muted'
                  }`}
                >
                  {javaCheck
                    ? javaCheck.message
                    : '需要 JDK – / 当前 Java 检测中…'}
                </div>
                {javaCheck ? (
                  <div className="mt-0.5 truncate text-[11px] text-muted">
                    {javaCheck.reason}
                    {javaCheck.autoDownload ? ' · 已开启自动下载' : ' · 未开启自动下载'}
                  </div>
                ) : null}
              </div>
            </div>

            <div className="flex items-center gap-3">
              <span className="w-[74px] shrink-0 text-[12px] text-muted">内存</span>
              <span className="text-[12px] text-muted">最小</span>
              <input
                className="input w-[92px] text-center"
                value={draft.minMemoryMb}
                onChange={(e) => patch({ minMemoryMb: Number(e.target.value) || 0 })}
              />
              <span className="text-[12px] text-muted">最大</span>
              <input
                className="input w-[92px] text-center"
                value={draft.maxMemoryMb}
                onChange={(e) => patch({ maxMemoryMb: Number(e.target.value) || 0 })}
              />
              <span className="text-[11px] text-muted">MB</span>
            </div>

            <div className="flex items-center gap-3">
              <span className="w-[74px] shrink-0 text-[12px] text-muted">JVM 参数</span>
              <input
                className="input flex-1 font-mono text-[12px]"
                placeholder="-XX:+UseG1GC -Dfile.encoding=UTF-8"
                value={draft.jvmArgs ?? ''}
                onChange={(e) => patch({ jvmArgs: e.target.value || null })}
              />
            </div>

            <div className="flex items-center gap-3">
              <span className="w-[74px] shrink-0 text-[12px] text-muted">窗口尺寸</span>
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
            </div>

            <div className="flex items-center gap-3">
              <span className="w-[74px] shrink-0 text-[12px] text-muted">加载器</span>
              <span className="text-[12px] text-text">
                {item?.loaderLabel ?? '原版'}
                {draft.loaderVersion ? ` ${draft.loaderVersion}` : ''}
              </span>
              <button className="btn-ghost ml-auto" onClick={() => void openDir()}>
                打开实例目录
              </button>
            </div>

            {error ? <div className="text-[12px] text-danger">{error}</div> : null}
          </div>
        )}

        <div className="flex justify-end gap-2 border-t border-line px-4 py-3">
          <button className="btn-ghost" onClick={onClose} disabled={saving}>
            取消
          </button>
          <button className="btn-primary" onClick={() => void save()} disabled={saving || !draft}>
            {saving ? '保存中…' : '保存'}
          </button>
        </div>
      </div>
    </div>
  )
}
