import { useEffect, useRef, useState } from 'react'
import { api, errText } from '../lib/api'
import { useLauncher } from '../store/launcherStore'
import { IconChevron } from './icons'

/**
 * 日志抽屉（规格 §3.4-E）：首页/启动后从底部弹出，等宽字体、自动滚底、可暂停、可清空与导出。
 */
export default function LogPanel() {
  const logs = useLauncher((s) => s.logs)
  const open = useLauncher((s) => s.logOpen)
  const setOpen = useLauncher((s) => s.setLogOpen)
  const clearLogs = useLauncher((s) => s.clearLogs)
  const notify = useLauncher((s) => s.notify)
  const instanceId = useLauncher((s) => s.instanceId)

  const [paused, setPaused] = useState(false)
  const boxRef = useRef<HTMLDivElement>(null)

  useEffect(() => {
    if (!open || paused) return
    const el = boxRef.current
    if (el) el.scrollTop = el.scrollHeight
  }, [logs, open, paused])

  const onExport = async () => {
    if (logs.length === 0) {
      notify('info', '当前没有可导出的日志')
      return
    }
    try {
      const path = await api.exportLog(
        instanceId ?? 'launcher',
        logs.map((l) => `${l.time}  ${l.text}`),
      )
      notify('success', `日志已导出：${path}`)
    } catch (e) {
      notify('error', `导出日志失败：${errText(e)}`)
    }
  }

  return (
    <section className="shrink-0 border-t border-line bg-card">
      <div className="flex h-10 items-center gap-3 px-6">
        <button
          className="flex items-center gap-1 text-[12px] font-medium text-text"
          onClick={() => setOpen(!open)}
        >
          日志
          <span className={`text-muted transition-transform duration-150 ${open ? 'rotate-180' : ''}`}>
            <IconChevron size={13} />
          </span>
          <span className="text-[11px] font-normal text-muted">{logs.length} 行</span>
        </button>

        <div className="ml-auto flex items-center gap-3">
          {open && (
            <button className="btn-link" onClick={() => setPaused(!paused)}>
              {paused ? '继续滚动' : '暂停滚动'}
            </button>
          )}
          <button className="btn-link" onClick={clearLogs}>
            清空
          </button>
          <button className="btn-link" onClick={onExport}>
            导出
          </button>
        </div>
      </div>

      {open && (
        <div
          ref={boxRef}
          className="h-[180px] overflow-y-auto border-t border-line bg-subtle px-6 py-2"
        >
          {logs.length === 0 ? (
            <div className="py-8 text-center text-[12px] text-muted">暂无日志输出</div>
          ) : (
            logs.map((l, i) => (
              <div key={`${l.time}-${i}`} className="log-line">
                <span className="mr-2 text-muted">{l.time}</span>
                {l.text}
              </div>
            ))
          )}
        </div>
      )}
    </section>
  )
}
