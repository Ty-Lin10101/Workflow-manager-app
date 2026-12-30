import type { WorkflowApi } from './WorkflowApi'

export const mockAdapter: WorkflowApi = {
  listWorkflows() {
    return Promise.resolve([])
  },
  createWorkflow(_input) {
    return Promise.reject(new Error('Phase 1 stub'))
  },
  updateWorkflow(_id, _input) {
    return Promise.reject(new Error('Phase 1 stub'))
  },
  deleteWorkflow(_id) {
    return Promise.reject(new Error('Phase 1 stub'))
  },
  listTasks(_workflowId, _sort, _filter) {
    return Promise.resolve([])
  },
  createTask(_workflowId, _input) {
    return Promise.reject(new Error('Phase 1 stub'))
  },
  updateTask(_id, _input) {
    return Promise.reject(new Error('Phase 1 stub'))
  },
  setTaskCompleted(_id, _isCompleted) {
    return Promise.reject(new Error('Phase 1 stub'))
  },
  deleteTask(_id) {
    return Promise.reject(new Error('Phase 1 stub'))
  },
  listCategories() {
    return Promise.resolve([])
  },
  vacuumDatabase() {
    return Promise.resolve()
  },
}
