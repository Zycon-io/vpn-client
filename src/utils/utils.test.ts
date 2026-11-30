import { describe, expect, it } from 'vitest'
import { toAppError } from '../api/errors'
import { formatAgo, formatBytes } from './format'

describe('utilità', () => {
  it('byte e tempi relativi', () => {
    expect(formatBytes(512, 'en')).toBe('512 B')
    expect(formatBytes(1536, 'en')).toBe('1.5 KB')
    expect(formatAgo(1000 - 120, 'en', 1000 * 1000)).toBe('2 minutes ago')
  })

  it('normalizza gli errori dei comandi', () => {
    expect(toAppError({ code: 'network', detail: 'x' })).toEqual({ code: 'network', detail: 'x', status: null, vai_a: null, retry_after: null })
    expect(toAppError(new Error('boom')).code).toBe('internal')
  })
})
