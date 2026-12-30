import { describe, expect, it } from 'vitest'
import { isApiError, toApiError } from '@/api/error'
import type { ApiError, ApiErrorCode } from '@/types'

const ALL_CODES: readonly ApiErrorCode[] = ['VALIDATION', 'NOT_FOUND', 'DB', 'CONFLICT', 'INTERNAL']

describe('isApiError', () => {
  it('accepts well-formed ApiError values', () => {
    for (const code of ALL_CODES) {
      expect(isApiError({ code, message: 'x' })).toBe(true)
    }
  })

  it('rejects anything else', () => {
    expect(isApiError(null)).toBe(false)
    expect(isApiError(undefined)).toBe(false)
    expect(isApiError('DB')).toBe(false)
    expect(isApiError({ code: 'DB' })).toBe(false)
    expect(isApiError({ code: 42, message: 'x' })).toBe(false)
    expect(isApiError({ code: 'NOPE', message: 'x' })).toBe(false)
  })
})

describe('toApiError', () => {
  it('passes well-formed ApiError values through unchanged', () => {
    const apiError: ApiError = { code: 'NOT_FOUND', message: 'workflow 9 missing' }
    expect(toApiError(apiError)).toEqual(apiError)
  })

  it('maps Error instances to INTERNAL with their message', () => {
    expect(toApiError(new Error('disk on fire'))).toEqual({ code: 'INTERNAL', message: 'disk on fire' })
  })

  it('maps non-empty strings to INTERNAL', () => {
    expect(toApiError('boom')).toEqual({ code: 'INTERNAL', message: 'boom' })
  })

  it('maps unknown shapes to INTERNAL with a default message', () => {
    const fallback = { code: 'INTERNAL', message: 'Unexpected internal error' }
    expect(toApiError(42)).toEqual(fallback)
    expect(toApiError(null)).toEqual(fallback)
    expect(toApiError(undefined)).toEqual(fallback)
    expect(toApiError('')).toEqual(fallback)
    expect(toApiError({ code: 'DB' })).toEqual(fallback)
    expect(toApiError({ wrong: 'shape' })).toEqual(fallback)
    expect(toApiError(new Error(''))).toEqual(fallback)
  })
})
