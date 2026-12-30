import type { WorkflowApi } from './WorkflowApi'
import { createMockApi } from './mockAdapter'
import { tauriAdapter } from './tauriAdapter'

let currentApi: WorkflowApi = tauriAdapter

export function getApi(): WorkflowApi {
  return currentApi
}

export function setApi(api: WorkflowApi): void {
  currentApi = api
}

export { createMockApi }
