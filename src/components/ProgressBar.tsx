interface Props {
  percent: number
  /** 完成态使用成功色，失败态使用危险色 */
  tone?: 'primary' | 'success' | 'danger'
  height?: number
}

export default function ProgressBar({ percent, tone = 'primary', height = 6 }: Props) {
  const value = Math.max(0, Math.min(100, Number.isFinite(percent) ? percent : 0))
  const color =
    tone === 'success' ? 'bg-success' : tone === 'danger' ? 'bg-danger' : 'bg-primary'
  return (
    <div
      className="w-full overflow-hidden rounded-full bg-track"
      style={{ height }}
      role="progressbar"
      aria-valuenow={Math.round(value)}
      aria-valuemin={0}
      aria-valuemax={100}
    >
      <div
        className={`h-full rounded-full transition-all duration-300 ${color}`}
        style={{ width: `${value}%` }}
      />
    </div>
  )
}
