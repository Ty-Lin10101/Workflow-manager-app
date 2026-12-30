import type {
  Category,
  CreateTaskInput,
  CreateWorkflowInput,
  Task,
  TaskFilter,
  TaskSort,
  UpdateTaskInput,
  UpdateWorkflowInput,
  Workflow,
} from '@/types'

export interface WorkflowApi {
  listWorkflows(): Promise<Workflow[]>
  createWorkflow(input: CreateWorkflowInput): Promise<Workflow>
  updateWorkflow(id: number, input: UpdateWorkflowInput): Promise<Workflow>
  deleteWorkflow(id: number): Promise<void>
  listTasks(workflowId: number, sort: TaskSort, filter: TaskFilter): Promise<Task[]>
  createTask(workflowId: number, input: CreateTaskInput): Promise<Task>
  updateTask(id: number, input: UpdateTaskInput): Promise<Task>
  setTaskCompleted(id: number, isCompleted: boolean): Promise<Task>
  deleteTask(id: number): Promise<void>
  listCategories(): Promise<Category[]>
  vacuumDatabase(): Promise<void>
}
