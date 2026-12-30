import { useCallback, useEffect, useRef, useState } from 'react'
import { getApi } from '@/api'
import { toApiError } from '@/api/error'
import type {
  ApiError,
  Category,
  CreateTaskInput,
  Task,
  TaskFilter,
  TaskSort,
  UpdateTaskInput,
} from '@/types'

export type UseTasksResult = {
  tasks: Task[]
  categories: Category[]
  sort: TaskSort
  filter: TaskFilter
  loading: boolean
  error: ApiError | null
  setSort: (sort: TaskSort) => void
  setFilter: (filter: TaskFilter) => void
  create: (input: CreateTaskInput) => Promise<void>
  update: (id: number, input: UpdateTaskInput) => Promise<void>
  toggle: (id: number, isCompleted: boolean) => Promise<void>
  remove: (id: number) => Promise<void>
}

const DEFAULT_SORT: TaskSort = { field: 'created', direction: 'desc' }
const DEFAULT_FILTER: TaskFilter = { status: 'all' }

export function useTasks(selectedWorkflowId: number | null): UseTasksResult {
  const [tasks, setTasks] = useState<Task[]>([])
  const [categories, setCategories] = useState<Category[]>([])
  const [sort, setSortState] = useState<TaskSort>(DEFAULT_SORT)
  const [filter, setFilterState] = useState<TaskFilter>(DEFAULT_FILTER)
  const [loading, setLoading] = useState<boolean>(selectedWorkflowId !== null)
  const [error, setError] = useState<ApiError | null>(null)
  const requestIdRef = useRef(0)

  useEffect(() => {
    let active = true
    getApi()
      .listCategories()
      .then((next) => {
        if (active) {
          setCategories(next)
        }
      })
      .catch((thrown: unknown) => {
        if (active) {
          setError(toApiError(thrown))
        }
      })
    return () => {
      active = false
    }
  }, [])

  const refreshTasks = useCallback(async (): Promise<void> => {
    const requestId = requestIdRef.current + 1
    requestIdRef.current = requestId
    if (selectedWorkflowId === null) {
      setTasks([])
      setLoading(false)
      return
    }
    setLoading(true)
    try {
      const next = await getApi().listTasks(selectedWorkflowId, sort, filter)
      if (requestIdRef.current === requestId) {
        setTasks(next)
        setError(null)
      }
    } catch (thrown) {
      if (requestIdRef.current === requestId) {
        setError(toApiError(thrown))
      }
    } finally {
      if (requestIdRef.current === requestId) {
        setLoading(false)
      }
    }
  }, [selectedWorkflowId, sort, filter])

  useEffect(() => {
    void refreshTasks()
  }, [refreshTasks])

  const setSort = useCallback((next: TaskSort): void => {
    setSortState(next)
  }, [])

  const setFilter = useCallback((next: TaskFilter): void => {
    setFilterState(next)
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
      await refreshTasks()
    },
    [refreshTasks],
  )

  const create = useCallback(
    (input: CreateTaskInput): Promise<void> => {
      if (selectedWorkflowId === null) {
        const apiError: ApiError = { code: 'VALIDATION', message: 'No workflow selected' }
        setError(apiError)
        return Promise.reject(apiError)
      }
      return mutate(() => getApi().createTask(selectedWorkflowId, input))
    },
    [selectedWorkflowId, mutate],
  )

  const update = useCallback(
    (id: number, input: UpdateTaskInput): Promise<void> => {
      return mutate(() => getApi().updateTask(id, input))
    },
    [mutate],
  )

  const toggle = useCallback(
    (id: number, isCompleted: boolean): Promise<void> => {
      return mutate(() => getApi().setTaskCompleted(id, isCompleted))
    },
    [mutate],
  )

  const remove = useCallback(
    (id: number): Promise<void> => {
      return mutate(() => getApi().deleteTask(id))
    },
    [mutate],
  )

  return { tasks, categories, sort, filter, loading, error, setSort, setFilter, create, update, toggle, remove }
}
