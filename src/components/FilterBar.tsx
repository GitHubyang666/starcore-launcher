import { IconSearch } from './icons'

export interface SelectOption {
  value: string
  label: string
}

interface Props {
  name: string
  onName: (v: string) => void
  version: string
  onVersion: (v: string) => void
  versionOptions: SelectOption[]
  source: string
  onSource: (v: string) => void
  sourceOptions?: SelectOption[]
  type: string
  onType: (v: string) => void
  typeOptions?: SelectOption[]
  onSearch: () => void
  onReset: () => void
  onImport?: () => void
  loading?: boolean
  hint?: string
}

/** 筛选条（规格 §3.3-C）：名称 / 版本 / 来源 / 类型 + 搜索 / 重置 / 导入 */
export default function FilterBar({
  name,
  onName,
  version,
  onVersion,
  versionOptions,
  source,
  onSource,
  sourceOptions,
  type,
  onType,
  typeOptions,
  onSearch,
  onReset,
  onImport,
  loading,
  hint,
}: Props) {
  return (
    <div className="card px-4 py-3">
      <div className="flex flex-wrap items-end gap-3">
        <div className="w-[180px]">
          <label className="label">名称</label>
          <input
            className="input"
            value={name}
            placeholder="输入名称关键词"
            onChange={(e) => onName(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Enter') onSearch()
            }}
          />
        </div>

        <div className="w-[130px]">
          <label className="label">版本</label>
          <select className="input" value={version} onChange={(e) => onVersion(e.target.value)}>
            {versionOptions.map((o) => (
              <option key={o.value} value={o.value}>
                {o.label}
              </option>
            ))}
          </select>
        </div>

        <div className="w-[130px]">
          <label className="label">来源</label>
          <select className="input" value={source} onChange={(e) => onSource(e.target.value)}>
            {(sourceOptions ?? []).map((o) => (
              <option key={o.value} value={o.value}>
                {o.label}
              </option>
            ))}
          </select>
        </div>

        <div className="w-[120px]">
          <label className="label">类型</label>
          <select className="input" value={type} onChange={(e) => onType(e.target.value)}>
            {(typeOptions ?? []).map((o) => (
              <option key={o.value} value={o.value}>
                {o.label}
              </option>
            ))}
          </select>
        </div>

        <div className="ml-auto flex items-center gap-2 pb-0.5">
          <button className="btn-ghost" onClick={onReset}>
            重置条件
          </button>
          <button className="btn-primary" onClick={onSearch} disabled={loading}>
            <IconSearch size={13} />
            {loading ? '搜索中…' : '搜索'}
          </button>
          {onImport ? (
            <button className="btn-ghost" onClick={onImport}>
              导入本地文件
            </button>
          ) : null}
        </div>
      </div>
      {hint ? <div className="mt-2 text-[11px] text-muted">{hint}</div> : null}
    </div>
  )
}
