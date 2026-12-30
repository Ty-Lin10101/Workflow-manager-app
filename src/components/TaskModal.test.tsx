import { fireEvent, render, screen } from '@testing-library/react'
import { describe, expect, it, vi } from 'vitest'

import { TaskModal } from '@/components/TaskModal'
import type { TaskModalProps } from '@/components/TaskModal'
import type { Category, Task } from '@/types'

const categories: Category[] = [
  { id: 1, name: 'General' },
  { id: 2, name: 'Urgent' },
]

const task: Task = {
  id: 7,
  workflowId: 1,
  topic: 'Write report',
  description: 'Quarterly summary',
  dueAt: null,
  categoryId: 2,
  isCompleted: false,
  createdAt: 1700000000000,
  updatedAt: 1700000000000,
}

function renderModal(overrides: Partial<TaskModalProps> = {}) {
  const onSave = vi.fn()
  const onClose = vi.fn()
  render(
    <TaskModal
      open={true}
      task={null}
      categories={categories}
      onSave={onSave}
      onClose={onClose}
      {...overrides}
    />,
  )
  return { onSave, onClose }
}

describe('TaskModal', () => {
  it('renders nothing while closed', () => {
    const { container } = render(
      <TaskModal
        open={false}
        task={null}
        categories={categories}
        onSave={() => undefined}
        onClose={() => undefined}
      />,
    )
    expect(container.firstChild).toBeNull()
  })

  it('shows and submits the first category in create mode', () => {
    const { onSave } = renderModal()
    expect((screen.getByLabelText('Category') as HTMLSelectElement).value).toBe('1')
    fireEvent.change(screen.getByLabelText('Topic'), { target: { value: 'Ship release' } })
    fireEvent.click(screen.getByRole('button', { name: 'Create' }))
    expect(onSave).toHaveBeenCalledTimes(1)
    expect(onSave).toHaveBeenCalledWith({
      topic: 'Ship release',
      description: '',
      dueAt: null,
      categoryId: 1,
    })
  })

  it('submits an explicitly selected category', () => {
    const { onSave } = renderModal()
    fireEvent.change(screen.getByLabelText('Topic'), { target: { value: 'Ship release' } })
    fireEvent.change(screen.getByLabelText('Category'), { target: { value: '2' } })
    fireEvent.click(screen.getByRole('button', { name: 'Create' }))
    expect(onSave).toHaveBeenCalledWith(expect.objectContaining({ categoryId: 2 }))
  })

  it('requires a category when none are loaded', () => {
    const { onSave } = renderModal({ categories: [] })
    expect(screen.getByText('No categories')).toBeDefined()
    fireEvent.change(screen.getByLabelText('Topic'), { target: { value: 'Ship release' } })
    fireEvent.click(screen.getByRole('button', { name: 'Create' }))
    expect(screen.getByText('Select a category.')).toBeDefined()
    expect(onSave).not.toHaveBeenCalled()
  })

  it('initializes and submits the task category in edit mode', () => {
    const { onSave } = renderModal({ task })
    expect((screen.getByLabelText('Category') as HTMLSelectElement).value).toBe('2')
    fireEvent.click(screen.getByRole('button', { name: 'Save' }))
    expect(onSave).toHaveBeenCalledWith({
      topic: 'Write report',
      description: 'Quarterly summary',
      dueAt: null,
      categoryId: 2,
    })
  })

  it('disables the action buttons and ignores submits while saving', () => {
    const { onSave, onClose } = renderModal({ saving: true })
    expect(screen.getByRole('button', { name: 'Cancel' }).hasAttribute('disabled')).toBe(true)
    expect(screen.getByRole('button', { name: 'Create' }).hasAttribute('disabled')).toBe(true)
    fireEvent.click(screen.getByRole('button', { name: 'Create' }))
    const form = screen.getByRole('button', { name: 'Create' }).closest('form')
    if (form !== null) {
      fireEvent.submit(form)
    }
    expect(onSave).not.toHaveBeenCalled()
    expect(onClose).not.toHaveBeenCalled()
  })
})
