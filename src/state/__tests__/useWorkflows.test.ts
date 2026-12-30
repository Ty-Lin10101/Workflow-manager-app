import { act, renderHook, waitFor } from '@testing-library/react'
import { beforeEach, describe, expect, it } from 'vitest'
import { createMockApi, setApi } from '@/api'
import type { WorkflowApi } from '@/api/WorkflowApi'
import { useWorkflows } from '@/state/useWorkflows'
import type { UseWorkflowsResult } from '@/state/useWorkflows'

function useWorkflowsHarness(): UseWorkflowsResult {
  return useWorkflows()
}

describe('useWorkflows', () => {
  beforeEach(() => {
    setApi(createMockApi())
  })

  it('loads workflows and clears the loading flag', async () => {
    const { result } = renderHook(useWorkflowsHarness)
    expect(result.current.loading).toBe(true)
    await waitFor(() => expect(result.current.loading).toBe(false))
    expect(result.current.workflows.map((workflow) => workflow.id)).toEqual([1, 2, 3])
    expect(result.current.selectedId).toBeNull()
    expect(result.current.error).toBeNull()
  })

  it('tracks the selected workflow id', async () => {
    const { result } = renderHook(useWorkflowsHarness)
    await waitFor(() => expect(result.current.loading).toBe(false))
    act(() => result.current.select(2))
    expect(result.current.selectedId).toBe(2)
    act(() => result.current.select(null))
    expect(result.current.selectedId).toBeNull()
  })

  it('refetches after create', async () => {
    const { result } = renderHook(useWorkflowsHarness)
    await waitFor(() => expect(result.current.loading).toBe(false))
    await act(async () => {
      await result.current.create({ name: 'Garden', color: '#22c55e' })
    })
    expect(result.current.workflows).toHaveLength(4)
    expect(result.current.workflows.map((workflow) => workflow.name)).toContain('Garden')
    expect(result.current.error).toBeNull()
  })

  it('refetches after update', async () => {
    const { result } = renderHook(useWorkflowsHarness)
    await waitFor(() => expect(result.current.loading).toBe(false))
    await act(async () => {
      await result.current.update(1, { name: 'Launch v2' })
    })
    expect(result.current.workflows.find((workflow) => workflow.id === 1)?.name).toBe('Launch v2')
  })

  it('refetches after remove and clears the selection when it pointed at the removed workflow', async () => {
    const { result } = renderHook(useWorkflowsHarness)
    await waitFor(() => expect(result.current.loading).toBe(false))
    act(() => result.current.select(2))
    await act(async () => {
      await result.current.remove(2)
    })
    expect(result.current.workflows.map((workflow) => workflow.id)).toEqual([1, 3])
    expect(result.current.selectedId).toBeNull()
  })

  it('keeps the selection when another workflow is removed', async () => {
    const { result } = renderHook(useWorkflowsHarness)
    await waitFor(() => expect(result.current.loading).toBe(false))
    act(() => result.current.select(1))
    await act(async () => {
      await result.current.remove(3)
    })
    expect(result.current.selectedId).toBe(1)
  })

  it('rejects failed mutations and surfaces the error state', async () => {
    const { result } = renderHook(useWorkflowsHarness)
    await waitFor(() => expect(result.current.loading).toBe(false))
    await act(async () => {
      await expect(result.current.create({ name: '   ' })).rejects.toEqual({
        code: 'VALIDATION',
        message: 'Workflow name is required',
      })
    })
    expect(result.current.error?.code).toBe('VALIDATION')
    expect(result.current.workflows).toHaveLength(3)
  })

  it('surfaces list failures as ApiError state', async () => {
    const api: WorkflowApi = {
      ...createMockApi(),
      listWorkflows: () => Promise.reject({ code: 'DB', message: 'database is locked' }),
    }
    setApi(api)
    const { result } = renderHook(useWorkflowsHarness)
    await waitFor(() => expect(result.current.error?.code).toBe('DB'))
    expect(result.current.loading).toBe(false)
  })

  it('normalizes unexpected failures to INTERNAL', async () => {
    const api: WorkflowApi = { ...createMockApi(), listWorkflows: () => Promise.reject('boom') }
    setApi(api)
    const { result } = renderHook(useWorkflowsHarness)
    await waitFor(() => expect(result.current.error).toEqual({ code: 'INTERNAL', message: 'boom' }))
  })
})
