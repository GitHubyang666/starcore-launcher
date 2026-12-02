import { useEffect } from 'react'
import TopNav from './components/TopNav'
import LogPanel from './components/LogPanel'
import VersionSettingsModal from './components/VersionSettingsModal'
import HomePage from './pages/HomePage'
import VersionsPage from './pages/VersionsPage'
import ResourcePage from './pages/ResourcePage'
import DownloadPage from './pages/DownloadPage'
import AccountsPage from './pages/AccountsPage'
import SettingsPage from './pages/SettingsPage'
import AboutPage from './pages/AboutPage'
import { useLauncher, type Page } from './store/launcherStore'

const titles: Record<Page, string> = {
  home: '首页',
  versions: '版本管理',
  resources: '模组 / 光影 / 资源包',
  download: '下载中心',
  accounts: '账号管理',
  settings: '设置',
  about: '关于',
}

/**
 * 全局骨架（规格 §3.2）：顶部横向导航栏 + 下方主内容区。
 * 内容区统一内边距 24px，卡片之间纵向间距 16px（各页面 space-y-4 承载）。
 */
export default function App() {
  const page = useLauncher((s) => s.page)
  const init = useLauncher((s) => s.init)
  const notices = useLauncher((s) => s.notices)
  const dismiss = useLauncher((s) => s.dismiss)
  const versionSettingsId = useLauncher((s) => s.versionSettingsId)
  const openVersionSettings = useLauncher((s) => s.openVersionSettings)

  useEffect(() => {
    void init()
  }, [init])

  return (
    <div className="flex h-full flex-col overflow-hidden bg-bg text-text">
      <TopNav />

      <main className="flex min-h-0 min-w-0 flex-1 flex-col">
        <div className="min-h-0 flex-1 overflow-y-auto px-6 pb-6 pt-6">
          <header className="mb-4 flex items-center justify-between">
            <h1 className="page-title">{titles[page]}</h1>
            <span className="text-[11px] text-muted">StarCore · 星核启动器</span>
          </header>

          {page === 'home' && <HomePage />}
          {page === 'versions' && <VersionsPage />}
          {page === 'resources' && <ResourcePage />}
          {page === 'download' && <DownloadPage />}
          {page === 'accounts' && <AccountsPage />}
          {page === 'settings' && <SettingsPage />}
          {page === 'about' && <AboutPage />}
        </div>

        <LogPanel />
      </main>

      <VersionSettingsModal instanceId={versionSettingsId} onClose={() => openVersionSettings(null)} />

      <div className="pointer-events-none fixed bottom-4 right-4 z-50 flex w-[320px] flex-col gap-2">
        {notices.map((n) => (
          <button
            key={n.id}
            onClick={() => dismiss(n.id)}
            className={`pointer-events-auto rounded-card border px-3 py-2 text-left text-[13px] shadow-card ${
              n.type === 'error'
                ? 'border-danger/40 bg-card text-danger'
                : n.type === 'success'
                  ? 'border-success/40 bg-card text-success'
                  : 'border-line bg-card text-text'
            }`}
          >
            {n.text}
          </button>
        ))}
      </div>
    </div>
  )
}
