import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { HashRouter, NavLink, Route, Routes } from 'react-router-dom'
import { onVpnError } from '../api/events'
import type { AppError } from '../api/types'
import ErrorNotice from '../components/ErrorNotice'
import ServiceBanner from '../components/ServiceBanner'
import StatusBar from '../components/StatusBar'
import { useVpnState } from '../hooks/useVpnState'
import ConnectionsPage from './ConnectionsPage'
import DevicesPage from './DevicesPage'
import ProjectsPage from './ProjectsPage'
import SettingsPage from './settings/SettingsPage'

interface Props {
  serverUrl: string
  onServerChange: (url: string) => Promise<void>
}

/** Navigazione, pagine e barra di stato della VPN. */
export default function MainLayout({ serverUrl, onServerChange }: Props) {
  const { t } = useTranslation()
  const vpn = useVpnState()
  const [trayError, setTrayError] = useState<AppError | null>(null)
  useEffect(() => onVpnError(setTrayError), [])
  return (
    <HashRouter>
      <a className="skip-link" href="#main-content">{t('nav.skip')}</a>
      <header className="topbar">
        <span className="logo small" aria-hidden="true">Zycon VPN</span>
        <nav aria-label={t('nav.label')}>
          <NavLink to="/" end>{t('nav.projects')}</NavLink>
          <NavLink to="/devices">{t('nav.devices')}</NavLink>
          <NavLink to="/settings">{t('nav.settings')}</NavLink>
        </nav>
      </header>
      <main id="main-content" className="content" tabIndex={-1}>
        {trayError && (
          <ErrorNotice error={trayError}>
            <button type="button" className="btn btn-outline" onClick={() => setTrayError(null)}>{t('common.close')}</button>
          </ErrorNotice>
        )}
        {vpn.phase === 'service_unavailable' && vpn.error && <ErrorNotice error={vpn.error} />}
        <ServiceBanner phase={vpn.phase} />
        <Routes>
          <Route path="/" element={<ProjectsPage />} />
          <Route path="/projects/:projectId" element={<ConnectionsPage vpn={vpn} />} />
          <Route path="/devices" element={<DevicesPage />} />
          <Route path="/settings" element={<SettingsPage serverUrl={serverUrl} onServerChange={onServerChange} />} />
        </Routes>
      </main>
      <StatusBar state={vpn} />
    </HashRouter>
  )
}
