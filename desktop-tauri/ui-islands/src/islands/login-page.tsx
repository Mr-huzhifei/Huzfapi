/**
 * Huzfapi · 登录 / 首次注册页（ui/login.html）—— React 岛。
 *
 * 视觉与交互 1:1 对齐 Huzfvpn 登录页（frontend/src/pages/login/LoginPage.tsx +
 * LoginPage.css）：整页 .login-app 浅/深色变量、波浪 + 点阵背景、网格层、双光晕、
 * 设置浮层（主题切换 / 语言选择）、玻璃卡片、带图标的输入框与主按钮。样式本体留在
 * login.html 的 <style> 里（页面级布局 + 浮层），这里只输出对应 DOM 结构。
 *
 * 登录逻辑仍归页面底部那段内联脚本：它按 id 直接读写
 * #username / #password / #submit / #error / #mode-tip，并把 submit 处理器挂在
 * #form 上。所以本文件拆成若干互不干扰的小组件——LoginPage 本身不持 state、不重渲染，
 * 主题/语言在 SettingsMenu 内、密码显隐在 PasswordField 内、机器人校验在
 * CaptchaControl 内各自更新；脚本对这些节点的命令式改动才不会被 React 覆盖回去。
 * 动这个文件之前请先读那段脚本，它是这一页真正的行为来源。
 *
 * 首次提交必须同步（flushSync）：脚本是紧随本岛之后的经典脚本，求值时就要拿到
 * 这些节点（`widget.addEventListener` 拿到 null 会直接抛错，整段脚本作废、点登录
 * 毫无反应）；而 createRoot().render() 默认交给调度器异步提交，同步脚本会跑在提交
 * 之前、拿到空 DOM。代价是本页的 `<script src="islands/login.js">` 必须排在
 * #login-app 之后，且不能加 defer/async —— 加了顺序就散了。
 *
 * 这个岛**不在主面板的 island 注册表里**：它单独构建成 ui/islands/login.js
 * （入口 src/login-entry.tsx，见 vite.login.config.ts），否则登录页为了显示
 * 一张卡片也要下载整份 2.3 MB 的 islands/ui.js。
 */

import * as React from 'react'
import { flushSync } from 'react-dom'
import { createRoot } from 'react-dom/client'
import { TurnstileWidget } from '../../../ui-shared/turnstile-widget'
import type { PanelCaptchaStatus } from '../../../ui-shared/panel-captcha'
import { t } from '../i18n'
import { ConnectionBanner } from '../connection-banner'
import { target } from './desktop-connection'
import { RemoteLoginPage } from './remote-login-page'

/** 挂载点 id：login.html 里唯一的岛容器 */
const HOST_ID = 'login-app'
/** 与主面板共用的主题持久化键（三态：light / dark / system） */
const THEME_STORAGE_KEY = 'workbuddy-desktop-theme'
/** 极致深色（ultra）只在登录页本地生效，单独存键，免得污染主面板识别的三态主题值 */
const THEME_ULTRA_STORAGE_KEY = 'workbuddy-desktop-theme-ultra'
const LOCALE_STORAGE_KEY = 'workbuddy-desktop-locale'

type ThemeMode = 'light' | 'dark' | 'system'
type CaptchaState = 'idle' | 'verifying' | 'verified' | 'error'
type CaptchaConfig = PanelCaptchaStatus & { gatewayBase?: string }
type CaptchaElement = HTMLElement & {
  state?: CaptchaState
  config?: CaptchaConfig
  start?(): Promise<void>
  acceptToken?(token: string | null): void
  setState?(state: string): void
}
type ThemeBridge = {
  platform?: string
  setWindowTheme?(theme: string | null): unknown
  windowReady?(): Promise<unknown>
}

function themeBridge(): ThemeBridge | undefined {
  return (window as unknown as { workbuddyDesktop?: ThemeBridge }).workbuddyDesktop
}

