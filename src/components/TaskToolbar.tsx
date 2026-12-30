import type {
  Category,
  SortDirection,
  TaskFilter,
  TaskSort,
  TaskSortField,
  TaskStatusFilter,
} from '@/types'

export type TaskToolbarProps = {
  sort: TaskSort
  filter: TaskFilter
  categories: Category[]
  onNewTask: () => void
  onSortChange: (sort: TaskSort) => void
  onFilterChange: (filter: TaskFilter) => void
}

const SORT_FIELDS: ReadonlyArray<{ value: TaskSortField; label: string }> = [
  { value: 'due_date', label: 'Due date' },
  { value: 'category', label: 'Category' },
  { value: 'status', label: 'Status' },
  { value: 'topic', label: 'Topic' },
  { value: 'created', label: 'Created' },
]

export function TaskToolbar({
  sort,
  filter,
  categories,
  onNewTask,
  onSortChange,
  onFilterChange,
}: TaskToolbarProps) {
  return (
    <div className="toolbar">
      <button type="button" className="btn btn-primary" onClick={onNewTask}>
        + New Task
      </button>
      <label className="toolbar-field">
        <span>Sort by</span>
        <select
          value={sort.field}
          onChange={(event) => onSortChange({ ...sort, field: event.target.value as TaskSortField })}
        >
          {SORT_FIELDS.map((field) => (
            <option key={field.value} value={field.value}>
              {field.label}
            </option>
          ))}
        </select>
      </label>
      <label className="toolbar-field">
        <span>Direction</span>
        <select
          value={sort.direction}
          onChange={(event) =>
            onSortChange({ ...sort, direction: event.target.value as SortDirection })
          }
        >
          <option value="asc">Ascending</option>
          <option value="desc">Descending</option>
        </select>
      </label>
      <label className="toolbar-field">
        <span>Status</span>
        <select
          value={filter.status}
          onChange={(event) =>
            onFilterChange({ ...filter, status: event.target.value as TaskStatusFilter })
          }
        >
          <option value="all">All</option>
          <option value="active">Active</option>
          <option value="completed">Completed</option>
        </select>
      </label>
      <label className="toolbar-field">
        <span>Category</span>
        <select
          value={
            filter.categoryId === null || filter.categoryId === undefined
              ? 'all'
              : String(filter.categoryId)
          }
          onChange={(event) =>
            onFilterChange({
              ...filter,
              categoryId: event.target.value === 'all' ? null : Number(event.target.value),
            })
          }
        >
          <option value="all">All categories</option>
          {categories.map((category) => (
            <option key={category.id} value={String(category.id)}>
              {category.name}
            </option>
          ))}
        </select>
      </label>
    </div>
  )
}
