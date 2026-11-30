import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { api } from './api/commands'
import type { SettingsView } from './api/types'
import App from './App'
import { applyLanguage, initI18n, resolveLanguage } from './i18n'
import { lockZoom } from './noZoom'
import './styles/index.css'

lockZoom()

const DEFAULTS: SettingsView = { server_url: 'https://console.zycon.io', language: 'system', theme: 'system', autostart: false }

async function start() {
  const settings = await api.settings().catch(() => DEFAULTS)
  const lang = resolveLanguage(settings.language)
  initI18n(lang)
  await applyLanguage(lang)
  void api.uiLanguage(lang).catch(() => {})
  createRoot(document.getElementById('root')!).render(
    <StrictMode>
      <App initialSettings={settings} />
    </StrictMode>,
  )
}

void start()
