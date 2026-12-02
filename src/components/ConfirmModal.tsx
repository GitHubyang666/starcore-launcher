import { useEffect, useState } from 'react'
import { IconClose } from './icons'

interface Props {
  open: boolean
  title: string
  message: string
  /** 危险操作：确认按钮使用危险色 */
  danger?: boolean
  confirmText?: string
  pending?: boolean
  onCancel: () => void
  /** 第二层确认通过后执行 */
  onConfirm: () => void
}

/**
 * 两层二次确认弹窗（规格 §3.4-D）：
 * 第一层「确认操作」→ 点击确认后进入第二层「再次确认」→ 第二层确定才真正执行。
 * 任一层取消都会中止并回到第一层。
 */
export default function ConfirmModal({
  open,
  title,
  message,
  danger = true,
  confirmText = '确认',
  pending = false,
  onCancel,
  onConfirm,
}: Props) {
  const [step, setStep] = useState<1 | 2>(1)

  useEffect(() => {
    if (open) setStep(1)
  }, [open])

  if (!open) return null

  const isSecond = step === 2

  return (
    <div className="fixed inset-0 z-40 flex items-center justify-center bg-black/25 px-6">
      <div className="w-[380px] rounded-panel border border-line bg-card shadow-pop">
        <div className="flex items-center justify-between border-b border-line px-4 py-3">
          <span className="text-[13px] font-semibold text-text">
            {isSecond ? '再次确认' : title}
          </span>
          <button className="text-muted hover:text-text" onClick={onCancel} aria-label="关闭">
            <IconClose />
          </button>
        </div>

        <div className="px-4 py-5 text-[13px] leading-6 text-text">
          {isSecond ? (
            <div className="text-danger">
              此操作不可撤销，确定继续{confirmText === '删除' ? '删除' : '执行'}？
            </div>
          ) : (
            message
          )}
        </div>

        <div className="flex justify-end gap-2 border-t border-line px-4 py-3">
          <button className="btn-ghost" onClick={onCancel} disabled={pending}>
            取消
          </button>
          {isSecond ? (
            <button
              className={danger ? 'btn bg-danger text-white hover:bg-dangerDark' : 'btn-primary'}
              onClick={onConfirm}
              disabled={pending}
            >
              {pending ? '处理中…' : '确定'}
            </button>
          ) : (
            <button
              className={danger ? 'btn bg-danger text-white hover:bg-dangerDark' : 'btn-primary'}
              onClick={() => setStep(2)}
            >
              {confirmText}
            </button>
          )}
        </div>
      </div>
    </div>
  )
}
