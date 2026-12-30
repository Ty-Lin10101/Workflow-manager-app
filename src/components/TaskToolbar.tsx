import type { Category, TaskFilter, TaskSort } from '@/types'

export type TaskToolbarProps = {
  sort: TaskSort
  filter: TaskFilter
  categories: Category[]
  onSortChange: (sort: TaskSort) => void
  onFilterChange: (filter: TaskFilter) => void
}

export function TaskToolbar(_props: TaskToolbarProps) {
  return null
}