function readThemeMode(): ThemeMode {
  // 与 Huzfvpn useTheme 一致：未保存过偏好时跟随系统；主面板同样默认 system。
  const fallback: ThemeMode = 'system'
  try {
    const saved = localStorage.getItem(THEME_STORAGE_KEY)
    if (saved === 'light' || saved === 'dark' || saved === 'system') return saved
  } catch { /* 存储不可用时回落系统主题 */ }
  return fallback
}

function systemPrefersDark(): boolean {
  try {
    return window.matchMedia('(prefers-color-scheme: dark)').matches
  } catch {
    return false
  }
}

function resolveDark(mode: ThemeMode, systemDark: boolean): boolean {
  return mode === 'system' ? systemDark : mode === 'dark'
}

function readThemeUltra(): boolean {
  try {
    return localStorage.getItem(THEME_ULTRA_STORAGE_KEY) === '1'
  } catch { return false }
}

/** 与 Huzfvpn useTheme.nextTheme 一致：浅色 → 深色 → 极致深色 → 跟随系统 → 浅色 */
function nextTheme(mode: ThemeMode, isUltra: boolean): { mode: ThemeMode; ultra: boolean } {
  if (mode === 'light') return { mode: 'dark', ultra: false }
  if (mode === 'dark') {
    return isUltra ? { mode: 'system', ultra: false } : { mode: 'dark', ultra: true }
  }
  return { mode: 'light', ultra: false }
}

/** 应用主题到 DOM、主面板共享存储与桌面标题栏，行为与 app.js 的 applyTheme 对齐。 */
function applyLoginTheme(mode: ThemeMode, isDark: boolean, isUltra: boolean): void {
  const page = document.querySelector<HTMLElement>('.login-app')
  if (page) {
    page.classList.toggle('is-dark', isDark)
    page.classList.toggle('is-ultra', isUltra && isDark)
  }
  document.documentElement.dataset.theme = mode
  document.documentElement.style.colorScheme = isDark ? 'dark' : 'light'
  try {
    localStorage.setItem(THEME_STORAGE_KEY, mode)
    localStorage.setItem(THEME_ULTRA_STORAGE_KEY, isUltra && isDark ? '1' : '0')
  } catch { /* 隐私模式：仅本次生效 */ }
  try {
    themeBridge()?.setWindowTheme?.(mode === 'system' ? null : mode)
  } catch { /* 非桌面环境忽略 */ }
  try {
    const shell = (window as unknown as { wbShell?: { theme?(value: string): void } }).wbShell
    shell?.theme?.(mode)
  } catch { /* 主面板尚未加载时忽略 */ }
  try {
    window.dispatchEvent(new CustomEvent('wb:theme', { detail: mode }))
  } catch { /* 老浏览器没有 CustomEvent 构造器 */ }
}

/* ─── 图标（与 Huzfvpn 的 antd 线性图标同尺寸同气质）──────────────── */

function UserIcon() {
  return <svg width='14' height='14' viewBox='0 0 24 24' fill='none' stroke='currentColor' strokeWidth='1.8' strokeLinecap='round' strokeLinejoin='round' aria-hidden='true'>
    <circle cx='12' cy='8' r='4' />
    <path d='M4 20c0-4 3.6-6.5 8-6.5s8 2.5 8 6.5' />
  </svg>
}

function LockIcon() {
  return <svg width='14' height='14' viewBox='0 0 24 24' fill='none' stroke='currentColor' strokeWidth='1.8' strokeLinecap='round' strokeLinejoin='round' aria-hidden='true'>
    <rect x='5' y='10.5' width='14' height='10' rx='2' />
    <path d='M8 10.5V7.5a4 4 0 0 1 8 0v3' />
  </svg>
}

function EyeIcon() {
  return <svg width='14' height='14' viewBox='0 0 24 24' fill='none' stroke='currentColor' strokeWidth='1.8' strokeLinecap='round' strokeLinejoin='round' aria-hidden='true'>
    <path d='M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8Z' />
    <circle cx='12' cy='12' r='3' />
  </svg>
}

