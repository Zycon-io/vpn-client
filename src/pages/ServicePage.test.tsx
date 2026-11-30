import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { describe, expect, it, vi } from 'vitest'
import type { ServiceStatus } from '../api/types'
import { calls, fail, onCommand } from '../test/tauri'
import ServiceSection from './settings/ServiceSection'
import ServicePage from './ServicePage'

const base: ServiceStatus = { state: 'missing', installed: null, bundled: '0.2.0', can_install: true,
  can_uninstall: false, can_relaunch: false, error: null }
const status = (patch: Partial<ServiceStatus>) => ({ ...base, ...patch })

describe('ServicePage', () => {
  it('servizio mancante: un clic installa e si prosegue', async () => {
    onCommand('service_status', base)
    let finish: (s: ServiceStatus) => void = () => {}
    onCommand('service_install', () => new Promise((r) => { finish = r }))
    const onReady = vi.fn()
    render(<ServicePage onReady={onReady} onLogout={() => {}} />)
    expect(await screen.findByText(/non è installato o non è in esecuzione/)).toBeInTheDocument()
    expect(screen.getByText(/password di un amministratore/)).toBeInTheDocument()
    await userEvent.click(screen.getByRole('button', { name: 'Installa servizio' }))
    expect(screen.getByRole('status')).toHaveTextContent('Installazione in corso…')
    expect(screen.getByRole('button', { name: 'Installa servizio' })).toBeDisabled()
    finish(status({ state: 'ready', installed: '0.2.0' }))
    expect(await screen.findByText('Servizio attivo, versione 0.2.0.')).toBeInTheDocument()
    expect(onReady).toHaveBeenCalledTimes(1)
  })

  it('servizio vecchio: «Aggiorna servizio» con le due versioni', async () => {
    onCommand('service_status', status({ state: 'outdated', installed: '0.1.0' }))
    render(<ServicePage onReady={() => {}} onLogout={() => {}} />)
    expect(await screen.findByText(/versione 0\.1\.0\) è più vecchio .* \(versione 0\.2\.0\)/)).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Aggiorna servizio' })).toBeEnabled()
  })

  it('password annullata: errore tradotto e si può riprovare', async () => {
    onCommand('service_status', base)
    onCommand('service_install', fail('service_install_cancelled', { detail: 'uscita 126: ' }))
    render(<ServicePage onReady={() => {}} onLogout={() => {}} />)
    await userEvent.click(await screen.findByRole('button', { name: 'Installa servizio' }))
    expect(await screen.findByRole('alert')).toHaveTextContent('Installazione annullata')
    expect(screen.getByRole('button', { name: 'Installa servizio' })).toBeEnabled()
  })

  it('gruppo aggiunto: «Riapri l’app» al posto di uscire dalla sessione', async () => {
    onCommand('service_status', status({ state: 'relogin', can_relaunch: true }))
    onCommand('service_relaunch', null)
    render(<ServicePage onReady={() => {}} onLogout={() => {}} />)
    await userEvent.click(await screen.findByRole('button', { name: 'Riapri l’app' }))
    expect(calls.map((c) => c.cmd)).toContain('service_relaunch')
  })

  it('senza installazione possibile (es. Windows): rimanda al pacchetto', async () => {
    onCommand('service_status', status({ can_install: false, bundled: null }))
    render(<ServicePage onReady={() => {}} onLogout={() => {}} />)
    expect(await screen.findByText(/reinstalla Zycon VPN con il pacchetto/)).toBeInTheDocument()
    expect(screen.queryByRole('button', { name: 'Installa servizio' })).not.toBeInTheDocument()
  })
})

describe('ServiceSection', () => {
  it('installato dall’app: versione e disinstallazione', async () => {
    onCommand('service_status', status({ state: 'ready', installed: '0.2.0', can_uninstall: true }))
    onCommand('service_uninstall', base)
    render(<ServiceSection />)
    expect(await screen.findByText('Servizio attivo, versione 0.2.0.')).toBeInTheDocument()
    expect(screen.getByText(/Le chiavi dei dispositivi restano/)).toBeInTheDocument()
    await userEvent.click(screen.getByRole('button', { name: 'Disinstalla servizio' }))
    expect(await screen.findByRole('button', { name: 'Installa servizio' })).toBeInTheDocument()
  })
})
