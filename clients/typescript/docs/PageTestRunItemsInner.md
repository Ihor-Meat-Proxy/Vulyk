
# PageTestRunItemsInner


## Properties

Name | Type
------------ | -------------
`artifacts` | object
`blocked_count` | number
`ci_branch` | string
`ci_commit` | string
`ci_provider` | string
`ci_repo` | string
`created_at` | Date
`created_by_name` | string
`description` | string
`display_id` | string
`duration_ms` | number
`environment` | object
`external_ref` | string
`fail_count` | number
`finished_at` | Date
`id` | string
`is_sample` | boolean
`iteration_id` | string
`job_url` | string
`lifecycle` | string
`meta` | object
`milestone_id` | string
`name` | string
`pass_count` | number
`pipeline_url` | string
`plan_id` | string
`project_id` | string
`seq_number` | number
`skip_count` | number
`slug` | string
`source` | string
`started_at` | Date
`status` | string
`suite_name` | string
`updated_at` | Date

## Example

```typescript
import type { PageTestRunItemsInner } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "artifacts": null,
  "blocked_count": null,
  "ci_branch": null,
  "ci_commit": null,
  "ci_provider": null,
  "ci_repo": null,
  "created_at": null,
  "created_by_name": null,
  "description": null,
  "display_id": null,
  "duration_ms": null,
  "environment": null,
  "external_ref": null,
  "fail_count": null,
  "finished_at": null,
  "id": null,
  "is_sample": null,
  "iteration_id": null,
  "job_url": null,
  "lifecycle": null,
  "meta": null,
  "milestone_id": null,
  "name": null,
  "pass_count": null,
  "pipeline_url": null,
  "plan_id": null,
  "project_id": null,
  "seq_number": null,
  "skip_count": null,
  "slug": null,
  "source": null,
  "started_at": null,
  "status": null,
  "suite_name": null,
  "updated_at": null,
} satisfies PageTestRunItemsInner

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as PageTestRunItemsInner
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


