import { useEffect, useState } from 'react'
import { api, errText } from '../lib/api'
import { IconStar } from '../components/icons'

const VERSION = '1.0.0'

/** 关于页（规格 §3.3-G） */
export default function AboutPage() {
  const [dataDir, setDataDir] = useState('')
  const [error, setError] = useState('')

  useEffect(() => {
    void (async () => {
      try {
        setDataDir(await api.getDataDir())
      } catch (e) {
        setError(errText(e))
      }
    })()
  }, [])

  const open = async (url: string) => {
    try {
      await api.openUrl(url)
    } catch (e) {
      setError(errText(e))
    }
  }

  return (
    <div className="space-y-4">
      <section className="card flex flex-col items-center px-6 py-10 text-center">
        <span className="text-primary">
          <IconStar size={44} />
        </span>
        <div className="mt-3 text-[16px] font-semibold text-text">StarCore 星核启动器</div>
        <div className="mt-1 text-[12px] text-muted">v{VERSION}</div>
        <p className="mt-3 max-w-[420px] text-[12px] leading-relaxed text-muted">
          一款自研的 Minecraft Java 版启动器，支持版本隔离、模组/光影管理与一键启动。
        </p>
      </section>

      <section className="card">
        <div className="flex items-center gap-4 border-b border-line px-4 py-3">
          <span className="w-[96px] shrink-0 text-[13px] text-text">数据目录</span>
          <span className="min-w-0 flex-1 truncate font-mono text-[11px] text-muted">{dataDir || '—'}</span>
          <button className="btn-ghost" onClick={() => dataDir && void api.openPath(dataDir)} disabled={!dataDir}>
            打开
          </button>
        </div>
        <div className="flex items-center gap-4 border-b border-line px-4 py-3">
          <span className="w-[96px] shrink-0 text-[13px] text-text">技术栈</span>
          <span className="min-w-0 flex-1 text-[12px] text-muted">
            Tauri 2 · Rust · React 18 · TypeScript · Vite · TailwindCSS
          </span>
        </div>
        <div className="flex items-center gap-4 border-b border-line px-4 py-3">
          <span className="w-[96px] shrink-0 text-[13px] text-text">开源声明</span>
          <span className="min-w-0 flex-1 text-[12px] text-muted">
            界面与业务逻辑自研；游戏版本清单、资源文件来自 Mojang 官方公开接口。
          </span>
          <button className="btn-link" onClick={() => void open('https://www.minecraft.net/')}>
            访问
          </button>
        </div>
        <div className="flex items-center gap-4 border-b border-line px-4 py-3">
          <span className="w-[96px] shrink-0 text-[13px] text-text">反馈渠道</span>
          <span className="min-w-0 flex-1 text-[12px] text-muted">使用中遇到问题，可在项目仓库提交 Issue。</span>
          <button className="btn-link" onClick={() => void open('https://github.com/')}>
            仓库
          </button>
        </div>
        <div className="flex items-center gap-4 px-4 py-3">
          <span className="w-[96px] shrink-0 text-[13px] text-text">第三方许可</span>
          <span className="min-w-0 flex-1 text-[12px] text-muted">
            Temurin JDK（GPLv2 + Classpath Exception）、Modrinth 公开 API、Fabric Loader（Apache-2.0）。
          </span>
        </div>
      </section>

      {error ? <div className="text-[12px] text-danger">{error}</div> : null}
      <div className="text-center text-[11px] text-muted">StarCore Launcher · 仅用于个人游戏管理</div>
    </div>
  )
}
