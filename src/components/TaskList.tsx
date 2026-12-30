import type { Task } from '@/types'

export type TaskListProps = {
  tasks: Task[]
  onToggle: (id: number, isCompleted: boolean) => void
  onRemove: (id: number) => void
}

export function TaskList(_props: TaskListProps) {
  return null
}
