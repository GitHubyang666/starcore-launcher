import { useEffect, useState } from 'react'
import { api, errText, type AccountStore } from '../lib/api'
import { IconClose } from './icons'

interface Props {
  open: boolean
  onClose: () => void
  onSuccess: (store: AccountStore) => void
}

/**
 * 微软正版登录弹窗（规格 §3.4-B）：设备码 + 校验网址 + 轮询状态。
 * 轮询期间显示「等待授权…」，成功自动关闭并回填账号，失败在弹窗内显示中文错误。
 */
export default function MicrosoftLoginModal({ open, onClose, onSuccess }: Props) {
  const [configured, setConfigured] = useState<boolean | null>(null)
  const [userCode, setUserCode] = useState('')
  const [uri, setUri] = useState('')
  const [status, setStatus] = useState('等待授权…')
  const [failed, setFailed] = useState(false)
  const [deviceCode, setDeviceCode] = useState('')
  const [intervalSec, setIntervalSec] = useState(5)

  useEffect(() => {
    if (!open) return
    let cancelled = false
    setConfigured(null)
    setUserCode('')
    setUri('')
    setDeviceCode('')
    setStatus('正在申请设备码…')
    setFailed(false)

    void (async () => {
      try {
        const ok = await api.microsoftStatus()
        if (cancelled) return
        setConfigured(ok)
        if (!ok) {
          setFailed(true)
          setStatus('未配置微软登录客户端，请在「设置 → 微软登录」中填写「微软 OAuth Client ID」后重试')
          return
        }
        const payload = await api.microsoftDeviceStart()
        if (cancelled) return
        setUserCode(payload.userCode)
        setUri(payload.verificationUri)
        setDeviceCode(payload.deviceCode)
        setIntervalSec(payload.interval && payload.interval > 0 ? payload.interval : 5)
        setStatus('等待授权…')
      } catch (e) {
        if (cancelled) return
        setFailed(true)
        setStatus(`发起登录失败：${errText(e)}`)
      }
    })()

    return () => {
      cancelled = true
    }
  }, [open])

  useEffect(() => {
    if (!open || !deviceCode) return
    let alive = true
    let timer: number | undefined

    const tick = async () => {
      try {
        const result = await api.microsoftDevicePoll(deviceCode)
        if (!alive) return
        if (result.status === 'success') {
          setStatus('登录成功')
          if (result.store) onSuccess(result.store)
          window.setTimeout(() => {
            if (alive) onClose()
          }, 600)
          return
        }
        if (result.status === 'pending') {
          setStatus(result.message || '等待授权…')
          // 严格按微软返回的 interval 轮询
          timer = window.setTimeout(tick, Math.max(intervalSec, 1) * 1000)
          return
        }
        setFailed(true)
        setStatus(result.message || '登录失败，请重新发起登录')
      } catch (e) {
        if (!alive) return
        setFailed(true)
        setStatus(`登录轮询失败：${errText(e)}`)
      }
    }

    timer = window.setTimeout(tick, Math.max(intervalSec, 1) * 1000)
    return () => {
      alive = false
      if (timer) window.clearTimeout(timer)
    }
  }, [open, deviceCode, intervalSec, onSuccess, onClose])

  if (!open) return null

  const openUri = async () => {
    if (!uri) return
    try {
      await api.openUrl(uri)
    } catch {
      /* 打开失败时用户可手动复制网址 */
    }
  }

  return (
    <div className="fixed inset-0 z-40 flex items-center justify-center bg-black/25 px-6">
      <div className="w-[420px] rounded-panel border border-line bg-card shadow-pop">
        <div className="flex items-center justify-between border-b border-line px-4 py-3">
          <span className="text-[13px] font-semibold text-text">微软正版登录</span>
          <button className="text-muted hover:text-text" onClick={onClose} aria-label="关闭">
            <IconClose />
          </button>
        </div>

        <div className="space-y-3 px-4 py-5 text-[13px] text-text">
          <div className="flex items-start gap-2">
            <span className="text-muted">1.</span>
            <div className="min-w-0 flex-1">
              <div className="text-muted">打开网址</div>
              <div className="mt-0.5 flex items-center gap-2">
                <span className="truncate text-[12px] text-primary">{uri || '—'}</span>
                <button className="btn-ghost ml-auto shrink-0" onClick={() => void openUri()} disabled={!uri}>
                  打开
                </button>
              </div>
            </div>
          </div>
          <div className="flex items-start gap-2">
            <span className="text-muted">2.</span>
            <div className="min-w-0 flex-1">
              <div className="text-muted">输入设备码</div>
              <div className="mt-1 inline-block rounded-lg border border-line bg-subtle px-5 py-2 font-mono text-[15px] tracking-widest text-text">
                {userCode || '————'}
              </div>
            </div>
          </div>
          <div className={`text-[12px] ${failed ? 'text-danger' : 'text-muted'}`}>状态：{status}</div>
          {configured === false ? (
            <div className="hint">可在「设置 → 微软登录」中填写「微软 OAuth Client ID」后重试。</div>
          ) : null}
        </div>

        <div className="flex justify-end gap-2 border-t border-line px-4 py-3">
          <button className="btn-ghost" onClick={onClose}>
            取消
          </button>
        </div>
      </div>
    </div>
  )
}
