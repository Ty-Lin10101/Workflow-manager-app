import { useState } from 'react'
import type { FormEvent } from 'react'

import { ConfirmDialog } from '@/components/ConfirmDialog'
import type { CreateWorkflowInput, UpdateWorkflowInput, Workflow } from '@/types'

export type WorkflowSidebarProps = {
  workflows: Workflow[]
  selectedId: number | null
  onSelect: (id: number | null) => void
  onCreate: (input: CreateWorkflowInput) => void
  onUpdate: (id: number, input: UpdateWorkflowInput) => void
  onRemove: (id: number) => void
}

const DEFAULT_COLOR = '#6366f1'

export function WorkflowSidebar({
  workflows,
  selectedId,
  onSelect,
  onCreate,
  onUpdate,
  onRemove,
}: WorkflowSidebarProps) {
  const [newName, setNewName] = useState('')
  const [editingId, setEditingId] = useState<number | null>(null)
  const [editName, setEditName] = useState('')
  const [editColor, setEditColor] = useState(DEFAULT_COLOR)
  const [editPosition, setEditPosition] = useState('0')
  const [confirmId, setConfirmId] = useState<number | null>(null)

  const confirmTarget = workflows.find((workflow) => workflow.id === confirmId) ?? null

  const handleCreate = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()
    const name = newName.trim()
    if (name === '') {
      return
    }
    onCreate({ name, position: workflows.length })
    setNewName('')
  }

  const startEdit = (workflow: Workflow) => {
    setEditingId(workflow.id)
    setEditName(workflow.name)
    setEditColor(workflow.color ?? DEFAULT_COLOR)
    setEditPosition(String(workflow.position))
  }

  const handleEditSubmit = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()
    if (editingId === null) {
      return
    }
    const name = editName.trim()
    if (name === '') {
      return
    }
    const position = Number(editPosition)
    onUpdate(editingId, {
      name,
      color: editColor,
      position: Number.isFinite(position) ? Math.trunc(position) : 0,
    })
    setEditingId(null)
  }

  return (
    <aside className="sidebar">
      <h1 className="sidebar-title">Workflows</h1>
      {workflows.length === 0 ? (
        <p className="empty-state">No workflows yet.</p>
      ) : (
        <ul className="sidebar-list">
          {workflows.map((workflow) => (
            <li key={workflow.id} className="sidebar-item">
              {editingId === workflow.id ? (
                <form className="sidebar-edit" onSubmit={handleEditSubmit}>
                  <label className="form-field">
                    <span>Name</span>
                    <input
                      autoFocus
                      required
                      value={editName}
                      onChange={(event) => setEditName(event.target.value)}
                    />
                  </label>
                  <label className="form-field">
                    <span>Color</span>
                    <input
                      type="color"
                      value={editColor}
                      onChange={(event) => setEditColor(event.target.value)}
                    />
                  </label>
                  <label className="form-field">
                    <span>Position</span>
                    <input
                      type="number"
                      value={editPosition}
                      onChange={(event) => setEditPosition(event.target.value)}
                    />
                  </label>
                  <div className="dialog-actions">
                    <button
                      type="button"
                      className="btn btn-small"
                      onClick={() => setEditingId(null)}
                    >
                      Cancel
                    </button>
                    <button type="submit" className="btn btn-small btn-primary">
                      Save
                    </button>
                  </div>
                </form>
              ) : (
                <>
                  <button
                    type="button"
                    className={
                      workflow.id === selectedId ? 'sidebar-select selected' : 'sidebar-select'
                    }
                    onClick={() => onSelect(workflow.id)}
                    aria-current={workflow.id === selectedId ? 'true' : undefined}
                  >
                    <span
                      className="color-dot"
                      style={
                        workflow.color !== null ? { backgroundColor: workflow.color } : undefined
                      }
                      aria-hidden="true"
                    />
                    <span className="sidebar-name">{workflow.name}</span>
                  </button>
                  <div className="sidebar-item-actions">
                    <button
                      type="button"
                      className="btn btn-small"
                      onClick={() => startEdit(workflow)}
                      aria-label={`Edit workflow ${workflow.name}`}
                    >
                      Edit
                    </button>
                    <button
                      type="button"
                      className="btn btn-small btn-danger"
                      onClick={() => setConfirmId(workflow.id)}
                      aria-label={`Delete workflow ${workflow.name}`}
                    >
                      Delete
                    </button>
                  </div>
                </>
              )}
            </li>
          ))}
        </ul>
      )}
      <form className="sidebar-create" onSubmit={handleCreate}>
        <label className="form-field">
          <span>New workflow</span>
          <input
            value={newName}
            onChange={(event) => setNewName(event.target.value)}
            placeholder="Workflow name"
            required
            maxLength={120}
          />
        </label>
        <button type="submit" className="btn btn-primary">
          Add workflow
        </button>
      </form>
      <ConfirmDialog
        open={confirmTarget !== null}
        title="Delete workflow"
        message={
          confirmTarget !== null
            ? `Delete "${confirmTarget.name}" and all of its tasks? This cannot be undone.`
            : ''
        }
        confirmLabel="Delete"
        onConfirm={() => {
          const id = confirmId
          setConfirmId(null)
          if (id !== null) {
            onRemove(id)
          }
        }}
        onCancel={() => setConfirmId(null)}
      />
    </aside>
  )
}
