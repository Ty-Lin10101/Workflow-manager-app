import { useCallback, useEffect, useState } from 'react'
import { getApi } from '@/api'
import { toApiError } from '@/api/error'
import type { ApiError, CreateWorkflowInput, UpdateWorkflowInput, Workflow } from '@/types'

export type UseWorkflowsResult = {
  workflows: Workflow[]
  selectedId: number | null
  loading: boolean
  error: ApiError | null
  select: (id: number | null) => void
  create: (input: CreateWorkflowInput) => Promise<void>
  update: (id: number, input: UpdateWorkflowInput) => Promise<void>
  remove: (id: number) => Promise<void>
}

export function useWorkflows(): UseWorkflowsResult {
  const [workflows, setWorkflows] = useState<Workflow[]>([])
  const [selectedId, setSelectedId] = useState<number | null>(null)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<ApiError | null>(null)

  const refresh = useCallback(async (): Promise<void> => {
    setLoading(true)
    try {
      const next = await getApi().listWorkflows()
      setWorkflows(next)
      setError(null)
    } catch (thrown) {
      setError(toApiError(thrown))
    } finally {
      setLoading(false)
    }
  }, [])

  useEffect(() => {
    void refresh()
  }, [refresh])

  const select = useCallback((id: number | null): void => {
    setSelectedId(id)
  }, [])

  const mutate = useCallback(
    async (operation: () => Promise<unknown>): Promise<void> => {
      try {
        await operation()
      } catch (thrown) {
        const apiError = toApiError(thrown)
        setError(apiError)
        throw apiError
      }
      await refresh()
    },
    [refresh],
  )

  const create = useCallback(
    (input: CreateWorkflowInput): Promise<void> => {
      return mutate(() => getApi().createWorkflow(input))
    },
    [mutate],
  )

  const update = useCallback(
    (id: number, input: UpdateWorkflowInput): Promise<void> => {
      return mutate(() => getApi().updateWorkflow(id, input))
    },
    [mutate],
  )

  const remove = useCallback(
    (id: number): Promise<void> => {
      return mutate(async () => {
        await getApi().deleteWorkflow(id)
        setSelectedId((current) => (current === id ? null : current))
      })
    },
    [mutate],
  )

  return { workflows, selectedId, loading, error, select, create, update, remove }
}
