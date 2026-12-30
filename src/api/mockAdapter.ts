import type {
  ApiError,
  Category,
  Task,
  TaskFilter,
  TaskSort,
  Workflow,
} from '@/types'
import type { WorkflowApi } from './WorkflowApi'

const SEED_TIME = 1735689600000
const DAY = 86400000
const CLOCK_START = SEED_TIME + 10 * DAY

const CATEGORIES: Category[] = [
  { id: 1, name: 'General' },
  { id: 2, name: 'Urgent' },
  { id: 3, name: 'Deep Work' },
  { id: 4, name: 'Admin' },
  { id: 5, name: 'Personal' },
]

function validation(message: string): ApiError {
  return { code: 'VALIDATION', message }
}

function notFound(message: string): ApiError {
  return { code: 'NOT_FOUND', message }
}

function isBlank(value: string): boolean {
  return value.trim().length === 0
}

function compareCaseInsensitive(left: string, right: string): number {
  const a = left.toLowerCase()
  const b = right.toLowerCase()
  if (a < b) return -1
  if (a > b) return 1
  return 0
}

function compareTasks(a: Task, b: Task, sort: TaskSort, categoryNames: Map<number, string>): number {
  const flip = sort.direction === 'desc' ? -1 : 1
  switch (sort.field) {
    case 'due_date': {
      if (a.dueAt === null && b.dueAt === null) return 0
      if (a.dueAt === null) return 1
      if (b.dueAt === null) return -1
      return (a.dueAt - b.dueAt) * flip
    }
    case 'category': {
      const aName = categoryNames.get(a.categoryId) ?? ''
      const bName = categoryNames.get(b.categoryId) ?? ''
      return compareCaseInsensitive(aName, bName) * flip
    }
    case 'status': {
      const aStatus = a.isCompleted ? 1 : 0
      const bStatus = b.isCompleted ? 1 : 0
      return (aStatus - bStatus) * flip
    }
    case 'topic': {
      return compareCaseInsensitive(a.topic, b.topic) * flip
    }
    case 'created': {
      return (a.createdAt - b.createdAt) * flip
    }
    default:
      return 0
  }
}

function matchesFilter(task: Task, filter: TaskFilter): boolean {
  if (filter.status === 'active' && task.isCompleted) return false
  if (filter.status === 'completed' && !task.isCompleted) return false
  if (filter.categoryId !== null && filter.categoryId !== undefined && task.categoryId !== filter.categoryId) {
    return false
  }
  return true
}

function copyWorkflow(workflow: Workflow): Workflow {
  return { ...workflow }
}

function copyTask(task: Task): Task {
  return { ...task }
}

