import { TaskItem } from '@/components/TaskItem'
import type { Category, Task } from '@/types'

export type TaskListProps = {
  tasks: Task[]
  categories: Category[]
  onToggle: (id: number, isCompleted: boolean) => void
  onEdit: (task: Task) => void
  onRemove: (id: number) => void
}

export function TaskList({ tasks, categories, onToggle, onEdit, onRemove }: TaskListProps) {
  if (tasks.length === 0) {
    return <p className="empty-state">No tasks to show.</p>
  }

  return (
    <ul className="task-list">
      {tasks.map((task) => (
        <TaskItem
          key={task.id}
          task={task}
          categoryName={categories.find((category) => category.id === task.categoryId)?.name ?? 'Unknown'}
          onToggle={onToggle}
          onEdit={onEdit}
          onRemove={onRemove}
        />
      ))}
    </ul>
  )
}
