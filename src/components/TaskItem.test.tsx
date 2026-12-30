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

function renderTaskItem(overrides: { task?: Task } = {}) {
  const onToggle = vi.fn()
  const onEdit = vi.fn()
  const onRemove = vi.fn()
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
})
