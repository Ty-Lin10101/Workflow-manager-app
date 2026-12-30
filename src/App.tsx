import { useTasks, useWorkflows } from '@/state'

import { TaskList } from '@/components/TaskList'
import { TaskToolbar } from '@/components/TaskToolbar'
import { WorkflowSidebar } from '@/components/WorkflowSidebar'

export function App() {
  const { workflows, selectedId, select } = useWorkflows()
  const { tasks, categories, sort, filter, setSort, setFilter, toggle, remove } = useTasks(
    selectedId,
  )

  return (
    <div className="app">
      <WorkflowSidebar workflows={workflows} selectedId={selectedId} onSelect={select} />
      <main className="app-main">
        <TaskToolbar
          sort={sort}
          filter={filter}
          categories={categories}
          onSortChange={setSort}
          onFilterChange={setFilter}
        />
        <TaskList tasks={tasks} onToggle={toggle} onRemove={remove} />
      </main>
    </div>
  )
}
