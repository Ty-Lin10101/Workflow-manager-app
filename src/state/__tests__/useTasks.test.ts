import { act, renderHook, waitFor } from '@testing-library/react'
import { beforeEach, describe, expect, it } from 'vitest'
import { createMockApi, setApi } from '@/api'
import type { WorkflowApi } from '@/api/WorkflowApi'
import { useTasks } from '@/state/useTasks'
import type { UseTasksResult } from '@/state/useTasks'

function useTasksHarness(selectedWorkflowId: number | null): UseTasksResult {
  return useTasks(selectedWorkflowId)
}

const ids = (rows: { id: number }[]): number[] => rows.map((row) => row.id)

describe('useTasks', () => {
  beforeEach(() => {
    setApi(createMockApi())
  })

  it('loads tasks and categories for the selected workflow with the default query', async () => {
    const { result } = renderHook(useTasksHarness, { initialProps: 1 })
    await waitFor(() => expect(result.current.loading).toBe(false))
    expect(ids(result.current.tasks)).toEqual([4, 3, 2, 1])
    expect(result.current.sort).toEqual({ field: 'created', direction: 'desc' })
    expect(result.current.filter).toEqual({ status: 'all' })
    expect(result.current.categories.map((category) => category.name)).toEqual([
      'General',
      'Urgent',
      'Deep Work',
      'Admin',
      'Personal',
    ])
    expect(result.current.error).toBeNull()
  })

  it('clears tasks when the selection becomes null and refetches when it returns', async () => {
    const { result, rerender } = renderHook(useTasksHarness, { initialProps: 1 as number | null })
    await waitFor(() => expect(result.current.tasks).toHaveLength(4))
    rerender(null)
    await waitFor(() => expect(result.current.tasks).toHaveLength(0))
    expect(result.current.loading).toBe(false)
    rerender(2)
    await waitFor(() => expect(ids(result.current.tasks)).toEqual([6, 5]))
  })

  it('refetches with the active sort query', async () => {
    const { result } = renderHook(useTasksHarness, { initialProps: 1 })
    await waitFor(() => expect(result.current.loading).toBe(false))
    act(() => result.current.setSort({ field: 'due_date', direction: 'asc' }))
    await waitFor(() => expect(ids(result.current.tasks)).toEqual([1, 4, 3, 2]))
    act(() => result.current.setSort({ field: 'due_date', direction: 'desc' }))
    await waitFor(() => expect(ids(result.current.tasks)).toEqual([3, 1, 4, 2]))
  })

  it('refetches with the active filter query and combines it with the sort', async () => {
    const { result } = renderHook(useTasksHarness, { initialProps: 1 })
    await waitFor(() => expect(result.current.loading).toBe(false))
    act(() => result.current.setSort({ field: 'topic', direction: 'asc' }))
    act(() => result.current.setFilter({ status: 'active' }))
    await waitFor(() => expect(ids(result.current.tasks)).toEqual([2, 4, 1]))
    act(() => result.current.setFilter({ status: 'completed' }))
    await waitFor(() => expect(ids(result.current.tasks)).toEqual([3]))
    act(() => result.current.setFilter({ status: 'active', categoryId: 4 }))
    await waitFor(() => expect(ids(result.current.tasks)).toEqual([2]))
  })

  it('creates a task and refetches the list', async () => {
    const { result } = renderHook(useTasksHarness, { initialProps: 1 })
    await waitFor(() => expect(result.current.loading).toBe(false))
    await act(async () => {
      await result.current.create({ topic: 'Send invites', description: 'v1 list', dueAt: 100, categoryId: 2 })
    })
    expect(result.current.tasks).toHaveLength(5)
    expect(result.current.tasks.find((task) => task.topic === 'Send invites')).toMatchObject({
      categoryId: 2,
      dueAt: 100,
      description: 'v1 list',
      isCompleted: false,
    })
    expect(result.current.error).toBeNull()
  })

  it('rejects create when no workflow is selected', async () => {
    const { result } = renderHook(useTasksHarness, { initialProps: null })
    await act(async () => {
      await expect(result.current.create({ topic: 'x', categoryId: 1 })).rejects.toMatchObject({ code: 'VALIDATION' })
    })
    expect(result.current.error?.code).toBe('VALIDATION')
  })

  it('updates a task and refetches the list', async () => {
    const { result } = renderHook(useTasksHarness, { initialProps: 1 })
    await waitFor(() => expect(result.current.loading).toBe(false))
    await act(async () => {
      await result.current.update(2, { topic: 'draft v2 budget' })
    })
    expect(result.current.tasks.find((task) => task.id === 2)?.topic).toBe('draft v2 budget')
  })

  it('toggles completion and refetches the list', async () => {
    const { result } = renderHook(useTasksHarness, { initialProps: 1 })
    await waitFor(() => expect(result.current.loading).toBe(false))
    await act(async () => {
      await result.current.toggle(1, true)
    })
    expect(result.current.tasks.find((task) => task.id === 1)?.isCompleted).toBe(true)
    act(() => result.current.setFilter({ status: 'completed' }))
    await waitFor(() => expect(ids(result.current.tasks)).toEqual([3, 1]))
    await act(async () => {
      await result.current.toggle(1, false)
    })
    expect(result.current.tasks.find((task) => task.id === 1)).toBeUndefined()
  })

  it('removes a task and refetches the list', async () => {
    const { result } = renderHook(useTasksHarness, { initialProps: 1 })
    await waitFor(() => expect(result.current.loading).toBe(false))
    await act(async () => {
      await result.current.remove(2)
    })
    expect(result.current.tasks.find((task) => task.id === 2)).toBeUndefined()
    expect(result.current.tasks).toHaveLength(3)
  })

  it('rejects failed mutations and surfaces the error state', async () => {
    const { result } = renderHook(useTasksHarness, { initialProps: 1 })
    await waitFor(() => expect(result.current.loading).toBe(false))
    await act(async () => {
      await expect(result.current.update(999, { topic: 'x' })).rejects.toMatchObject({ code: 'NOT_FOUND' })
    })
    expect(result.current.error?.code).toBe('NOT_FOUND')
    expect(result.current.tasks).toHaveLength(4)
  })

  it('surfaces list failures as ApiError state', async () => {
    const api: WorkflowApi = {
      ...createMockApi(),
      listTasks: () => Promise.reject({ code: 'DB', message: 'busy' }),
    }
    setApi(api)
    const { result } = renderHook(useTasksHarness, { initialProps: 1 })
    await waitFor(() => expect(result.current.error?.code).toBe('DB'))
    expect(result.current.loading).toBe(false)
  })
})