function EyeOffIcon() {
  return <svg width='14' height='14' viewBox='0 0 24 24' fill='none' stroke='currentColor' strokeWidth='1.8' strokeLinecap='round' strokeLinejoin='round' aria-hidden='true'>
    <path d='M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.16 3.19m-6.72-1.07a3 3 0 1 1-4.24-4.24' />
    <path d='m1 1 22 22' />
  </svg>
}

function SettingIcon() {
  return <svg width='16' height='16' viewBox='0 0 24 24' fill='currentColor' aria-hidden='true'>
    <path d='m20.1 12.9-.1-.9.1-.9 2-1.5-2-3.5-2.3 1a7.6 7.6 0 0 0-1.6-.9L15.9 3h-4l-.3 2.5c-.6.2-1.1.5-1.6.9l-2.3-1-2 3.5 2 1.5-.1.9.1.9-2 1.5 2 3.5 2.3-1c.5.4 1 .7 1.6.9l.3 2.5h4l.3-2.5c.6-.2 1.1-.5 1.6-.9l2.3 1 2-3.5-2-1.5ZM13.9 15a3 3 0 1 1 0-6 3 3 0 0 1 0 6Z' />
  </svg>
}

function SunIcon() {
  return <svg width='14' height='14' viewBox='0 0 24 24' fill='none' stroke='currentColor' strokeWidth='1.8' strokeLinecap='round' strokeLinejoin='round' aria-hidden='true'>
    <circle cx='12' cy='12' r='4' />
    <path d='M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41' />
  </svg>
}

function MoonIcon() {
  return <svg width='14' height='14' viewBox='0 0 24 24' fill='none' stroke='currentColor' strokeWidth='1.8' strokeLinecap='round' strokeLinejoin='round' aria-hidden='true'>
    <path d='M20.5 14.5A8.5 8.5 0 0 1 9.5 3.5 8.5 8.5 0 1 0 20.5 14.5Z' />
  </svg>
}

function MoonFilledIcon() {
  return <svg width='14' height='14' viewBox='0 0 24 24' fill='currentColor' aria-hidden='true'>
    <path d='M20.5 14.5A8.5 8.5 0 0 1 9.5 3.5 8.5 8.5 0 1 0 20.5 14.5Z' />
  </svg>
}

function DesktopIcon() {
  return <svg width='14' height='14' viewBox='0 0 24 24' fill='none' stroke='currentColor' strokeWidth='1.8' strokeLinecap='round' strokeLinejoin='round' aria-hidden='true'>
    <rect x='3' y='4.5' width='18' height='12' rx='2' />
    <path d='M8 20h8M12 16.5V20' />
  </svg>
}

function CheckIcon() {
  return <svg width='13' height='13' viewBox='0 0 24 24' fill='none' stroke='currentColor' strokeWidth='2.2' strokeLinecap='round' strokeLinejoin='round' aria-hidden='true'>
    <path d='m5 12.5 4.5 4.5L19 7.5' />
  </svg>
}

/* ─── 设置浮层：主题循环 + 界面语言 ──────────────────────────────── */

const LANGUAGE_OPTIONS: ReadonlyArray<{ code: string; label: string; flag: string }> = [
  { code: 'zh-Hans', label: '简体中文', flag: '🇨🇳' },
  { code: 'zh-Hant', label: '繁體中文', flag: '🇹🇼' },
  { code: 'en', label: 'English', flag: '🇺🇸' },
  { code: 'ja', label: '日本語', flag: '🇯🇵' },
  { code: 'ko', label: '한국어', flag: '🇰🇷' },
  { code: 'pt-BR', label: 'Português (Brasil)', flag: '🇧🇷' },
]

