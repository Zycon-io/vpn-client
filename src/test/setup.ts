// Ambiente dei test: matcher DOM, Tauri finto, i18n in italiano.
import '@testing-library/jest-dom/vitest'
import { cleanup } from '@testing-library/react'
import { afterEach, beforeEach, vi } from 'vitest'
import { applyLanguage, initI18n } from '../i18n'
import { resetTauri } from './tauri'

vi.mock('@tauri-apps/api/core', async () => (await import('./tauri')).coreModule)
vi.mock('@tauri-apps/api/event', async () => (await import('./tauri')).eventModule)

initI18n('it')

// jsdom non implementa <dialog>.showModal né matchMedia.
HTMLDialogElement.prototype.showModal = function showModal(this: HTMLDialogElement) {
  this.setAttribute('open', '')
}
window.matchMedia = ((query: string) => ({
  matches: false, media: query, onchange: null,
  addEventListener: () => {}, removeEventListener: () => {},
  addListener: () => {}, removeListener: () => {}, dispatchEvent: () => false,
})) as typeof window.matchMedia

beforeEach(async () => {
  resetTauri()
  await applyLanguage('it')
})
afterEach(() => cleanup())
