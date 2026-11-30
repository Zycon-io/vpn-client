import { useTranslation } from 'react-i18next'
import { api } from '../../api/commands'
import type { LanguagePref, ThemePref } from '../../api/types'
import { applyLanguage, resolveLanguage } from '../../i18n'
import { useSession } from '../../session'

/** Lingua e tema. */
export default function AppearanceSection() {
  const { t } = useTranslation()
  const { settings, updateSettings } = useSession()
  const setLanguage = async (language: LanguagePref) => {
    const resolved = resolveLanguage(language)
    updateSettings({ language })
    await applyLanguage(resolved)
    await api.setLanguage(language, resolved).catch(() => {})
  }
  const setTheme = async (theme: ThemePref) => {
    updateSettings({ theme })
    await api.setTheme(theme).catch(() => {})
  }
  return (
    <section className="settings-section" aria-labelledby="appearance-title">
      <h2 id="appearance-title">{t('settings.appearance')}</h2>
      <div className="field">
        <label htmlFor="set-lang">{t('settings.language')}</label>
        <select id="set-lang" className="input" value={settings.language}
          onChange={(e) => void setLanguage(e.target.value as LanguagePref)}>
          <option value="system">{t('settings.system')}</option>
          <option value="it">Italiano</option>
          <option value="en">English</option>
        </select>
      </div>
      <div className="field">
        <label htmlFor="set-theme">{t('settings.theme')}</label>
        <select id="set-theme" className="input" value={settings.theme}
          onChange={(e) => void setTheme(e.target.value as ThemePref)}>
          <option value="system">{t('settings.system')}</option>
          <option value="light">{t('settings.light')}</option>
          <option value="dark">{t('settings.dark')}</option>
        </select>
      </div>
    </section>
  )
}
