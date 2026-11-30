import { describe, expect, it } from 'vitest'
import { appError } from '../api/errors'
import i18n, { applyLanguage, resources } from '.'
import { errorMessage } from './errorMessage'

const msg = (code: string, extra = {}) => errorMessage(i18n.t, appError(code, extra), (k) => i18n.exists(k))

describe('errorMessage', () => {
  it('traduce i codici del backend e del servizio', () => {
    expect(msg('plan_limit_reached')).toContain('numero massimo di connessioni')
    expect(msg('conf_rejected')).toContain('non ammesse')
    expect(msg('other_device')).toContain('altro dispositivo')
  })

  it('troppi tentativi con l’attesa in minuti o secondi', () => {
    expect(msg('too_many_attempts', { retry_after: 300 })).toBe('Troppi tentativi. Riprova tra 5 minuti.')
    expect(msg('too_many_attempts', { retry_after: 1 })).toBe('Troppi tentativi. Riprova tra 1 secondo.')
  })

  it('per i codici generici o sconosciuti usa il testo del server', () => {
    expect(msg('http_error', { detail: 'Nessun IP disponibile nel progetto.' })).toBe('Nessun IP disponibile nel progetto.')
    expect(msg('codice_nuovo', { detail: 'Spiegazione' })).toBe('Spiegazione')
    expect(msg('codice_nuovo')).toBe('Errore sconosciuto.')
  })

  it('in inglese', async () => {
    await applyLanguage('en')
    expect(msg('session_expired')).toBe('Your session has ended. Please sign in again.')
  })

  it('stesse chiavi in italiano e inglese', () => {
    const keys = (o: object, p = ''): string[] => Object.entries(o).flatMap(([k, v]) =>
      typeof v === 'object' ? keys(v, `${p}${k}.`) : [`${p}${k}`])
    expect(keys(resources.en.translation).sort()).toEqual(keys(resources.it.translation).sort())
  })
})
