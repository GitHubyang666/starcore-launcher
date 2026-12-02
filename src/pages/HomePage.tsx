import { useEffect, useMemo, useState } from 'react'
import { api, errText, type JavaCheckInfo } from '../lib/api'
import { useLauncher } from '../store/launcherStore'
import { IconFolder, IconPlay, IconRefresh, IconStop } from '../components/icons'

type AccountType = 'msa' | 'offline'

function InfoCard({ label, value, hint }: { label: string; value: string; hint?: string }) {
  return (
    <div className="card min-w-0 flex-1 px-4 py-3">
      <div className="text-[11px] text-muted">{label}</div>
      <div className="mt-1 truncate text-[13px] font-medium text-text">{value}</div>
      <div className="mt-0.5 truncate text-[11px] text-muted">{hint ?? '\u00a0'}</div>
    </div>
  )
}

/**
 * 首页（规格 §3.3-A：PCL2 式左右两栏）
 * 左栏：账号类型切换 → 头像占位 → 账号下拉 → 版本下拉（仅本机 instances/）→ 启动大按钮 → 版本选择/版本设置
 * 右栏：Java/内存/分辨率信息卡 + 最近启动记录（空数据占位）
 */
export default function HomePage() {
  const instanceId = useLauncher((s) => s.instanceId)
  const setInstanceId = useLauncher((s) => s.setInstanceId)
  const instances = useLauncher((s) => s.instances)
  const accounts = useLauncher((s) => s.accounts)
  const config = useLauncher((s) => s.config)
  const running = useLauncher((s) => s.running)
  const notify = useLauncher((s) => s.notify)
  const setPage = useLauncher((s) => s.setPage)
  const setLogOpen = useLauncher((s) => s.setLogOpen)
  const openVersionSettings = useLauncher((s) => s.openVersionSettings)
  const refreshRunning = useLauncher((s) => s.refreshRunning)
  const refreshAccounts = useLauncher((s) => s.refreshAccounts)

  const instance = instances.find((i) => i.id === instanceId) ?? null
  const currentAccount = accounts.accounts.find((a) => a.id === accounts.currentId) ?? null
  const [accountType, setAccountType] = useState<AccountType>(
    currentAccount?.accountType === 'msa' ? 'msa' : 'offline',
  )
  const isRunning = running.some((r) => r.instanceId === instanceId)
  const [javaCheck, setJavaCheck] = useState<JavaCheckInfo | null>(null)

  useEffect(() => {
    if (!instanceId) {
      setJavaCheck(null)
      return
    }
    let alive = true
    void api
      .javaCheck(instanceId)
      .then((info) => {
        if (alive) setJavaCheck(info)
      })
      .catch(() => {
        if (alive) setJavaCheck(null)
      })
    return () => {
      alive = false
    }
  }, [instanceId, instance?.meta.javaPath, instance?.meta.version])

  useEffect(() => {
    void refreshRunning()
  }, [refreshRunning])

  useEffect(() => {
    setAccountType(currentAccount?.accountType === 'msa' ? 'msa' : 'offline')
  }, [currentAccount?.id, currentAccount?.accountType])

  const typedAccounts = useMemo(
    () => accounts.accounts.filter((a) => a.accountType === accountType),
    [accounts.accounts, accountType],
  )

  const loaderLabel = instance?.loaderLabel ?? instance?.meta.loader ?? 'vanilla'
  const javaText = instance?.meta.javaPath
    ? `自定义：${instance.meta.javaPath}`
    : javaCheck?.currentPath
      ? `自动（已匹配 JDK ${javaCheck.currentMajor ?? '?'}）`
      : javaCheck
        ? `自动（启动时补装 JDK ${javaCheck.requiredMajor}）`
        : config?.javaAutoDownload
          ? '自动检测 Temurin'
          : '未指定'
  const memoryText = instance
    ? `${instance.meta.minMemoryMb} – ${instance.meta.maxMemoryMb} MB`
    : config
      ? `${config.defaultMinMemoryMb} – ${config.defaultMaxMemoryMb} MB`
      : '—'
  const windowText = instance
    ? `${instance.meta.windowWidth} × ${instance.meta.windowHeight}`
    : config
      ? `${config.windowWidth} × ${config.windowHeight}`
      : '—'

  const recent = useMemo(() => {
    return instances
      .filter((i) => i.meta.lastPlayedAt)
      .sort((a, b) => (b.meta.lastPlayedAt ?? '').localeCompare(a.meta.lastPlayedAt ?? ''))
      .slice(0, 5)
  }, [instances])

  const switchAccountType = (type: AccountType) => {
    setAccountType(type)
    const first = accounts.accounts.find((a) => a.accountType === type)
    if (!first) {
      notify('info', type === 'msa' ? '还没有微软正版账号，前往账号管理登录' : '还没有离线账号，前往账号管理添加')
      return
    }
    if (accounts.currentId !== first.id) void selectAccount(first.id)
  }

  const selectAccount = async (id: string) => {
    if (!id) return
    try {
      await api.setCurrentAccount(id)
      await refreshAccounts()
    } catch (e) {
      notify('error', `切换账号失败：${errText(e)}`)
    }
  }

  const onLaunch = async () => {
    if (!instance) {
      notify('info', instances.length === 0 ? '本机还没有已安装实例，请先去下载中心下载版本' : '请先选择要启动的实例')
      setPage('versions')
      return
    }
    try {
      await api.launchInstance(instance.id)
      setLogOpen(true)
      await refreshRunning()
    } catch (e) {
      notify('error', `启动失败：${errText(e)}`)
    }
  }

  const onStop = async () => {
    if (!instance) return
    try {
      await api.stopInstance(instance.id)
      notify('success', '已停止游戏进程')
      await refreshRunning()
    } catch (e) {
      notify('error', `停止失败：${errText(e)}`)
    }
  }

  const openInstanceDir = async () => {
    if (!instance) return
    try {
      const dirs = await api.instanceDirs(instance.id)
      await api.openPath(dirs.root ?? instance.dir)
    } catch (e) {
      notify('error', `打开目录失败：${errText(e)}`)
    }
  }

  return (
    <div className="flex items-start gap-4">
      {/* 左栏：竖排操作区 */}
      <aside className="card flex w-[320px] shrink-0 flex-col gap-3 p-4">
        {/* 账号类型切换 */}
        <div className="grid grid-cols-2 gap-1 rounded-lg bg-subtle p-1">
          <button
            className={`rounded-md py-1.5 text-[12px] transition-colors duration-150 ${
              accountType === 'msa' ? 'bg-card text-primary shadow-sm' : 'text-muted hover:text-text'
            }`}
            onClick={() => switchAccountType('msa')}
          >
            正版
          </button>
          <button
            className={`rounded-md py-1.5 text-[12px] transition-colors duration-150 ${
              accountType === 'offline' ? 'bg-card text-primary shadow-sm' : 'text-muted hover:text-text'
            }`}
            onClick={() => switchAccountType('offline')}
          >
            离线
          </button>
        </div>

        {/* 头像占位 */}
        <div className="flex flex-col items-center gap-2 py-1">
          <div className="flex h-16 w-16 items-center justify-center overflow-hidden rounded-full border border-line bg-subtle text-[18px] font-medium text-primary">
            {currentAccount?.avatar ? (
              <img src={currentAccount.avatar} alt="" className="h-full w-full object-cover" />
            ) : currentAccount ? (
              currentAccount.username.slice(0, 1).toUpperCase()
            ) : (
              '?'
            )}
          </div>
          <div className="text-[12px] text-muted">{currentAccount ? currentAccount.username : '未登录'}</div>
        </div>

        {/* 账号下拉 */}
        <label className="block">
          <span className="label">账号</span>
          <select
            className="input"
            value={currentAccount && currentAccount.accountType === accountType ? currentAccount.id : ''}
            onChange={(e) => void selectAccount(e.target.value)}
          >
            <option value="">{typedAccounts.length === 0 ? '暂无该类型账号' : '未选择账号'}</option>
            {typedAccounts.map((a) => (
              <option key={a.id} value={a.id}>
                {a.username}（{a.accountType === 'msa' ? '正版' : '离线'}）
              </option>
            ))}
          </select>
        </label>

        {/* 版本下拉：仅本机已安装实例 */}
        <label className="block">
          <span className="label">版本</span>
          <select
            className="input"
            value={instanceId ?? ''}
            onChange={(e) => setInstanceId(e.target.value || null)}
            disabled={instances.length === 0}
          >
            {instances.length === 0 ? (
              <option value="">暂无已安装实例</option>
            ) : (
              <>
                <option value="">请选择版本</option>
                {instances.map((i) => (
                  <option key={i.id} value={i.id}>
                    {i.meta.version} · {i.loaderLabel}
                  </option>
                ))}
              </>
            )}
          </select>
        </label>
        {instances.length === 0 ? (
          <button className="text-left text-[11px] text-primary" onClick={() => setPage('download')}>
            本机还没有已安装实例，去下载中心下载版本 →
          </button>
        ) : null}

        {/* 启动大按钮 */}
        {isRunning ? (
          <button className="h-12 w-full rounded-lg bg-subtle text-[14px] font-medium text-muted" disabled>
            运行中…
          </button>
        ) : (
          <button
            className="h-12 w-full rounded-lg bg-primary text-[14px] font-medium text-white transition-colors duration-150 hover:bg-primaryDark"
            onClick={() => void onLaunch()}
          >
            <span className="inline-flex items-center gap-2">
              <IconPlay size={14} />
              启动游戏
            </span>
          </button>
        )}

        {/* 次级按钮 */}
        <div className="grid grid-cols-2 gap-2">
          <button className="btn-ghost justify-center" onClick={() => setPage('versions')}>
            版本选择
          </button>
          <button
            className="btn-ghost justify-center"
            onClick={() => (instance ? openVersionSettings(instance.id) : notify('info', '请先选择版本'))}
            disabled={!instance}
          >
            版本设置
          </button>
        </div>
        {isRunning ? (
          <button className="btn-danger justify-center" onClick={() => void onStop()}>
            <IconStop size={13} />
            停止游戏
          </button>
        ) : null}
      </aside>

      {/* 右栏：信息主区 */}
      <section className="flex min-w-0 flex-1 flex-col gap-4">
        <div className="flex items-center gap-2">
          <span className="text-[13px] font-medium text-text">
            {instance ? instance.meta.name : '未选择版本'}
          </span>
          <span className="text-[11px] text-muted">
            {instance ? `${instance.meta.version} · ${loaderLabel}` : '左侧选择已安装实例后可启动'}
          </span>
          <button
            className="btn-ghost ml-auto"
            onClick={() => void openInstanceDir()}
            disabled={!instance}
            title="打开实例目录"
          >
            <IconFolder size={13} />
            打开目录
          </button>
          <button className="btn-ghost" onClick={() => void refreshRunning()} title="刷新运行状态">
            <IconRefresh size={13} />
            刷新
          </button>
        </div>

        <div className="flex gap-4">
          <InfoCard label="Java" value={javaText} hint={instance?.meta.javaPath ?? '运行时自动检测'} />
          <InfoCard label="内存" value={memoryText} hint="最小 – 最大" />
          <InfoCard label="分辨率" value={windowText} hint="窗口尺寸" />
        </div>

        <div className="card overflow-hidden">
          <div className="flex items-center gap-2 border-b border-line px-4 py-2.5">
            <span className="text-[12px] font-medium text-text">最近启动</span>
            <span className="text-[11px] text-muted">取自本机实例记录</span>
          </div>
          {recent.length === 0 ? (
            <div className="px-4 py-10 text-center text-[12px] text-muted">
              暂无启动记录，启动一次游戏后这里会显示最近的启动时间
            </div>
          ) : (
            recent.map((i) => (
              <div key={i.id} className="row-item">
                <span className="text-[13px] font-medium text-text">{i.meta.name}</span>
                <span className="text-[11px] text-muted">
                  {i.meta.version} · {i.loaderLabel}
                </span>
                <span className="ml-auto text-[11px] text-muted">
                  {(i.meta.lastPlayedAt ?? '').slice(0, 16).replace('T', ' ')}
                </span>
              </div>
            ))
          )}
        </div>
      </section>
    </div>
  )
}