function currentLocaleCode(): string {
  let value = ''
  try {
    value = window.wbI18n?.locale?.() || ''
  } catch { /* i18n 尚未就位 */ }
  if (!value) value = document.documentElement.lang || 'zh-Hans'
  if (LANGUAGE_OPTIONS.some(option => option.code === value)) return value
  const lowered = value.toLowerCase()
  if (lowered.startsWith('zh')) {
    return lowered.includes('hant') || /-(tw|hk|mo)$/.test(lowered) ? 'zh-Hant' : 'zh-Hans'
  }
  if (lowered.startsWith('ja')) return 'ja'
  if (lowered.startsWith('ko')) return 'ko'
  if (lowered.startsWith('pt')) return 'pt-BR'
  return 'zh-Hans'
}

function changeLanguage(next: string): void {
  const api = window.wbI18n
  if (api && typeof api.setLocale === 'function') {
    api.setLocale(next)
    return
  }
  try {
    localStorage.setItem(LOCALE_STORAGE_KEY, next)
  } catch { /* 存储不可用 */ }
  window.location.reload()
}

function themeModeLabel(mode: ThemeMode, isUltra: boolean): string {
  if (mode === 'system') return t('跟随系统')
  if (mode === 'light') return t('浅色')
  return isUltra ? t('极致深色') : t('深色')
}

function SettingsMenu() {
  const [open, setOpen] = React.useState(false)
  const [mode, setMode] = React.useState<ThemeMode>(readThemeMode)
  const [ultra, setUltra] = React.useState<boolean>(readThemeUltra)
  const [systemDark, setSystemDark] = React.useState(systemPrefersDark)
  const rootRef = React.useRef<HTMLDivElement | null>(null)
  const buttonRef = React.useRef<HTMLButtonElement | null>(null)
  const isDark = resolveDark(mode, systemDark)
  const isUltra = ultra && isDark
  const locale = currentLocaleCode()

  React.useEffect(() => {
    applyLoginTheme(mode, isDark, isUltra)
  }, [mode, isDark, isUltra])

  React.useEffect(() => {
    if (typeof window.matchMedia !== 'function') return
    let media: MediaQueryList
    try {
      media = window.matchMedia('(prefers-color-scheme: dark)')
    } catch {
      return
    }
    const onChange = () => setSystemDark(media.matches)
    if (typeof media.addEventListener === 'function') {
      media.addEventListener('change', onChange)
      return () => media.removeEventListener('change', onChange)
    }
    return undefined
  }, [])

  React.useEffect(() => {
    if (!open) return
    const onPointerDown = (event: MouseEvent) => {
      if (rootRef.current && !rootRef.current.contains(event.target as Node)) setOpen(false)
    }
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        setOpen(false)
        buttonRef.current?.focus()
      }
    }
    document.addEventListener('mousedown', onPointerDown)
    document.addEventListener('keydown', onKeyDown)
    return () => {
      document.removeEventListener('mousedown', onPointerDown)
      document.removeEventListener('keydown', onKeyDown)
    }
  }, [open])

  const cycleTheme = () => {
    const next = nextTheme(mode, isUltra)
    setMode(next.mode)
    setUltra(next.ultra)
  }

  const themeLabel = themeModeLabel(mode, isUltra)
  // 与 Huzfvpn 相同：跟随系统 → 桌面图标；浅色 → 太阳；深色 → 空心月；极致深色 → 实心月
  const themeIcon = mode === 'system'
    ? <DesktopIcon />
    : !isDark
      ? <SunIcon />
      : !isUltra ? <MoonIcon /> : <MoonFilledIcon />

  return (
    <div className='fx-setting-section' ref={rootRef}>
      <button
        ref={buttonRef}
        type='button'
        className='fx-setting-btn'
        aria-label={t('设置')}
        title={t('设置')}
        aria-haspopup='dialog'
        aria-expanded={open}
        aria-controls='login-settings-panel'
        onClick={() => setOpen(value => !value)}
      >
        <SettingIcon />
      </button>
      {open && (
        <div id='login-settings-panel' className='fx-popover' role='dialog' aria-label={t('设置')}>
          <div className='fx-popover-title'>{t('设置')}</div>
          <div className='fx-settings-content'>
            <button
              id='login-theme-cycle'
              type='button'
              className='fx-theme-action'
              title={`${t('主题')}: ${themeLabel}`}
              aria-label={`${t('主题')}: ${themeLabel}`}
              onClick={cycleTheme}
            >
              {themeIcon}
              <span>{t('主题')}</span>
              <span className='fx-theme-value'>{themeLabel}</span>
            </button>
            <label className='fx-language-label' htmlFor='login-language-select'>{t('语言')}</label>
            <div className='fx-select-wrap'>
              <select
                id='login-language-select'
                className='fx-language-select'
                value={locale}
                aria-label={t('语言')}
                onChange={event => changeLanguage(event.target.value)}
              >
                {LANGUAGE_OPTIONS.map(option => (
                  <option key={option.code} value={option.code}>
                    {option.flag} {option.label}
                  </option>
                ))}
              </select>
            </div>
          </div>
        </div>
      )}
    </div>
  )
}

