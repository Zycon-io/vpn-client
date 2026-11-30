import { useTranslation } from 'react-i18next'
import AccountSection from './AccountSection'
import AppearanceSection from './AppearanceSection'
import DiagnosticsSection from './DiagnosticsSection'
import ServerSection from './ServerSection'
import ServiceSection from './ServiceSection'
import StartupSection from './StartupSection'
import { SCELTA_SERVER } from '../../visibility'
import UpdatesSection from './UpdatesSection'

export default function SettingsPage({ serverUrl, onServerChange }: { serverUrl: string; onServerChange: (url: string) => Promise<void> }) {
  const { t } = useTranslation()
  return (
    <section className="page" aria-labelledby="settings-title">
      <h1 id="settings-title">{t('settings.title')}</h1>
      <AccountSection />
      <AppearanceSection />
      <StartupSection />
      {SCELTA_SERVER && <ServerSection serverUrl={serverUrl} onChange={onServerChange} />}
      <ServiceSection />
      <UpdatesSection />
      <DiagnosticsSection />
    </section>
  )
}
