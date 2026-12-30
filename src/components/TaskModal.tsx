import type { Category, CreateTaskInput, Task, UpdateTaskInput } from '@/types'

export type TaskModalProps = {
  open: boolean
  task: Task | null
  categories: Category[]
  onSave: (input: CreateTaskInput | UpdateTaskInput) => void
  onClose: () => void
}

export function TaskModal(_props: TaskModalProps) {
  return null
}