/* ─── 机器人校验 ─────────────────────────────────────────────────── */

/**
 * 机器人校验组件：`<panel-captcha>` 由 ui/panel-captcha.js 定义（协议见
 * server::altcha，文件头注释解释了为什么不用官方 altcha widget —— 它在
 * http://<内网IP> 这类非安全上下文里没有 crypto.subtle，会一直卡在「验证中…」）。
 *
 * 用 createElement 而不是 JSX 标签：TS 的 IntrinsicElements 里没有这个标签，而为一个
 * 自家自定义元素去扩全局 JSX 命名空间会波及其他岛。元素接收登录脚本下发的校验配置；
 * Turnstile 在网关域名下的隔离页面运行。外观改成 Huzfvpn 输入框同款描边按钮。
 */
function CaptchaControl() {
  const [state, setState] = React.useState<CaptchaState>('idle')
  const [config, setConfig] = React.useState<CaptchaConfig | null>(null)
  const [resetKey, setResetKey] = React.useState(0)
  const ref = React.useRef<CaptchaElement | null>(null)
  React.useEffect(() => {
    const element = ref.current
    if (!element) return
    const sync = () => setState((element.getAttribute('state') as CaptchaState) || 'idle')
    const configure = () => setConfig(element.config || null)
    const reset = () => setResetKey(value => value + 1)
    const observer = new MutationObserver(sync)
    observer.observe(element, { attributes: true, attributeFilter: ['state'] })
    element.addEventListener('configuration', configure)
    element.addEventListener('reset', reset)
    sync()
    configure()
    return () => {
      observer.disconnect()
      element.removeEventListener('configuration', configure)
      element.removeEventListener('reset', reset)
    }
  }, [])

  const label = state === 'verifying'
    ? t('验证中…')
    : state === 'verified'
      ? t('验证成功')
      : state === 'error'
        ? t('验证失败，请重试')
        : t('我不是机器人')

  return React.createElement('panel-captcha', { id: 'captcha', ref },
    config?.captchaProvider === 'turnstile' && config.captchaEnabled !== false
      ? <div className='fx-turnstile'>
          <TurnstileWidget
            url={`${config.gatewayBase || ''}/api/panel/turnstile`}
            t={t}
            resetKey={resetKey}
            onToken={token => ref.current?.acceptToken?.(token)}
            onState={value => ref.current?.setState?.(value)}
          />
        </div>
      : <button
          type='button'
          className={`fx-captcha fx-captcha-${state}`}
          onClick={() => { void ref.current?.start?.() }}
        >
          {state === 'verifying'
            ? <span className='fx-captcha-spinner' aria-hidden='true' />
            : state === 'verified'
              ? <CheckIcon />
              : state === 'error'
                ? <span className='fx-captcha-error-mark' aria-hidden='true'>!</span>
                : <span className='fx-captcha-dot' aria-hidden='true' />}
          <span aria-live='polite'>{label}</span>
        </button>,
  )
}

