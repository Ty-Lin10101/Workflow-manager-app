import { invoke } from '@tauri-apps/api/core'
import type { Category, Task, Workflow } from '@/types'
import { toApiError } from './error'
import type { WorkflowApi } from './WorkflowApi'

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args)
  } catch (thrown) {
    throw toApiError(thrown)
  }
}

export const tauriAdapter: WorkflowApi = {
  listWorkflows() {
    return call<Workflow[]>('list_workflows')
  },
  createWorkflow(input) {
    return call<Workflow>('create_workflow', { ...input })
  },
  updateWorkflow(id, input) {
    return call<Workflow>('update_workflow', { id, ...input })
  },
  async deleteWorkflow(id) {
    await call<null>('delete_workflow', { id })
  },
  listTasks(workflowId, sort, filter) {
    return call<Task[]>('list_tasks', { workflowId, sort, filter })
  },
  createTask(workflowId, input) {
    return call<Task>('create_task', { workflowId, ...input })
  },
  updateTask(id, input) {
    return call<Task>('update_task', { id, ...input })
  },
  setTaskCompleted(id, isCompleted) {
    return call<Task>('set_task_completed', { id, isCompleted })
  },
  async deleteTask(id) {
    await call<null>('delete_task', { id })
  },
  listCategories() {
    return call<Category[]>('list_categories')
  },
  async vacuumDatabase() {
    await call<null>('vacuum_database')
  },
}