export function createMockApi(): WorkflowApi {
  const categoryIds = new Set(CATEGORIES.map((category) => category.id))
  const categoryNames = new Map(CATEGORIES.map((category) => [category.id, category.name]))

  const workflows: Workflow[] = [
    { id: 1, name: 'Product Launch', color: '#6366f1', position: 0, createdAt: SEED_TIME, updatedAt: SEED_TIME },
    { id: 2, name: 'Home Renovation', color: '#0ea5e9', position: 1, createdAt: SEED_TIME + 1000, updatedAt: SEED_TIME + 1000 },
    { id: 3, name: 'Learning Rust', color: null, position: 2, createdAt: SEED_TIME + 2000, updatedAt: SEED_TIME + 2000 },
  ]

  const tasks: Task[] = [
    {
      id: 1,
      workflowId: 1,
      topic: 'Write press release',
      description: 'Announce the launch date',
      dueAt: SEED_TIME + DAY,
      categoryId: 2,
      isCompleted: false,
      createdAt: SEED_TIME + 3000,
      updatedAt: SEED_TIME + 3000,
    },
    {
      id: 2,
      workflowId: 1,
      topic: 'draft budget',
      description: '',
      dueAt: null,
      categoryId: 4,
      isCompleted: false,
      createdAt: SEED_TIME + 3100,
      updatedAt: SEED_TIME + 3100,
    },
    {
      id: 3,
      workflowId: 1,
      topic: 'Book venue',
      description: 'Downtown space',
      dueAt: SEED_TIME + 2 * DAY,
      categoryId: 3,
      isCompleted: true,
      createdAt: SEED_TIME + 3200,
      updatedAt: SEED_TIME + 4000,
    },
    {
      id: 4,
      workflowId: 1,
      topic: 'Order swag',
      description: '',
      dueAt: SEED_TIME + DAY,
      categoryId: 5,
      isCompleted: false,
      createdAt: SEED_TIME + 3300,
      updatedAt: SEED_TIME + 3300,
    },
    {
      id: 5,
      workflowId: 2,
      topic: 'Pick paint colors',
      description: 'For the living room',
      dueAt: SEED_TIME + 3 * DAY,
      categoryId: 1,
      isCompleted: false,
      createdAt: SEED_TIME + 3400,
      updatedAt: SEED_TIME + 3400,
    },
    {
      id: 6,
      workflowId: 2,
      topic: 'Call contractor',
      description: '',
      dueAt: null,
      categoryId: 2,
      isCompleted: true,
      createdAt: SEED_TIME + 3500,
      updatedAt: SEED_TIME + 3800,
    },
    {
      id: 7,
      workflowId: 3,
      topic: 'Read the Rust book',
      description: 'Chapter on lifetimes',
      dueAt: null,
      categoryId: 3,
      isCompleted: false,
      createdAt: SEED_TIME + 3600,
      updatedAt: SEED_TIME + 3600,
    },
  ]

  let nextWorkflowId = 4
  let nextTaskId = 8
  let clock = CLOCK_START

  const nextTimestamp = (): number => {
    clock += 1000
    return clock
  }

  const requireWorkflow = (id: number): Workflow => {
    const workflow = workflows.find((candidate) => candidate.id === id)
    if (workflow === undefined) {
      throw notFound('Workflow not found')
    }
    return workflow
  }

  const requireTask = (id: number): Task => {
    const task = tasks.find((candidate) => candidate.id === id)
    if (task === undefined) {
      throw notFound('Task not found')
    }
    return task
  }

  const api: WorkflowApi = {
    listWorkflows() {
      return Promise.resolve(workflows.map(copyWorkflow))
    },

    async createWorkflow(input) {
      if (isBlank(input.name)) {
        throw validation('Workflow name is required')
      }
      const now = nextTimestamp()
      const workflow: Workflow = {
        id: nextWorkflowId++,
        name: input.name,
        color: input.color ?? null,
        position: input.position ?? 0,
        createdAt: now,
        updatedAt: now,
      }
      workflows.push(workflow)
      return copyWorkflow(workflow)
    },

    async updateWorkflow(id, input) {
      const workflow = requireWorkflow(id)
      if (input.name !== undefined) {
        if (isBlank(input.name)) {
          throw validation('Workflow name is required')
        }
        workflow.name = input.name
      }
      if (input.color !== undefined) {
        workflow.color = input.color
      }
      if (input.position !== undefined) {
        workflow.position = input.position
      }
      workflow.updatedAt = nextTimestamp()
      return copyWorkflow(workflow)
    },

    async deleteWorkflow(id) {
      const index = workflows.findIndex((candidate) => candidate.id === id)
      if (index === -1) {
        throw notFound('Workflow not found')
      }
      workflows.splice(index, 1)
      for (let taskIndex = tasks.length - 1; taskIndex >= 0; taskIndex -= 1) {
        if (tasks[taskIndex].workflowId === id) {
          tasks.splice(taskIndex, 1)
        }
      }
    },

    async listTasks(workflowId, sort, filter) {
      const visible = tasks.filter((task) => task.workflowId === workflowId && matchesFilter(task, filter))
      const sorted = visible.sort((a, b) => compareTasks(a, b, sort, categoryNames))
      return sorted.map(copyTask)
    },

    async createTask(workflowId, input) {
      requireWorkflow(workflowId)
      if (isBlank(input.topic)) {
        throw validation('Task topic is required')
      }
      if (!categoryIds.has(input.categoryId)) {
        throw validation('Unknown category')
      }
      const now = nextTimestamp()
      const task: Task = {
        id: nextTaskId++,
        workflowId,
        topic: input.topic,
        description: input.description ?? '',
        dueAt: input.dueAt ?? null,
        categoryId: input.categoryId,
        isCompleted: false,
        createdAt: now,
        updatedAt: now,
      }
      tasks.push(task)
      return copyTask(task)
    },

    async updateTask(id, input) {
      const task = requireTask(id)
      if (input.topic !== undefined) {
        if (isBlank(input.topic)) {
          throw validation('Task topic is required')
        }
        task.topic = input.topic
      }
      if (input.description !== undefined) {
        task.description = input.description
      }
      if (input.dueAt !== undefined) {
        task.dueAt = input.dueAt
      }
      if (input.categoryId !== undefined) {
        if (!categoryIds.has(input.categoryId)) {
          throw validation('Unknown category')
        }
        task.categoryId = input.categoryId
      }
      task.updatedAt = nextTimestamp()
      return copyTask(task)
    },

    async setTaskCompleted(id, isCompleted) {
      const task = requireTask(id)
      task.isCompleted = isCompleted
      task.updatedAt = nextTimestamp()
      return copyTask(task)
    },

    async deleteTask(id) {
      const index = tasks.findIndex((candidate) => candidate.id === id)
      if (index === -1) {
        throw notFound('Task not found')
      }
      tasks.splice(index, 1)
    },

    listCategories() {
      return Promise.resolve(CATEGORIES.map((category) => ({ ...category })))
    },

    async vacuumDatabase() {
      return Promise.resolve()
    },
  }

  return api
}

export const mockAdapter: WorkflowApi = createMockApi()
