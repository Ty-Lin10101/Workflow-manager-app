import { fireEvent, render, screen, within } from '@testing-library/react'
import { describe, expect, it, vi } from 'vitest'

import { TaskItem } from '@/components/TaskItem'
import type { Task } from '@/types'

const task: Task = {
  id: 7,
  workflowId: 1,
  topic: 'Write report',
  description: 'Quarterly summary',
  dueAt: 1767225600000,
  categoryId: 2,
  isCompleted: false,
  createdAt: 1700000000000,
  updatedAt: 1700000000000,
}

type TaskItemCallbacks = {
  onToggle?: (id: number, isCompleted: boolean) => void | Promise<void>
  onEdit?: (task: Task) => void
  onRemove?: (id: number) => void | Promise<void>
}

function renderTaskItem(overrides: { task?: Task } & TaskItemCallbacks = {}) {
  const onToggle = overrides.onToggle ?? vi.fn()
  const onEdit = overrides.onEdit ?? vi.fn()
  const onRemove = overrides.onRemove ?? vi.fn()
  render(
    <TaskItem
      task={overrides.task ?? task}
      categoryName="Urgent"
      onToggle={onToggle}
      onEdit={onEdit}
      onRemove={onRemove}
    />,
  )
  return { onToggle, onEdit, onRemove }
}

type RejectionWatcher = {
  on: (event: 'unhandledRejection', listener: (reason: unknown) => void) => void
  off: (event: 'unhandledRejection', listener: (reason: unknown) => void) => void
}

async function expectNoUnhandledRejection(action: () => void): Promise<void> {
  const watcher = (globalThis as unknown as { process: RejectionWatcher }).process
  const unhandled: unknown[] = []
  const listener = (reason: unknown): void => {
    unhandled.push(reason)
  }
  watcher.on('unhandledRejection', listener)
  try {
    action()
    await new Promise<void>((resolve) => {
      setTimeout(resolve, 0)
    })
  } finally {
    watcher.off('unhandledRejection', listener)
  }
  expect(unhandled).toEqual([])
}

describe('TaskItem', () => {
  it('renders topic, description, category chip and locale-formatted due date', () => {
    renderTaskItem()
    expect(screen.getByText('Write report')).toBeDefined()
    expect(screen.getByText('Quarterly summary')).toBeDefined()
    expect(screen.getByText('Urgent')).toBeDefined()
    expect(screen.getByText(`Due ${new Date(1767225600000).toLocaleString()}`)).toBeDefined()
  })

  it('toggles an incomplete task to completed', () => {
    const { onToggle } = renderTaskItem()
    fireEvent.click(screen.getByRole('checkbox'))
    expect(onToggle).toHaveBeenCalledTimes(1)
    expect(onToggle).toHaveBeenCalledWith(7, true)
  })

  it('toggles a completed task back to active', () => {
    const { onToggle } = renderTaskItem({ task: { ...task, isCompleted: true } })
    fireEvent.click(screen.getByRole('checkbox'))
    expect(onToggle).toHaveBeenCalledWith(7, false)
  })

  it('requires confirmation to delete an incomplete task', () => {
    const { onRemove } = renderTaskItem()
    fireEvent.click(screen.getByRole('button', { name: 'Delete task Write report' }))
    const dialog = screen.getByRole('dialog')
    expect(within(dialog).getByText(/is not completed yet/)).toBeDefined()
    fireEvent.click(within(dialog).getByRole('button', { name: 'Delete' }))
    expect(onRemove).toHaveBeenCalledWith(7)
    expect(screen.queryByRole('dialog')).toBeNull()
  })

  it('keeps an incomplete task when the confirmation is cancelled', () => {
    const { onRemove } = renderTaskItem()
    fireEvent.click(screen.getByRole('button', { name: 'Delete task Write report' }))
    fireEvent.click(screen.getByRole('button', { name: 'Cancel' }))
    expect(screen.queryByRole('dialog')).toBeNull()
    expect(onRemove).not.toHaveBeenCalled()
  })

  it('deletes a completed task without confirmation', () => {
    const { onRemove } = renderTaskItem({ task: { ...task, isCompleted: true } })
    fireEvent.click(screen.getByRole('button', { name: 'Delete task Write report' }))
    expect(screen.queryByRole('dialog')).toBeNull()
    expect(onRemove).toHaveBeenCalledWith(7)
  })

  it('opens editing with the full task', () => {
    const { onEdit } = renderTaskItem()
    fireEvent.click(screen.getByRole('button', { name: 'Edit task Write report' }))
    expect(onEdit).toHaveBeenCalledWith(task)
  })

  it('swallows a rejecting onToggle promise so the rejection never escapes the click path', async () => {
    const calls: Array<[number, boolean]> = []
    const onToggle = (id: number, isCompleted: boolean): Promise<void> => {
      calls.push([id, isCompleted])
      return Promise.reject(new Error('toggle failed'))
    }
    renderTaskItem({ onToggle })
    await expectNoUnhandledRejection(() => {
      fireEvent.click(screen.getByRole('checkbox'))
    })
    expect(calls).toEqual([[7, true]])
  })

  it('swallows a rejecting onRemove promise for a completed task', async () => {
    const calls: number[] = []
    const onRemove = (id: number): Promise<void> => {
      calls.push(id)
      return Promise.reject(new Error('remove failed'))
    }
    renderTaskItem({ task: { ...task, isCompleted: true }, onRemove })
    await expectNoUnhandledRejection(() => {
      fireEvent.click(screen.getByRole('button', { name: 'Delete task Write report' }))
    })
    expect(calls).toEqual([7])
  })

  it('swallows a rejecting onRemove promise confirmed through the dialog', async () => {
    const calls: number[] = []
    const onRemove = (id: number): Promise<void> => {
      calls.push(id)
      return Promise.reject(new Error('remove failed'))
    }
    renderTaskItem({ onRemove })
    await expectNoUnhandledRejection(() => {
      fireEvent.click(screen.getByRole('button', { name: 'Delete task Write report' }))
      fireEvent.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Delete' }))
    })
    expect(calls).toEqual([7])
  })
})
