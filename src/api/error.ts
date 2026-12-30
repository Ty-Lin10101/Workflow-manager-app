import type { ApiError, ApiErrorCode } from '@/types'

const API_ERROR_CODES: readonly ApiErrorCode[] = ['VALIDATION', 'NOT_FOUND', 'DB', 'CONFLICT', 'INTERNAL']

export function isApiError(value: unknown): value is ApiError {
  if (typeof value !== 'object' || value === null) {
    return false
  }
  const candidate = value as Record<string, unknown>
  return (
    typeof candidate.code === 'string' &&
    API_ERROR_CODES.includes(candidate.code as ApiErrorCode) &&
    typeof candidate.message === 'string'
  )
}

export function toApiError(value: unknown): ApiError {
  if (isApiError(value)) {
    return value
  }
  if (value instanceof Error && value.message.length > 0) {
    return { code: 'INTERNAL', message: value.message }
  }
  if (typeof value === 'string' && value.length > 0) {
    return { code: 'INTERNAL', message: value }
  }
  return { code: 'INTERNAL', message: 'Unexpected internal error' }
}
