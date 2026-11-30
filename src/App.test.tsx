import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { describe, expect, it } from 'vitest'
import App from './App'
import { emit, fail, onCommand } from './test/tauri'

const settings = { server_url: 'https://console.zycon.io', language: 'it', theme: 'system', autostart: false } as const
const user = { id: 7, username: 'mario', full_name: 'Mario Rossi', company_name: 'ACME' }
const session = { user, server_url: settings.server_url, keyring_persistent: true, keyring_problem: null }
const snapshot = { phase: 'down', active: null, connection_id: null, interface: null, latest_handshake_unix: null,
  rx_bytes: 0, tx_bytes: 0, endpoint: null, skipped_routes: [], server_connected: null, error: null }

describe('App', () => {
  it('primo avvio su questo PC: configurazione del dispositivo', async () => {
    onCommand('session_restore', session)
    onCommand('device_status', { state: 'needs_setup', suggested_name: 'pc-mario' })
    onCommand('device_setup', { name: 'pc-mario', public_key: 'PK', user_key_id: 3 })
    render(<App initialSettings={settings} />)
    expect(await screen.findByLabelText('Nome del dispositivo')).toHaveValue('pc-mario')
  })

  it('sessione valida e dispositivo pronto: progetti e stato', async () => {
    onCommand('session_restore', session)
    onCommand('device_status', { state: 'ready', device: { name: 'PC', public_key: 'PK', user_key_id: 3 } })
    onCommand('projects_list', [{ id: 3, uuid: 'p', identifier: 'Impianto Nord', position: null, company_name: 'ACME',
      vpn_server_endpoint: 'vpn', vpn_server_port: 51820, vpn_server_network: null, vpn_server_created: true, connections_count: 2 }])
    onCommand('vpn_state', snapshot)
    render(<App initialSettings={settings} />)
    expect(await screen.findByRole('heading', { name: 'Impianto Nord' })).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Connetti a Impianto Nord' })).toBeEnabled()
    expect(screen.getByRole('region', { name: 'Stato della VPN' })).toHaveTextContent('Disconnesso')
  })

  it('server irraggiungibile: schermata con riprova', async () => {
    onCommand('session_restore', fail('network'))
    render(<App initialSettings={settings} />)
    expect(await screen.findByRole('heading', { name: 'Server non raggiungibile' })).toBeInTheDocument()
    onCommand('session_restore', { ...session, user: null })
    onCommand('auth_providers', { google: true, microsoft: true, known: false })
    await userEvent.click(screen.getByRole('button', { name: 'Riprova' }))
    expect(await screen.findByLabelText('Username o email')).toBeInTheDocument()
  })

  it('sessione chiusa dal server: torna all’accesso col motivo', async () => {
    onCommand('session_restore', session)
    onCommand('device_status', { state: 'ready', device: { name: 'PC', public_key: 'PK', user_key_id: 3 } })
    onCommand('projects_list', [])
    onCommand('vpn_state', snapshot)
    onCommand('auth_providers', { google: false, microsoft: false, known: true })
    render(<App initialSettings={settings} />)
    await screen.findByText('Nessun progetto VPN disponibile.')
    emit('session-expired', { code: 'session_expired', detail: 'Token revocato', status: 401, vai_a: null, retry_after: null })
    expect(await screen.findByRole('alert')).toHaveTextContent('La sessione è terminata')
  })

  it('servizio non installato (AppImage): lo si installa e si passa al dispositivo', async () => {
    onCommand('session_restore', session)
    onCommand('device_status', fail('service_unavailable'))
    onCommand('service_status', { state: 'missing', installed: null, bundled: '0.2.0', can_install: true,
      can_uninstall: false, can_relaunch: false, error: null })
    onCommand('service_install', () => {
      onCommand('device_status', { state: 'needs_setup', suggested_name: 'pc-mario' })
      return { state: 'ready', installed: '0.2.0', bundled: '0.2.0', can_install: true,
        can_uninstall: true, can_relaunch: false, error: null }
    })
    render(<App initialSettings={settings} />)
    expect(await screen.findByRole('heading', { name: 'Servizio VPN non attivo' })).toBeInTheDocument()
    await userEvent.click(await screen.findByRole('button', { name: 'Installa servizio' }))
    expect(await screen.findByLabelText('Nome del dispositivo')).toHaveValue('pc-mario')
  })

  it('servizio da aggiornare con l’app già aperta: avviso che porta alle impostazioni', async () => {
    onCommand('session_restore', session)
    onCommand('device_status', { state: 'ready', device: { name: 'PC', public_key: 'PK', user_key_id: 3 } })
    onCommand('projects_list', [])
    onCommand('vpn_state', snapshot)
    onCommand('service_status', { state: 'outdated', installed: '0.1.0', bundled: '0.2.0', can_install: true,
      can_uninstall: true, can_relaunch: false, error: null })
    render(<App initialSettings={settings} />)
    expect(await screen.findByText(/è più vecchio di quello di questa app/)).toBeInTheDocument()
    expect(screen.getByRole('link', { name: 'Gestisci il servizio' })).toHaveAttribute('href', '#/settings')
  })
})
