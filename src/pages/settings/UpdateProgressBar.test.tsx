import { act, render, screen } from '@testing-library/react'
import { describe, expect, it } from 'vitest'
import { emit } from '../../test/tauri'
import UpdateProgressBar from './UpdateProgressBar'

describe('UpdateProgressBar', () => {
  it('senza notizie dal download mostra la barra indeterminata', () => {
    render(<UpdateProgressBar />)
    expect(screen.getByLabelText('Download dell’aggiornamento')).not.toHaveAttribute('value')
  })

  it('segue i byte scaricati in percentuale', async () => {
    render(<UpdateProgressBar />)
    await act(async () => { emit('update-progress', { downloaded: 45 * 1024 * 1024, total: 90 * 1024 * 1024 }) })
    expect(screen.getByLabelText('Download dell’aggiornamento')).toHaveAttribute('value', '50')
    expect(screen.getByText(/Download 50%/)).toBeInTheDocument()
  })
})
