import { fireEvent, render, screen } from '@testing-library/react'
import { describe, expect, it, vi } from 'vitest'

import { ConfirmDialog } from '@/components/ConfirmDialog'

function renderDialog(destructive: boolean = true) {
  const onConfirm = vi.fn()
  const onCancel = vi.fn()
  render(
    <ConfirmDialog
      open={true}
      title="Delete workflow"
      message="Delete it and all of its tasks?"
      destructive={destructive}
      onConfirm={onConfirm}
      onCancel={onCancel}
    />,
  )
  return { onConfirm, onCancel }
}

describe('ConfirmDialog', () => {
  it('renders nothing while closed', () => {
    const { container } = render(
      <ConfirmDialog
        open={false}
        title="Delete"
        message="Sure?"
        onConfirm={() => undefined}
        onCancel={() => undefined}
      />,
    )
    expect(container.firstChild).toBeNull()
  })

  it('shows its title and message while open', () => {
    renderDialog()
    expect(screen.getByRole('dialog')).toBeDefined()
    expect(screen.getByText('Delete workflow')).toBeDefined()
    expect(screen.getByText('Delete it and all of its tasks?')).toBeDefined()
  })

  it('focuses cancel first so Enter cannot trigger a destructive confirm', () => {
    renderDialog(true)
    expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Cancel' }))
  })

  it('focuses confirm for a non-destructive dialog', () => {
    renderDialog(false)
    expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Confirm' }))
  })

  it('confirms through the confirm button', () => {
    const { onConfirm, onCancel } = renderDialog()
    fireEvent.click(screen.getByRole('button', { name: 'Confirm' }))
    expect(onConfirm).toHaveBeenCalledTimes(1)
    expect(onCancel).not.toHaveBeenCalled()
  })

  it('cancels through the cancel button', () => {
    const { onConfirm, onCancel } = renderDialog()
    fireEvent.click(screen.getByRole('button', { name: 'Cancel' }))
    expect(onCancel).toHaveBeenCalledTimes(1)
    expect(onConfirm).not.toHaveBeenCalled()
  })

  it('cancels on Escape', () => {
    const { onConfirm, onCancel } = renderDialog()
    fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' })
    expect(onCancel).toHaveBeenCalledTimes(1)
    expect(onConfirm).not.toHaveBeenCalled()
  })
})
