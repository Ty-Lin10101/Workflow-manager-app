import type { WorkflowApi } from './WorkflowApi'

export const tauriAdapter: WorkflowApi = {
  listWorkflows() {
    throw new Error('Phase 1 stub')
  },
  createWorkflow(_input) {
    throw new Error('Phase 1 stub')
  },
  updateWorkflow(_id, _input) {
    throw new Error('Phase 1 stub')
  },
  deleteWorkflow(_id) {
    throw new Error('Phase 1 stub')
  },
  listTasks(_workflowId, _sort, _filter) {
    throw new Error('Phase 1 stub')
  },
  createTask(_workflowId, _input) {
    throw new Error('Phase 1 stub')
  },
  updateTask(_id, _input) {
    throw new Error('Phase 1 stub')
  },
  setTaskCompleted(_id, _isCompleted) {
    throw new Error('Phase 1 stub')
  },
  deleteTask(_id) {
    throw new Error('Phase 1 stub')
  },
  listCategories() {
    throw new Error('Phase 1 stub')
  },
  vacuumDatabase() {
    throw new Error('Phase 1 stub')
  },
}
