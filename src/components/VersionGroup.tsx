import type { ReactNode } from 'react'
import { IconChevron } from './icons'

interface Props {
  title: string
  count: number
  open: boolean
  onToggle: () => void
  tagClass?: string
  hint?: string
  children?: ReactNode
}

/** 版本分组手风琴（规格 §3.3-B）：标题 + 括号数量，点击展开/收起 */
export default function VersionGroup({ title, count, open, onToggle, tagClass, hint, children }: Props) {
  return (
    <div className="card overflow-hidden">
      <button
        className="flex w-full items-center gap-2 px-4 py-3 text-left transition-colors duration-150 hover:bg-subtle"
        onClick={onToggle}
      >
        <span className={`text-muted transition-transform duration-150 ${open ? 'rotate-90' : ''}`}>
          <IconChevron size={13} />
        </span>
        <span className={`text-[13px] font-medium ${tagClass ?? 'text-text'}`}>{title}</span>
        <span className="text-[12px] text-muted">({count})</span>
        {hint ? <span className="ml-auto text-[12px] text-muted">{hint}</span> : null}
      </button>
      {open ? <div className="border-t border-line">{children}</div> : null}
    </div>
  )
}