/* ─── 品牌、表单与第三方登录 ─────────────────────────────────────── */

/**
 * 登录页品牌固定为 Huzf Console（与 Huzfvpn 登录页一致），不跟随面板品牌设置。
 * 「Console」随界面语言本地化（简体中文即 Huzf 控制台），与 Huzfvpn 一致。
 */
function LoginBrand() {
  const consoleLabel = t('控制台')
  React.useEffect(() => {
    document.querySelector('title')?.removeAttribute('data-i18n')
    document.title = t('Huzf 控制台 · 登录')
  }, [])
  return <div className='fx-brand'>
    <div className='fx-brand-mark'>
      <img className='fx-app-logo' src='assets/huzf-login-logo.png' width={52} height={52} alt={`Huzf ${consoleLabel}`} />
    </div>
    <div className='fx-brand-titles'>
      <h1>Huzf <span className='fx-accent'>{consoleLabel}</span></h1>
      <p>{t('节点与流量控制面板')}</p>
    </div>
  </div>
}

function PasswordField() {
  const [visible, setVisible] = React.useState(false)
  return (
    <>
      <label htmlFor='password' className='fx-form-label'>{t('密码')}</label>
      <div className='fx-input-affix'>
        <span className='fx-input-prefix' aria-hidden='true'><LockIcon /></span>
        <input
          id='password'
          name='password'
          className='fx-input'
          type={visible ? 'text' : 'password'}
          autoComplete='current-password'
          autoCapitalize='off'
          spellCheck={false}
          placeholder={t('密码')}
        />
        <button
          type='button'
          className='fx-input-suffix'
          aria-label={visible ? t('隐藏密码') : t('显示密码')}
          aria-pressed={visible}
          title={visible ? t('隐藏密码') : t('显示密码')}
          onClick={() => setVisible(value => !value)}
        >
          {visible ? <EyeIcon /> : <EyeOffIcon />}
        </button>
      </div>
    </>
  )
}

function GoogleIcon() {
  return <svg width='16' height='16' viewBox='0 0 24 24' aria-hidden='true'>
    <path fill='#4285F4' d='M23.745 12.27c0-.7-.06-1.4-.19-2.07H12v4.51h6.6c-.29 1.52-1.14 2.82-2.4 3.68v3.05h3.88c2.27-2.09 3.665-5.17 3.665-9.17Z'/>
    <path fill='#34A853' d='M12 24c3.24 0 5.95-1.08 7.93-2.91l-3.88-3.05c-1.08.72-2.45 1.16-4.05 1.16-3.12 0-5.77-2.11-6.72-4.96H1.29v3.14C3.26 21.3 7.31 24 12 24Z'/>
    <path fill='#FBBC05' d='M5.28 14.24c-.24-.72-.38-1.49-.38-2.24s.14-1.52.38-2.24V6.62H1.29C.47 8.24 0 10.06 0 12s.47 3.76 1.29 5.38l3.99-3.14Z'/>
    <path fill='#EA4335' d='M12 4.75c1.77 0 3.35.61 4.6 1.8l3.42-3.42C17.95 1.19 15.24 0 12 0 7.31 0 3.26 2.7 1.29 6.62l3.99 3.14c.95-2.85 3.6-4.96 6.72-4.96Z'/>
  </svg>
}

function GithubIcon() {
  return <svg width='16' height='16' viewBox='0 0 24 24' fill='currentColor' aria-hidden='true'>
    <path d='M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12'/>
  </svg>
}

function OidcIcon() {
  return <svg width='16' height='16' viewBox='0 0 24 24' fill='none' stroke='currentColor' strokeWidth='2' strokeLinecap='round' strokeLinejoin='round' aria-hidden='true'>
    <path stroke='#F7931E' d='M12 3v17' />
    <path d='M8.5 8.2a6.5 6.5 0 1 0 7 0' />
    <path d='M15.5 8.2V4.5' />
    <path d='M15.5 8.2h3.5' />
  </svg>
}

