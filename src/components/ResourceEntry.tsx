import type { ReactNode } from 'react'

interface Props {
  title: string
  versionLabel?: string
  /** 作者 · 简介 */
  subtitle?: string
  /** 2.3 万下载 · 19 天前 */
  meta?: string
  /** 1.21.4 · Fabric */
  compat?: string
  /** 启用开关（仅本地模组/资源包有） */
  enabled?: boolean
  onToggle?: () => void
  onDetail?: () => void
  onAction?: () => void
  actionText?: string
  actionDisabled?: boolean
  onDelete?: () => void
  warning?: string | null
  /** 右侧自定义区（如下载按钮） */
  right?: ReactNode
  icon?: ReactNode
}

/** 横向宽条目（规格 §3.3-C）：每行一条，非网格卡片 */
export default function ResourceEntry({
  title,
  versionLabel,
  subtitle,
  meta,
  compat,
  enabled,
  onToggle,
  onDetail,
  onAction,
  actionText = '安装',
  actionDisabled,
  onDelete,
  warning,
  right,
  icon,
}: Props) {
  return (
    <div className="border-b border-line last:border-b-0">
      <div className="flex items-start gap-3 px-4 py-3 transition-colors duration-150 hover:bg-subtle">
        <div className="mt-0.5 flex h-8 w-8 shrink-0 items-center justify-center rounded-lg border border-line bg-subtle text-primary">
          {icon ?? <span className="text-[11px] font-medium">PK</span>}
        </div>

        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-center gap-2">
            <span className="truncate text-[13px] font-medium text-text">{title}</span>
            {versionLabel ? <span className="text-[12px] text-muted">{versionLabel}</span> : null}
            {compat ? <span className="tag-pre">{compat}</span> : null}
            {enabled === true ? (
              <span className="tag bg-success/10 text-success">● 启用</span>
            ) : enabled === false ? (
              <span className="tag bg-chip text-muted">○ 已禁用</span>
            ) : null}
          </div>
          {subtitle ? <div className="mt-1 truncate text-[12px] text-muted">{subtitle}</div> : null}
          {meta ? <div className="mt-0.5 truncate text-[11px] text-muted">{meta}</div> : null}
          {warning ? <div className="mt-1 text-[11px] text-warn">⚠ {warning}</div> : null}
        </div>

        <div className="flex shrink-0 items-center gap-2 pt-0.5">
          {right}
          {onToggle ? (
            <button
              onClick={onToggle}
              className={`relative h-[18px] w-8 rounded-full transition-colors duration-150 ${
                enabled ? 'bg-primary' : 'bg-track'
              }`}
              title={enabled ? '点击禁用' : '点击启用'}
            >
              <span
                className={`absolute top-[2px] h-[14px] w-[14px] rounded-full bg-white transition-all duration-150 ${
                  enabled ? 'left-[16px]' : 'left-[2px]'
                }`}
              />
            </button>
          ) : null}
          {onAction ? (
            <button className="btn-primary !px-2.5 !py-1" onClick={onAction} disabled={actionDisabled}>
              {actionText}
            </button>
          ) : null}
          {onDetail ? (
            <button className="btn-ghost !px-2.5 !py-1" onClick={onDetail}>
              详情
            </button>
          ) : null}
          {onDelete ? (
            <button className="btn-danger !px-2.5 !py-1" onClick={onDelete}>
              删除
            </button>
          ) : null}
        </div>
      </div>
    </div>
  )
}
