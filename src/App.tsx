import { useState } from 'react'

import { TaskList } from '@/components/TaskList'
import { TaskModal } from '@/components/TaskModal'
import { TaskToolbar } from '@/components/TaskToolbar'
import { WorkflowSidebar } from '@/components/WorkflowSidebar'
import { useTasks, useWorkflows } from '@/state'
import type {
  ApiError,
  CreateTaskInput,
  CreateWorkflowInput,
  Task,
  UpdateTaskInput,
  UpdateWorkflowInput,
} from '@/types'

function ErrorBanner({ error }: { error: ApiError }) {
  return <div className="error-banner" role="alert">{`Error ${error.code}: ${error.message}`}</div>
}

export function App() {
  const {
    workflows,
    selectedId,
    loading: workflowsLoading,
    error: workflowsError,
    select,
    create: createWorkflow,
    update: updateWorkflow,
    remove: removeWorkflow,
  } = useWorkflows()
  const {
    tasks,
    categories,
    sort,
    filter,
    loading: tasksLoading,
    error: tasksError,
    setSort,
    setFilter,
    create: createTask,
    update: updateTask,
    toggle,
    remove: removeTask,
  } = useTasks(selectedId)

  const [modalOpen, setModalOpen] = useState(false)
  const [editingTask, setEditingTask] = useState<Task | null>(null)

  const handleCreateWorkflow = (input: CreateWorkflowInput) => {
    void createWorkflow(input)
  }

  const handleUpdateWorkflow = (id: number, input: UpdateWorkflowInput) => {
    void updateWorkflow(id, input)
  }

  const handleRemoveWorkflow = (id: number) => {
    void removeWorkflow(id)
  }

  const handleSaveTask = (input: CreateTaskInput | UpdateTaskInput) => {
    if (editingTask !== null) {
      void updateTask(editingTask.id, input)
    } else {
      void createTask(input as CreateTaskInput)
    }
    setModalOpen(false)
    setEditingTask(null)
  }

  const closeTaskModal = () => {
    setModalOpen(false)
    setEditingTask(null)
  }

  return (
    <div className="app">
      <WorkflowSidebar
        workflows={workflows}
        selectedId={selectedId}
        onSelect={select}
        onCreate={handleCreateWorkflow}
        onUpdate={handleUpdateWorkflow}
        onRemove={handleRemoveWorkflow}
      />
      <main className="app-main">
        {workflowsError !== null && <ErrorBanner error={workflowsError} />}
        {workflowsLoading ? (
          <p className="status-text" role="status">
            Loading workflows…
          </p>
        ) : selectedId === null ? (
          <p className="empty-state">Select or create a workflow to get started.</p>
        ) : (
          <>
            {tasksError !== null && <ErrorBanner error={tasksError} />}
            <TaskToolbar
              sort={sort}
              filter={filter}
              categories={categories}
              onNewTask={() => {
                setEditingTask(null)
                setModalOpen(true)
              }}
              onSortChange={setSort}
              onFilterChange={setFilter}
            />
            {tasksLoading ? (
              <p className="status-text" role="status">
                Loading tasks…
              </p>
            ) : (
              <TaskList
                tasks={tasks}
                categories={categories}
                onToggle={toggle}
                onEdit={(task) => {
                  setEditingTask(task)
                  setModalOpen(true)
                }}
                onRemove={removeTask}
              />
            )}
          </>
        )}
      </main>
      <TaskModal
        open={modalOpen}
        task={editingTask}
        categories={categories}
        onSave={handleSaveTask}
        onClose={closeTaskModal}
      />
    </div>
  )
}
