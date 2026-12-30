import { describe, expect, it } from 'vitest'
import { createMockApi, mockAdapter } from '@/api/mockAdapter'
import type { TaskSort } from '@/types'

const CREATED_ASC: TaskSort = { field: 'created', direction: 'asc' }
const ALL = { status: 'all' as const }

const ids = (rows: { id: number }[]): number[] => rows.map((row) => row.id)

describe('createMockApi seeded data', () => {
  it('lists the five seeded categories', async () => {
    const api = createMockApi()
    const categories = await api.listCategories()
    expect(categories.map((category) => category.name)).toEqual(['General', 'Urgent', 'Deep Work', 'Admin', 'Personal'])
    expect(categories.map((category) => category.id)).toEqual([1, 2, 3, 4, 5])
  })

  it('lists the seeded workflows', async () => {
    const api = createMockApi()
    const workflows = await api.listWorkflows()
    expect(workflows.map((workflow) => workflow.name)).toEqual(['Product Launch', 'Home Renovation', 'Learning Rust'])
    expect(workflows.map((workflow) => workflow.position)).toEqual([0, 1, 2])
  })

  it('seeds identical data for every instance', async () => {
    const first = createMockApi()
    const second = createMockApi()
    expect(await first.listTasks(1, CREATED_ASC, ALL)).toEqual(await second.listTasks(1, CREATED_ASC, ALL))
    const createdFirst = await first.createWorkflow({ name: 'Same' })
    const createdSecond = await second.createWorkflow({ name: 'Same' })
    expect(createdFirst).toEqual(createdSecond)
  })

  it('returns copies so callers cannot corrupt the store', async () => {
    const api = createMockApi()
    const first = await api.listWorkflows()
    const second = await api.listWorkflows()
    expect(first).toEqual(second)
    expect(first).not.toBe(second)
    expect(first[0]).not.toBe(second[0])
  })
})

describe('createMockApi workflows', () => {
  it('creates a workflow with deterministic ids and defaults', async () => {
    const api = createMockApi()
    const created = await api.createWorkflow({ name: 'Garden' })
    expect(created).toMatchObject({ id: 4, name: 'Garden', color: null, position: 0 })
    expect(created.createdAt).toBe(created.updatedAt)
    const workflows = await api.listWorkflows()
    expect(workflows).toHaveLength(4)
    expect(ids(workflows)).toContain(4)
  })

  it('rejects blank workflow names without mutating the store', async () => {
    const api = createMockApi()
    await expect(api.createWorkflow({ name: '   ' })).rejects.toEqual({
      code: 'VALIDATION',
      message: 'Workflow name is required',
    })
    expect(await api.listWorkflows()).toHaveLength(3)
  })

  it('updates workflow metadata and bumps updatedAt', async () => {
    const api = createMockApi()
    const updated = await api.updateWorkflow(1, { name: 'Launch v2', color: null, position: 5 })
    expect(updated).toMatchObject({ id: 1, name: 'Launch v2', color: null, position: 5 })
    expect(updated.updatedAt).toBeGreaterThan(updated.createdAt)
  })

  it('keeps fields untouched when an update omits them', async () => {
    const api = createMockApi()
    const updated = await api.updateWorkflow(1, { name: 'Launch v2' })
    expect(updated.color).toBe('#6366f1')
    expect(updated.position).toBe(0)
  })

  it('rejects updates for unknown workflows and blank names', async () => {
    const api = createMockApi()
    await expect(api.updateWorkflow(99, { name: 'x' })).rejects.toMatchObject({ code: 'NOT_FOUND' })
    await expect(api.updateWorkflow(1, { name: '' })).rejects.toMatchObject({ code: 'VALIDATION' })
  })

  it('deletes a workflow and cascade-deletes its tasks', async () => {
    const api = createMockApi()
    await api.deleteWorkflow(1)
    expect(ids(await api.listWorkflows())).toEqual([2, 3])
    expect(await api.listTasks(1, CREATED_ASC, ALL)).toEqual([])
    expect(await api.listTasks(2, CREATED_ASC, ALL)).toHaveLength(2)
  })

  it('rejects deleting an unknown workflow', async () => {
    const api = createMockApi()
    await expect(api.deleteWorkflow(99)).rejects.toMatchObject({ code: 'NOT_FOUND' })
  })
})

describe('createMockApi task sorting', () => {
  it('sorts by due date with nulls always last', async () => {
    const api = createMockApi()
    const asc = await api.listTasks(1, { field: 'due_date', direction: 'asc' }, ALL)
    expect(ids(asc)).toEqual([1, 4, 3, 2])
    const desc = await api.listTasks(1, { field: 'due_date', direction: 'desc' }, ALL)
    expect(ids(desc)).toEqual([3, 1, 4, 2])
  })

  it('sorts by category name', async () => {
    const api = createMockApi()
    const asc = await api.listTasks(1, { field: 'category', direction: 'asc' }, ALL)
    expect(ids(asc)).toEqual([2, 3, 4, 1])
    const desc = await api.listTasks(1, { field: 'category', direction: 'desc' }, ALL)
    expect(ids(desc)).toEqual([1, 4, 3, 2])
  })

  it('sorts by completion status with incomplete first on asc', async () => {
    const api = createMockApi()
    const asc = await api.listTasks(1, { field: 'status', direction: 'asc' }, ALL)
    expect(ids(asc)).toEqual([1, 2, 4, 3])
    const desc = await api.listTasks(1, { field: 'status', direction: 'desc' }, ALL)
    expect(ids(desc)).toEqual([3, 1, 2, 4])
  })

  it('sorts by topic case-insensitively', async () => {
    const api = createMockApi()
    const asc = await api.listTasks(1, { field: 'topic', direction: 'asc' }, ALL)
    expect(ids(asc)).toEqual([3, 2, 4, 1])
    const desc = await api.listTasks(1, { field: 'topic', direction: 'desc' }, ALL)
    expect(ids(desc)).toEqual([1, 4, 2, 3])
  })

  it('sorts by created date', async () => {
    const api = createMockApi()
    const asc = await api.listTasks(1, CREATED_ASC, ALL)
    expect(ids(asc)).toEqual([1, 2, 3, 4])
    const desc = await api.listTasks(1, { field: 'created', direction: 'desc' }, ALL)
    expect(ids(desc)).toEqual([4, 3, 2, 1])
  })
})

