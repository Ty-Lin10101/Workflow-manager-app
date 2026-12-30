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
  return {
    workflows: [],
    selectedId: null,
    loading: false,
    error: null,
    select: () => undefined,
    create: () => Promise.resolve(),
    update: () => Promise.resolve(),
    remove: () => Promise.resolve(),
  }
}
