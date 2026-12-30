import { useEffect, useId, useRef, useState } from 'react'
import type { FormEvent } from 'react'

import type { Category, CreateTaskInput, Task, UpdateTaskInput } from '@/types'

export type TaskModalProps = {
  open: boolean
  task: Task | null
  categories: Category[]
  saving?: boolean
  onSave: (input: CreateTaskInput | UpdateTaskInput) => void
  onClose: () => void
}

function epochToDatetimeLocal(epoch: number): string {
  const date = new Date(epoch)
  const pad = (value: number): string => String(value).padStart(2, '0')
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`
}

function datetimeLocalToEpoch(value: string): number | null {
  if (value === '') {
    return null
  }
  const epoch = new Date(value).getTime()
  return Number.isNaN(epoch) ? null : epoch
}

export function TaskModal({
  open,
  task,
  categories,
  saving = false,
  onSave,
  onClose,
}: TaskModalProps) {
  const titleId = useId()
  const topicRef = useRef<HTMLInputElement>(null)
  const [topic, setTopic] = useState('')
  const [description, setDescription] = useState('')
  const [dueInput, setDueInput] = useState('')
  const [categoryId, setCategoryId] = useState<number | ''>('')
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    if (!open) {
      return
    }
    setTopic(task?.topic ?? '')
    setDescription(task?.description ?? '')
    setDueInput(task !== null && task.dueAt !== null ? epochToDatetimeLocal(task.dueAt) : '')
    setCategoryId(task !== null ? task.categoryId : '')
    setError(null)
    topicRef.current?.focus()
  }, [open, task])

  if (!open) {
    return null
  }

  const handleSubmit = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()
    if (saving) {
      return
    }
    const trimmedTopic = topic.trim()
    if (trimmedTopic === '') {
      setError('Topic is required.')
      return
    }
    const resolvedCategoryId = categoryId === '' ? (categories[0]?.id ?? null) : categoryId
    if (resolvedCategoryId === null) {
      setError('Select a category.')
      return
    }
    onSave({
      topic: trimmedTopic,
      description: description.trim(),
      dueAt: datetimeLocalToEpoch(dueInput),
      categoryId: resolvedCategoryId,
    })
  }

  return (
    <div
      className="dialog-overlay"
      onKeyDown={(event) => {
        if (event.key === 'Escape') {
          onClose()
        }
      }}
    >
      <div role="dialog" aria-modal="true" aria-labelledby={titleId} tabIndex={-1} className="dialog">
        <h2 id={titleId} className="dialog-title">
          {task !== null ? 'Edit task' : 'New task'}
        </h2>
        <form onSubmit={handleSubmit}>
          <label className="form-field">
            <span>Topic</span>
            <input
              ref={topicRef}
              value={topic}
              onChange={(event) => setTopic(event.target.value)}
              required
              maxLength={200}
            />
          </label>
          <label className="form-field">
            <span>Description</span>
            <textarea
              rows={3}
              value={description}
              onChange={(event) => setDescription(event.target.value)}
            />
          </label>
          <label className="form-field">
            <span>Due date</span>
            <input
              type="datetime-local"
              value={dueInput}
              onChange={(event) => setDueInput(event.target.value)}
            />
          </label>
          <label className="form-field">
            <span>Category</span>
            <select
              value={
                categoryId === ''
                  ? categories.length > 0
                    ? String(categories[0].id)
                    : ''
                  : String(categoryId)
              }
              onChange={(event) =>
                setCategoryId(event.target.value === '' ? '' : Number(event.target.value))
              }
            >
              {categories.length === 0 && <option value="">No categories</option>}
              {categories.map((category) => (
                <option key={category.id} value={String(category.id)}>
                  {category.name}
                </option>
              ))}
            </select>
          </label>
          {error !== null && (
            <p className="form-error" role="alert">
              {error}
            </p>
          )}
          <div className="dialog-actions">
            <button type="button" className="btn" onClick={onClose} disabled={saving}>
              Cancel
            </button>
            <button type="submit" className="btn btn-primary" disabled={saving}>
              {task !== null ? 'Save' : 'Create'}
            </button>
          </div>
        </form>
      </div>
    </div>
  )
}
