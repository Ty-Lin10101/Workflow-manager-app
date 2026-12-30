import { afterEach, describe, expect, it, vi } from 'vitest'
import { tauriAdapter } from '@/api/tauriAdapter'
import type { Workflow } from '@/types'

type InternalsWindow = { __TAURI_INTERNALS__?: { invoke: unknown } }

function stubInvoke(impl?: (command: string, args?: Record<string, unknown>) => unknown) {
  const invoke = vi.fn(impl)
  ;(window as unknown as InternalsWindow).__TAURI_INTERNALS__ = { invoke }
  return invoke
}

function clearInvoke() {
  delete (window as unknown as InternalsWindow).__TAURI_INTERNALS__
}

const WORKFLOW: Workflow = {
  id: 1,
  name: 'Product Launch',
  color: null,
  position: 0,
  createdAt: 1735689600000,
  updatedAt: 1735689600000,
}

describe('tauriAdapter', () => {
  afterEach(clearInvoke)

  it('sends every IPC command with its contract payload', async () => {
    const invoke = stubInvoke(() => Promise.resolve(null))
    await tauriAdapter.listWorkflows()
    await tauriAdapter.createWorkflow({ name: 'Focus', color: '#111111', position: 3 })
    await tauriAdapter.updateWorkflow(2, { name: 'Renamed' })
    await tauriAdapter.deleteWorkflow(2)
    await tauriAdapter.listTasks(1, { field: 'topic', direction: 'desc' }, { status: 'all' })
    await tauriAdapter.createTask(1, { topic: 'T', description: 'd', dueAt: 5, categoryId: 2 })
    await tauriAdapter.updateTask(3, { topic: 'U', dueAt: null })
    await tauriAdapter.setTaskCompleted(4, true)
    await tauriAdapter.deleteTask(4)
    await tauriAdapter.listCategories()
    await tauriAdapter.vacuumDatabase()

    expect(invoke.mock.calls.map((call) => call[0])).toEqual([
      'list_workflows',
      'create_workflow',
      'update_workflow',
      'delete_workflow',
      'list_tasks',
      'create_task',
      'update_task',
      'set_task_completed',
      'delete_task',
      'list_categories',
      'vacuum_database',
    ])
    expect(invoke.mock.calls[0]?.[1]).toEqual({})
    expect(invoke.mock.calls[1]?.[1]).toEqual({ name: 'Focus', color: '#111111', position: 3 })
    expect(invoke.mock.calls[2]?.[1]).toEqual({ id: 2, name: 'Renamed' })
    expect(invoke.mock.calls[3]?.[1]).toEqual({ id: 2 })
    expect(invoke.mock.calls[4]?.[1]).toEqual({
      workflowId: 1,
      sort: { field: 'topic', direction: 'desc' },
      filter: { status: 'all' },
    })
    expect(invoke.mock.calls[5]?.[1]).toEqual({
      workflowId: 1,
      topic: 'T',
      description: 'd',
      dueAt: 5,
      categoryId: 2,
    })
    expect(invoke.mock.calls[6]?.[1]).toEqual({ id: 3, topic: 'U', dueAt: null })
    expect(invoke.mock.calls[7]?.[1]).toEqual({ id: 4, isCompleted: true })
    expect(invoke.mock.calls[8]?.[1]).toEqual({ id: 4 })
    expect(invoke.mock.calls[9]?.[1]).toEqual({})
    expect(invoke.mock.calls[10]?.[1]).toEqual({})
  })

  it('resolves with the value returned by invoke', async () => {
    stubInvoke(() => Promise.resolve([WORKFLOW]))
    await expect(tauriAdapter.listWorkflows()).resolves.toEqual([WORKFLOW])
  })

  it('rejects with the ApiError DTO thrown by the backend', async () => {
    stubInvoke(() => Promise.reject({ code: 'NOT_FOUND', message: 'workflow 9 missing' }))
    await expect(tauriAdapter.deleteWorkflow(9)).rejects.toEqual({
      code: 'NOT_FOUND',
      message: 'workflow 9 missing',
    })
  })

  it('maps unknown thrown values to INTERNAL', async () => {
    stubInvoke(() => Promise.reject('filesystem error'))
    await expect(tauriAdapter.listWorkflows()).rejects.toEqual({
      code: 'INTERNAL',
      message: 'filesystem error',
    })
  })

  it('maps a missing Tauri runtime to INTERNAL', async () => {
    clearInvoke()
    await expect(tauriAdapter.listWorkflows()).rejects.toMatchObject({ code: 'INTERNAL' })
  })
})
