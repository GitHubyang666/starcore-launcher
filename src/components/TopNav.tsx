import { useLauncher, type Page } from '../store/launcherStore'
import { IconStar } from './icons'

interface NavItem {
  key: Page
  label: string
}

/** 一级导航条目（规格 §3.1）：横向一行排列，当前项主色文字 + 浅青灰底圆角 */
const navItems: NavItem[] = [
  { key: 'home', label: '首页' },
  { key: 'versions', label: '版本管理' },
  { key: 'resources', label: '模组/光影/资源包' },
  { key: 'download', label: '下载中心' },
  { key: 'accounts', label: '账号管理' },
  { key: 'settings', label: '设置' },
  { key: 'about', label: '关于' },
]

/** 顶部横向导航栏（规格 §3.2）：高 56px、白底 + 底部 1px #E8E8E8 描边 */
export default function TopNav() {
  const page = useLauncher((s) => s.page)
  const setPage = useLauncher((s) => s.setPage)

  return (
    <header className="flex h-14 shrink-0 items-center border-b border-line bg-card px-6">
      <div className="flex items-center gap-2">
        <span className="text-primary">
          <IconStar size={18} />
        </span>
        <span className="text-[14px] font-semibold text-text">StarCore</span>
      </div>

      <nav className="ml-auto flex items-center gap-1">
        {navItems.map((item) => {
          const active = page === item.key
          return (
            <button
              key={item.key}
              onClick={() => setPage(item.key)}
              className={`nav-item ${active ? 'nav-item-active' : ''}`}
              aria-current={active ? 'page' : undefined}
            >
              {item.label}
            </button>
          )
        })}
      </nav>
    </header>
  )
}
