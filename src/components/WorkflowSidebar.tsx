import type { Workflow } from '@/types'

export type WorkflowSidebarProps = {
  workflows: Workflow[]
  selectedId: number | null
  onSelect: (id: number | null) => void
}

export function WorkflowSidebar(_props: WorkflowSidebarProps) {
  return null
}
