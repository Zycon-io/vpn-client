// i18next con italiano e inglese; «system» segue la lingua del sistema.
import i18n from 'i18next'
import { initReactI18next } from 'react-i18next'
import type { LanguagePref } from '../api/types'
import enApp from './en/app'
import enAuth from './en/auth'
import enErrors from './en/errors'
import enService from './en/service'
import itApp from './it/app'
import itAuth from './it/auth'
import itErrors from './it/errors'
import itService from './it/service'

export type Lang = 'it' | 'en'

export const resources = {
  it: { translation: { ...itAuth, ...itApp, ...itService, errors: itErrors } },
  en: { translation: { ...enAuth, ...enApp, ...enService, errors: enErrors } },
}

export function resolveLanguage(pref: LanguagePref, systemLang = navigator.language): Lang {
  if (pref === 'it' || pref === 'en') return pref
  return systemLang.toLowerCase().startsWith('it') ? 'it' : 'en'
}

export function initI18n(lang: Lang = resolveLanguage('system')) {
  if (!i18n.isInitialized) {
    void i18n.use(initReactI18next).init({
      resources,
      lng: lang,
      fallbackLng: 'it',
      interpolation: { escapeValue: false },
      returnNull: false,
    })
  }
  return i18n
}

export async function applyLanguage(lang: Lang) {
  document.documentElement.lang = lang
  await i18n.changeLanguage(lang)
}

export default i18n
