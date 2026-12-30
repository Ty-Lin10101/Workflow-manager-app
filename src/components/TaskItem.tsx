import { useState } from 'react'

import { ConfirmDialog } from '@/components/ConfirmDialog'
import type { Task } from '@/types'

export type TaskItemProps = {
  task: Task
  categoryName: string
  onToggle: (id: number, isCompleted: boolean) => void | Promise<void>
  onEdit: (task: Task) => void
  onRemove: (id: number) => void | Promise<void>
}

export function TaskItem({ task, categoryName, onToggle, onEdit, onRemove }: TaskItemProps) {
  const [confirming, setConfirming] = useState(false)

  const isOverdue = !task.isCompleted && task.dueAt !== null && task.dueAt < Date.now()

  const handleToggle = () => {
    Promise.resolve(onToggle(task.id, !task.isCompleted)).catch(() => {})
  }

  const handleRemove = () => {
    Promise.resolve(onRemove(task.id)).catch(() => {})
  }

  const handleDelete = () => {
    if (task.isCompleted) {
      handleRemove()
    } else {
      setConfirming(true)
    }
  }

  return (
    <li className="task-item">
      <input
        type="checkbox"
        className="task-check"
        checked={task.isCompleted}
        onChange={handleToggle}
        aria-label={
          task.isCompleted ? `Mark "${task.topic}" as active` : `Mark "${task.topic}" as complete`
        }
      />
      <div className="task-body">
        <span className={task.isCompleted ? 'task-topic task-topic-done' : 'task-topic'}>
          {task.topic}
        </span>
        {task.description !== '' && <p className="task-description">{task.description}</p>}
        <div className="task-meta">
          <span className="chip">{categoryName}</span>
          {task.dueAt !== null && (
            <span className={isOverdue ? 'task-due overdue' : 'task-due'}>
              Due {new Date(task.dueAt).toLocaleString()}
            </span>
          )}
        </div>
      </div>
      <div className="task-actions">
        <button
          type="button"
          className="btn btn-small"
          onClick={() => onEdit(task)}
          aria-label={`Edit task ${task.topic}`}
        >
          Edit
        </button>
        <button
          type="button"
          className="btn btn-small btn-danger"
          onClick={handleDelete}
          aria-label={`Delete task ${task.topic}`}
        >
          Delete
        </button>
      </div>
      <ConfirmDialog
        open={confirming}
        title="Delete task"
        message={`"${task.topic}" is not completed yet. Delete it anyway?`}
        confirmLabel="Delete"
        onConfirm={() => {
          setConfirming(false)
          handleRemove()
        }}
        onCancel={() => setConfirming(false)}
      />
    </li>
  )
}