describe('createMockApi task filtering', () => {
  it('filters by status', async () => {
    const api = createMockApi()
    expect(ids(await api.listTasks(1, CREATED_ASC, { status: 'active' }))).toEqual([1, 2, 4])
    expect(ids(await api.listTasks(1, CREATED_ASC, { status: 'completed' }))).toEqual([3])
  })

  it('filters by category', async () => {
    const api = createMockApi()
    expect(ids(await api.listTasks(1, CREATED_ASC, { status: 'all', categoryId: 4 }))).toEqual([2])
    expect(ids(await api.listTasks(1, CREATED_ASC, { status: 'all', categoryId: null }))).toEqual([1, 2, 3, 4])
  })

  it('combines filter with sort', async () => {
    const api = createMockApi()
    const rows = await api.listTasks(1, { field: 'topic', direction: 'asc' }, { status: 'active' })
    expect(ids(rows)).toEqual([2, 4, 1])
  })

  it('returns an empty list for an unknown workflow', async () => {
    const api = createMockApi()
    expect(await api.listTasks(99, CREATED_ASC, ALL)).toEqual([])
  })
})

describe('createMockApi task mutations', () => {
  it('creates a task with defaults and lists it', async () => {
    const api = createMockApi()
    const created = await api.createTask(1, { topic: 'Send invites', categoryId: 2 })
    expect(created).toMatchObject({
      id: 8,
      workflowId: 1,
      topic: 'Send invites',
      description: '',
      dueAt: null,
      categoryId: 2,
      isCompleted: false,
    })
    expect(created.createdAt).toBe(created.updatedAt)
    expect(await api.listTasks(1, CREATED_ASC, ALL)).toHaveLength(5)
  })

  it('rejects task creation with a blank topic, unknown category, or unknown workflow', async () => {
    const api = createMockApi()
    await expect(api.createTask(1, { topic: '  ', categoryId: 2 })).rejects.toMatchObject({ code: 'VALIDATION' })
    await expect(api.createTask(1, { topic: 'T', categoryId: 99 })).rejects.toMatchObject({ code: 'VALIDATION' })
    await expect(api.createTask(99, { topic: 'T', categoryId: 2 })).rejects.toMatchObject({ code: 'NOT_FOUND' })
    expect(await api.listTasks(1, CREATED_ASC, ALL)).toHaveLength(4)
  })

  it('updates task fields partially', async () => {
    const api = createMockApi()
    const updated = await api.updateTask(1, { topic: 'Write launch post', dueAt: null })
    expect(updated).toMatchObject({ id: 1, topic: 'Write launch post', dueAt: null, description: 'Announce the launch date' })
    expect(updated.updatedAt).toBeGreaterThan(updated.createdAt)
  })

  it('rejects task updates for unknown ids and unknown categories', async () => {
    const api = createMockApi()
    await expect(api.updateTask(99, { topic: 'x' })).rejects.toMatchObject({ code: 'NOT_FOUND' })
    await expect(api.updateTask(1, { topic: '' })).rejects.toMatchObject({ code: 'VALIDATION' })
    await expect(api.updateTask(1, { categoryId: 99 })).rejects.toMatchObject({ code: 'VALIDATION' })
  })

  it('toggles completion and bumps updatedAt', async () => {
    const api = createMockApi()
    const toggled = await api.setTaskCompleted(1, true)
    expect(toggled.isCompleted).toBe(true)
    expect(toggled.updatedAt).toBeGreaterThan(toggled.createdAt)
    expect((await api.listTasks(1, CREATED_ASC, { status: 'completed' })).map((task) => task.id)).toContain(1)
    const back = await api.setTaskCompleted(1, false)
    expect(back.isCompleted).toBe(false)
  })

  it('rejects toggling an unknown task', async () => {
    const api = createMockApi()
    await expect(api.setTaskCompleted(99, true)).rejects.toMatchObject({ code: 'NOT_FOUND' })
  })

  it('deletes a task', async () => {
    const api = createMockApi()
    await api.deleteTask(2)
    expect(ids(await api.listTasks(1, CREATED_ASC, ALL))).toEqual([1, 3, 4])
    await expect(api.deleteTask(2)).rejects.toMatchObject({ code: 'NOT_FOUND' })
  })

  it('resolves vacuumDatabase', async () => {
    const api = createMockApi()
    await expect(api.vacuumDatabase()).resolves.toBeUndefined()
  })

  it('exposes the shared mockAdapter baseline export', () => {
    expect(mockAdapter).toBeDefined()
  })
})
