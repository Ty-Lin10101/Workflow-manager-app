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

export function useTasks(selectedWorkflowId: number | null): UseTasksResult {
  void selectedWorkflowId
  return {
    tasks: [],
    categories: [],
    sort: { field: 'created', direction: 'desc' },
    filter: { status: 'all' },
    loading: false,
    error: null,
    setSort: () => undefined,
    setFilter: () => undefined,
    create: () => Promise.resolve(),
    update: () => Promise.resolve(),
    toggle: () => Promise.resolve(),
    remove: () => Promise.resolve(),
  }
}
