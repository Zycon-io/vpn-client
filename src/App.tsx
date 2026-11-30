import { useCallback, useEffect, useMemo, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { api } from './api/commands'
import { toAppError } from './api/errors'
import { onSessionExpired } from './api/events'
import type { AppError, DeviceRecord, DeviceStatus, SessionInfo, SettingsView, VpnUser } from './api/types'
import Spinner from './components/Spinner'
import { useTheme } from './hooks/useTheme'
import BlockedPage from './pages/BlockedPage'
import DeviceSetupPage from './pages/DeviceSetupPage'
import LoginPage from './pages/login/LoginPage'
import MainLayout from './pages/MainLayout'
import ServicePage from './pages/ServicePage'
import { SessionContext, type Session } from './session'

type Stage =
  | { kind: 'loading' }
  | { kind: 'offline'; error: AppError }
  | { kind: 'login'; reason: AppError | null }
  | { kind: 'service'; error: AppError; user: VpnUser }
  | { kind: 'device'; status: Exclude<DeviceStatus, { state: 'ready' }>; user: VpnUser }
  | { kind: 'main'; user: VpnUser; device: DeviceRecord }

const OFFLINE = new Set(['network', 'timeout', 'server_error'])
/** Errori del servizio zycon-vpnd: si risolvono installando, aggiornando o rientrando. */
const SERVICE = new Set(['service_unavailable', 'service_permission', 'not_authorized', 'protocol_mismatch'])

/** Avvio: sessione salvata → dispositivo → app. Ogni passo ha la sua schermata. */
export default function App({ initialSettings }: { initialSettings: SettingsView }) {
  const { t } = useTranslation()
  const [settings, setSettings] = useState(initialSettings)
  const [info, setInfo] = useState<SessionInfo | null>(null)
  const [stage, setStage] = useState<Stage>({ kind: 'loading' })
  useTheme(settings.theme)

  const checkDevice = useCallback(async (user: VpnUser) => {
    try {
      const status = await api.deviceStatus()
      if (status.state === 'ready') setStage({ kind: 'main', user, device: status.device })
      else setStage({ kind: 'device', status, user })
    } catch (err) {
      const e = toAppError(err)
      if (e.code === 'session_expired' || e.code === 'not_authenticated') setStage({ kind: 'login', reason: e })
      else setStage({ kind: 'service', error: e, user })
    }
  }, [])

  const restore = useCallback(async () => {
    setStage({ kind: 'loading' })
    try {
      const session = await api.sessionRestore()
      setInfo(session)
      if (session.user) await checkDevice(session.user)
      else setStage({ kind: 'login', reason: null })
    } catch (err) {
      const e = toAppError(err)
      setStage(OFFLINE.has(e.code) ? { kind: 'offline', error: e } : { kind: 'login', reason: e })
    }
  }, [checkDevice])

  useEffect(() => { void restore() }, [restore])
  useEffect(() => onSessionExpired((reason) => setStage({ kind: 'login', reason })), [])

  const logout = useCallback(async (forgetDevice: boolean) => {
    await api.logout(forgetDevice).catch(() => {})
    setStage({ kind: 'login', reason: null })
  }, [])

  const changeServer = useCallback(async (url: string) => {
    const origin = await api.setServer(url)
    setSettings((s) => ({ ...s, server_url: origin }))
    await restore()
  }, [restore])

  const user = 'user' in stage ? stage.user : null
  const session = useMemo<Session | null>(() => (stage.kind === 'main' && info ? {
    user: stage.user, device: stage.device, info, settings,
    updateSettings: (patch) => setSettings((s) => ({ ...s, ...patch })),
    logout, resetDevice: () => user && void checkDevice(user),
  } : null), [stage, info, settings, logout, checkDevice, user])

  switch (stage.kind) {
    case 'loading':
      return <main className="login"><Spinner label={t('auth.restoring')} /></main>
    case 'offline':
      return <BlockedPage title={t('auth.offline_title')} error={stage.error} onRetry={() => void restore()}
        onLogout={() => setStage({ kind: 'login', reason: null })} />
    case 'login':
      return <LoginPage serverUrl={settings.server_url} onServerChange={changeServer} reason={stage.reason}
        keyringProblem={info?.keyring_problem ?? null}
        onDone={(u) => { setInfo((i) => (i ? { ...i, user: u } : i)); void restore() }} />
    case 'service':
      if (SERVICE.has(stage.error.code)) {
        return <ServicePage onReady={() => void checkDevice(stage.user)} onLogout={() => void logout(false)} />
      }
      return <BlockedPage title={t('status.service_unavailable')} error={stage.error}
        onRetry={() => void checkDevice(stage.user)} onLogout={() => void logout(false)} logoutLabel={t('settings.logout')} />
    case 'device':
      return <DeviceSetupPage status={stage.status} onReady={() => void checkDevice(stage.user)} onLogout={() => void logout(false)} />
    case 'main':
      return (
        <SessionContext.Provider value={session}>
          <MainLayout serverUrl={settings.server_url} onServerChange={changeServer} />
        </SessionContext.Provider>
      )
  }
}
