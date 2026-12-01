
# PageAutomatedSuiteItemsInner


## Properties

Name | Type
------------ | -------------
`artifacts` | object
`blocked_count` | number
`ci_provider` | string
`created_at` | Date
`created_by_name` | string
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
`name` | string
`pass_count` | number
`pipeline_url` | string
`project_id` | string
`skip_count` | number
`slug` | string
`source` | string
`started_at` | Date
`status` | string
`suite_name` | string

## Example

```typescript
import type { PageAutomatedSuiteItemsInner } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "artifacts": null,
  "blocked_count": null,
  "ci_provider": null,
  "created_at": null,
  "created_by_name": null,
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
  "name": null,
  "pass_count": null,
  "pipeline_url": null,
  "project_id": null,
  "skip_count": null,
  "slug": null,
  "source": null,
  "started_at": null,
  "status": null,
  "suite_name": null,
} satisfies PageAutomatedSuiteItemsInner

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as PageAutomatedSuiteItemsInner
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


