import { render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { describe, expect, it, vi } from 'vitest'
import { appError } from '../../api/errors'
import { calls, fail, onCommand } from '../../test/tauri'
import LoginPage from './LoginPage'

const user = { id: 1, username: 'mario', full_name: 'Mario', company_name: 'ACME' }

function setup(reason = null as ReturnType<typeof appError> | null) {
  onCommand('auth_providers', { google: true, microsoft: false, known: true })
  onCommand('open_server_page', null)
  const onDone = vi.fn()
  render(<LoginPage serverUrl="https://console.zycon.io" onServerChange={async () => {}} onDone={onDone}
    reason={reason} keyringProblem={null} />)
  return onDone
}

async function signIn() {
  await userEvent.type(screen.getByLabelText('Username o email'), 'mario')
  await userEvent.type(screen.getByLabelText('Password'), 'pw')
  await userEvent.click(screen.getByRole('button', { name: 'Accedi' }))
}

describe('LoginPage', () => {
  it('password poi codice TOTP', async () => {
    onCommand('auth_login', { step: 'otp' })
    onCommand('auth_verify_otp', { step: 'done', user })
    const onDone = setup()
    await signIn()
    await userEvent.type(await screen.findByLabelText('Codice di verifica'), '123456')
    await waitFor(() => expect(onDone).toHaveBeenCalledWith(user))
    expect(calls.find((c) => c.cmd === 'auth_verify_otp')?.args).toEqual({ code: '123456' })
  })

  it('mostra solo i provider attivi', async () => {
    setup()
    expect(await screen.findByRole('button', { name: 'Accedi con Google' })).toBeInTheDocument()
    expect(screen.queryByRole('button', { name: 'Accedi con Microsoft' })).toBeNull()
  })

  it('2FA da configurare: apre il browser e riprova', async () => {
    onCommand('auth_login', fail('otp_not_configured'))
    onCommand('auth_retry', { step: 'done', user })
    const onDone = setup()
    await signIn()
    await userEvent.click(await screen.findByRole('button', { name: 'Configura nel browser' }))
    expect(calls.find((c) => c.cmd === 'open_server_page')?.args).toMatchObject({ page: 'setup_2fa', lang: 'it' })
    await userEvent.click(screen.getByRole('button', { name: 'Ho configurato, riprova' }))
    await waitFor(() => expect(onDone).toHaveBeenCalled())
  })

  it('troppi tentativi blocca l’accesso con l’attesa', async () => {
    onCommand('auth_login', fail('too_many_attempts', { retry_after: 120 }))
    setup()
    await signIn()
    expect(await screen.findByRole('alert')).toHaveTextContent('Riprova tra 2 minuti')
    expect(screen.getByRole('button', { name: 'Accedi' })).toBeDisabled()
  })

  it('azienda in attesa con il link del server', async () => {
    setup(appError('account_in_attesa', { vai_a: '/it/account/in-attesa/' }))
    await userEvent.click(screen.getByRole('button', { name: 'Apri la pagina nel browser' }))
    expect(calls.find((c) => c.cmd === 'open_server_page')?.args).toMatchObject({ page: 'redirect', vaiA: '/it/account/in-attesa/' })
  })

  it('sessione revocata: motivo in alto', () => {
    setup(appError('session_expired', { detail: 'Token revocato: accedi di nuovo.' }))
    expect(screen.getByRole('alert')).toHaveTextContent('La sessione è terminata')
  })
})
