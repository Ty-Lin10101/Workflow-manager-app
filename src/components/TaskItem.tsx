import type { Task } from '@/types'

export type TaskItemProps = {
  task: Task
  onToggle: (id: number, isCompleted: boolean) => void
  onRemove: (id: number) => void
}

export function TaskItem(_props: TaskItemProps) {
  return null
}
