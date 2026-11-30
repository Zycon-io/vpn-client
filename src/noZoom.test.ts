import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { isZoomKey, lockZoom } from './noZoom'

let unlock: () => void

beforeEach(() => {
  unlock = lockZoom(window)
})
afterEach(() => unlock())

function wheel(init: WheelEventInit): boolean {
  const e = new WheelEvent('wheel', { cancelable: true, bubbles: true, deltaY: -100, ...init })
  document.body.dispatchEvent(e)
  return e.defaultPrevented
}

function key(init: KeyboardEventInit): boolean {
  const e = new KeyboardEvent('keydown', { cancelable: true, bubbles: true, ...init })
  document.body.dispatchEvent(e)
  return e.defaultPrevented
}

describe('lockZoom', () => {
  it('blocca Ctrl/Cmd + rotella (anche il pinch di Chromium)', () => {
    expect(wheel({ ctrlKey: true })).toBe(true)
    expect(wheel({ metaKey: true })).toBe(true)
  })

  it('lascia scorrere la rotella senza modificatori', () => {
    expect(wheel({})).toBe(false)
    expect(wheel({ shiftKey: true })).toBe(false)
  })

  it.each([
    { key: '+', code: 'BracketRight' },
    { key: '-', code: 'Minus' },
    { key: '=', code: 'Equal' },
    { key: '0', code: 'Digit0' },
    { key: '+', code: 'NumpadAdd' },
    { key: '-', code: 'NumpadSubtract' },
    { key: '0', code: 'Numpad0' },
  ])('blocca Ctrl/Cmd + $key ($code)', (k) => {
    expect(key({ ...k, ctrlKey: true })).toBe(true)
    expect(key({ ...k, metaKey: true })).toBe(true)
  })

  it('non tocca i tasti senza Ctrl/Cmd né le altre scorciatoie', () => {
    expect(key({ key: '+', code: 'BracketRight' })).toBe(false)
    expect(key({ key: '0', code: 'Digit0' })).toBe(false)
    expect(key({ key: 'c', code: 'KeyC', ctrlKey: true })).toBe(false)
    expect(key({ key: 'v', code: 'KeyV', metaKey: true })).toBe(false)
  })

  it.each(['gesturestart', 'gesturechange', 'gestureend'])('blocca %s di WebKit', (type) => {
    const e = new Event(type, { cancelable: true, bubbles: true })
    document.body.dispatchEvent(e)
    expect(e.defaultPrevented).toBe(true)
  })

  it('tolta la guardia, lo zoom torna come prima', () => {
    unlock()
    expect(wheel({ ctrlKey: true })).toBe(false)
    expect(key({ key: '+', code: 'NumpadAdd', ctrlKey: true })).toBe(false)
    unlock = lockZoom(window)
  })
})

describe('isZoomKey', () => {
  it('riconosce solo le combinazioni di zoom', () => {
    const k = (init: KeyboardEventInit) => isZoomKey(new KeyboardEvent('keydown', init))
    expect(k({ key: '=', code: 'Equal', ctrlKey: true })).toBe(true)
    expect(k({ key: 'a', code: 'KeyA', ctrlKey: true })).toBe(false)
    expect(k({ key: '-', code: 'Minus' })).toBe(false)
  })
})
