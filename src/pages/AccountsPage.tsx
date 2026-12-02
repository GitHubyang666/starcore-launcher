import { useState } from 'react'
import { api, errText, type AccountStore } from '../lib/api'
import { useLauncher } from '../store/launcherStore'
import ConfirmModal from '../components/ConfirmModal'
import MicrosoftLoginModal from '../components/MicrosoftLoginModal'
import { IconDots, IconPlus } from '../components/icons'

/** 账号管理页（规格 §3.3-E）：初始空白占位，不预填示例账号 */
export default function AccountsPage() {
  const accounts = useLauncher((s) => s.accounts)
  const config = useLauncher((s) => s.config)
  const refreshAccounts = useLauncher((s) => s.refreshAccounts)
  const notify = useLauncher((s) => s.notify)

  /** 未填写「微软 OAuth Client ID」时微软登录入口置灰 */
  const msConfigured = !!(config?.msClientId ?? '').trim()

  const [addOpen, setAddOpen] = useState(false)
  const [username, setUsername] = useState('')
  const [adding, setAdding] = useState(false)
  const [msOpen, setMsOpen] = useState(false)
  const [menu, setMenu] = useState<string | null>(null)
  const [deleteId, setDeleteId] = useState<string | null>(null)
  const [deleting, setDeleting] = useState(false)

  const applyStore = async (store: AccountStore) => {
    await refreshAccounts()
    return store
  }

  const submitOffline = async () => {
    const name = username.trim()
    if (name.length < 2 || name.length > 16) {
      notify('error', '用户名需为 2–16 位字符')
      return
    }
    if (!/^[A-Za-z0-9_]+$/.test(name)) {
      notify('error', '用户名只能包含字母、数字与下划线')
      return
    }
    setAdding(true)
    try {
      await api.addOfflineAccount(name)
      await applyStore(accounts)
      notify('success', `已添加离线账号 ${name}`)
      setAddOpen(false)
      setUsername('')
    } catch (e) {
      notify('error', `添加账号失败：${errText(e)}`)
    } finally {
      setAdding(false)
    }
  }

  const setCurrent = async (id: string) => {
    try {
      await api.setCurrentAccount(id)
      await refreshAccounts()
      notify('success', '已切换当前账号')
    } catch (e) {
      notify('error', `切换失败：${errText(e)}`)
    }
  }

  const confirmDelete = async () => {
    const id = deleteId
    if (!id) return
    setDeleting(true)
    try {
      await api.deleteAccount(id)
      await refreshAccounts()
      notify('success', '账号已删除')
      setDeleteId(null)
    } catch (e) {
      notify('error', `删除失败：${errText(e)}`)
    } finally {
      setDeleting(false)
    }
  }

  const onMicrosoftSuccess = async (store: AccountStore) => {
    await applyStore(store)
    notify('success', '微软账号登录成功')
  }

  const target = accounts.accounts.find((a) => a.id === deleteId) ?? null

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-2">
        <button className="btn-primary" onClick={() => setAddOpen(true)}>
          <IconPlus size={13} />
          添加离线账号
        </button>
        <button
          className="btn-ghost"
          onClick={() => setMsOpen(true)}
          disabled={!msConfigured}
          title={msConfigured ? '' : '未配置微软登录客户端'}
        >
          微软登录
        </button>
        {!msConfigured ? (
          <span className="text-[12px] text-muted">未配置微软登录客户端，请先在设置中填写「微软 OAuth Client ID」</span>
        ) : null}
      </div>

      {accounts.accounts.length === 0 ? (
        <div className="card px-4 py-14 text-center">
          <div className="text-[13px] text-text">暂无账号，点击上方按钮添加</div>
          <div className="mt-1 text-[12px] text-muted">离线账号可直接输入用户名，微软账号走授权登录</div>
        </div>
      ) : (
        <div className="card">
          {accounts.accounts.map((a) => (
            <div key={a.id} className="row-item relative">
              <span className="flex h-8 w-8 shrink-0 items-center justify-center overflow-hidden rounded-full border border-line bg-subtle text-[12px] text-primary">
                {a.avatar ? (
                  <img src={a.avatar} alt="" className="h-full w-full object-cover" />
                ) : (
                  a.username.slice(0, 1).toUpperCase()
                )}
              </span>
              <span className="w-[140px] shrink-0 truncate text-[13px] font-medium text-text">{a.username}</span>
              <span className="w-[260px] shrink-0 truncate font-mono text-[11px] text-muted">{a.uuid}</span>
              <span className={a.accountType === 'msa' ? 'tag-release' : 'tag-old'}>
                {a.accountType === 'msa' ? '微软正版' : '离线'}
              </span>
              {accounts.currentId === a.id ? <span className="text-[11px] text-success">当前使用</span> : null}
              <button
                className="ml-auto rounded-md px-1.5 py-1 text-muted transition-colors duration-150 hover:bg-subtle hover:text-text"
                onClick={() => setMenu(menu === a.id ? null : a.id)}
                aria-label="更多操作"
              >
                <IconDots size={14} />
              </button>
              {menu === a.id ? (
                <>
                  <div className="fixed inset-0 z-10" onClick={() => setMenu(null)} />
                  <div className="absolute right-3 top-10 z-20 w-[132px] rounded-panel border border-line bg-card py-1 shadow-pop">
                    <button
                      className="menu-item"
                      onClick={() => {
                        setMenu(null)
                        void setCurrent(a.id)
                      }}
                    >
                      设为当前使用
                    </button>
                    <button
                      className="menu-item-danger"
                      onClick={() => {
                        setMenu(null)
                        setDeleteId(a.id)
                      }}
                    >
                      删除
                    </button>
                  </div>
                </>
              ) : null}
            </div>
          ))}
        </div>
      )}

      {addOpen ? (
        <div className="fixed inset-0 z-40 flex items-center justify-center bg-black/25 px-6">
          <div className="w-[380px] rounded-panel border border-line bg-card shadow-pop">
            <div className="border-b border-line px-4 py-3 text-[13px] font-semibold text-text">添加离线账号</div>
            <div className="px-4 py-4">
              <span className="label">用户名（2–16 位字母、数字或下划线）</span>
              <input
                className="input"
                value={username}
                autoFocus
                onChange={(e) => setUsername(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === 'Enter') void submitOffline()
                }}
              />
            </div>
            <div className="flex justify-end gap-2 border-t border-line px-4 py-3">
              <button className="btn-ghost" onClick={() => setAddOpen(false)} disabled={adding}>
                取消
              </button>
              <button className="btn-primary" onClick={() => void submitOffline()} disabled={adding}>
                {adding ? '添加中…' : '添加'}
              </button>
            </div>
          </div>
        </div>
      ) : null}

      <MicrosoftLoginModal
        open={msOpen}
        onClose={() => setMsOpen(false)}
        onSuccess={(store) => void onMicrosoftSuccess(store)}
      />

      <ConfirmModal
        open={deleteId !== null}
        title="确认操作"
        message={`删除账号「${target?.username ?? ''}」吗？删除后需重新登录。`}
        confirmText="删除"
        pending={deleting}
        onCancel={() => setDeleteId(null)}
        onConfirm={() => void confirmDelete()}
      />
    </div>
  )
}