export function LoginPage() {
  const initialDark = resolveDark(readThemeMode(), systemPrefersDark())
  const pageClass = initialDark ? 'login-app is-dark' : 'login-app'
  return (
    <div className={pageClass}>
      <div className='login-content'>
        <div className='fx-login-wrap'>
          <div className='fx-grid-layer' aria-hidden='true' />
          <div className='fx-glow fx-glow-1' aria-hidden='true' />
          <div className='fx-glow fx-glow-2' aria-hidden='true' />

          <SettingsMenu />

          <div id='login' className='fx-login-card'>
            <LoginBrand />
            <div className='fx-divider' aria-hidden='true' />
            <div id='mode-tip' className='fx-mode-tip' aria-live='polite' />

            <form id='form' className='login-form' method='post' autoComplete='on'>
              <div className='fx-form-item'>
                <label htmlFor='username' className='fx-form-label'>{t('用户名')}</label>
                <div className='fx-input-affix'>
                  <span className='fx-input-prefix' aria-hidden='true'><UserIcon /></span>
                  <input
                    id='username'
                    name='username'
                    className='fx-input'
                    autoComplete='username'
                    autoCapitalize='off'
                    spellCheck={false}
                    placeholder={t('用户名')}
                    autoFocus
                  />
                </div>
              </div>

              <div className='fx-form-item'>
                <PasswordField />
              </div>

              {/* 领题求解放后台跑 → 绿勾已验证（组件见 ui/panel-captcha.js） */}
              <CaptchaControl />

              <div id='error' className='fx-login-alert' role='alert' />

              <div className='submit-row'>
                <button id='submit' type='submit' className='fx-login-btn'>{t('登录')}</button>
              </div>
            </form>

            <div id='oauth-section' style={{ display: 'none' }} className='fx-oauth-section'>
              <div className='fx-oauth-divider'>
                <span>{t('或使用第三方账号登录')}</span>
              </div>
              <div className='fx-oauth-buttons'>
                <button id='oauth-google' type='button' className='fx-oauth-btn' style={{ display: 'none' }}>
                  <GoogleIcon />
                  <span>{t('使用 Google 账号登录')}</span>
                </button>
                <button id='oauth-github' type='button' className='fx-oauth-btn' style={{ display: 'none' }}>
                  <GithubIcon />
                  <span>{t('使用 GitHub 账号登录')}</span>
                </button>
                <button id='oauth-oidc' type='button' className='fx-oauth-btn' style={{ display: 'none' }}>
                  <OidcIcon />
                  <span id='oauth-oidc-label'>{t('使用 OIDC 账号登录')}</span>
                </button>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  )
}

function notifyWindowReady(): void {
  const api = themeBridge()
  if (!api?.windowReady) return
  let sent = false
  const send = () => {
    if (sent) return
    sent = true
    void api.windowReady?.()?.catch?.(() => {})
  }
  window.setTimeout(send, 60)
  if (typeof window.requestAnimationFrame === 'function') {
    window.requestAnimationFrame(() => window.setTimeout(send, 0))
  }
}

/**
 * 挂载。本文件由独立的 login.js 引入，正常只在登录页执行；保留 #login-app
 * 存在性判断是为了防止将来有人把 login.js 误引到其它页面 —— 那种情况下
 * 静默跳过即可，不该报错。
 */
function mount(): void {
  const host = document.getElementById(HOST_ID)
  if (!host) return
  const remoteTarget = target()
  // 同步提交，理由见文件头
  flushSync(() => {
    createRoot(host).render(
      <>
        <ConnectionBanner />
        {remoteTarget
          ? <RemoteLoginPage entry={remoteTarget} brand={<div className='mb-[26px]'><LoginBrand /></div>} />
          : <LoginPage />}
      </>,
    )
  })
  notifyWindowReady()
}

mount()
