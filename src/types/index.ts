export type Workflow = {
  id: number
  name: string
  color: string | null
  position: number
  createdAt: number
  updatedAt: number
}

export type Category = {
  id: number
  name: string
}

export type Task = {
  id: number
  workflowId: number
  topic: string
  description: string
  dueAt: number | null
  categoryId: number
  isCompleted: boolean
  createdAt: number
  updatedAt: number
}

export type TaskSortField = 'due_date' | 'category' | 'status' | 'topic' | 'created'
export type SortDirection = 'asc' | 'desc'

export type TaskSort = {
  field: TaskSortField
  direction: SortDirection
}

export type TaskStatusFilter = 'all' | 'active' | 'completed'

export type TaskFilter = {
  status: TaskStatusFilter
  categoryId?: number | null
}

export type ApiErrorCode = 'VALIDATION' | 'NOT_FOUND' | 'DB' | 'CONFLICT' | 'INTERNAL'

export type ApiError = {
  code: ApiErrorCode
  message: string
}

export type CreateWorkflowInput = {
  name: string
  color?: string | null
  position?: number
}

export type UpdateWorkflowInput = {
  name?: string
  color?: string | null
  position?: number
}

export type CreateTaskInput = {
  topic: string
  description?: string
  dueAt?: number | null
  categoryId: number
}

export type UpdateTaskInput = {
  topic?: string
  description?: string
  dueAt?: number | null
  categoryId?: number
}
