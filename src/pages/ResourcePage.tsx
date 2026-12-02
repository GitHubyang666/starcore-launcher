import { useState } from 'react'
import { useLauncher } from '../store/launcherStore'
import ModManager, { type ResourceKind } from '../components/ModManager'

type TabKey = ResourceKind | 'datapack'

const tabs: { key: TabKey; label: string }[] = [
  { key: 'mod', label: '模组' },
  { key: 'shaderpack', label: '光影包' },
  { key: 'resourcepack', label: '资源包' },
  { key: 'datapack', label: '数据包' },
]

/** 模组 / 光影 / 资源包页（规格 §3.3-C）：顶部 Tab + 筛选条 + 横向宽条目 */
export default function ResourcePage() {
  const instanceId = useLauncher((s) => s.instanceId)
  const instances = useLauncher((s) => s.instances)
  const setPage = useLauncher((s) => s.setPage)
  const [tab, setTab] = useState<TabKey>('mod')
  const [count, setCount] = useState(0)

  const instance = instances.find((i) => i.id === instanceId) ?? null
  const loader = instance?.meta.loader ?? null

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-4 border-b border-line">
        {tabs.map((t) => (
          <button
            key={t.key}
            className={`tab ${tab === t.key ? 'tab-active' : ''}`}
            onClick={() => {
              setTab(t.key)
              setCount(0)
            }}
          >
            {t.label}
            {tab === t.key && t.key !== 'datapack' ? `（${count}）` : ''}
          </button>
        ))}
        <div className="mb-2 ml-auto text-[11px] text-muted">
          {instance ? (
            <span>
              当前实例：{instance.meta.name} · {instance.meta.version} · {instance.loaderLabel}
            </span>
          ) : (
            <button className="text-primary" onClick={() => setPage('versions')}>
              尚未选择实例，前往版本管理
            </button>
          )}
        </div>
      </div>

      {tab === 'datapack' ? (
        <div className="card px-4 py-10 text-center text-[12px] text-muted">
          数据包管理暂未开放，后续版本提供；当前可在实例目录的 saves 中手动放置数据包。
        </div>
      ) : (
        <ModManager
          key={tab}
          kind={tab}
          instanceId={instanceId}
          gameVersion={instance?.meta.version ?? null}
          loader={loader}
          onCountChange={setCount}
        />
      )}
    </div>
  )
}
