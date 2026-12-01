
# OpenCiRunRequest


## Properties

Name | Type
------------ | -------------
`artifacts` | object
`automation_repo_id` | string
`branch` | string
`cadence` | string
`campaign` | string
`campaign_id` | string
`commit` | string
`created_by_name` | string
`environment` | object
`external_ref` | string
`iteration` | string
`iteration_id` | string
`job_url` | string
`meta` | object
`name` | string
`pipeline_url` | string
`planned_total` | number
`provider` | string
`repo` | string
`start` | boolean
`suite_name` | string

## Example

```typescript
import type { OpenCiRunRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "artifacts": null,
  "automation_repo_id": null,
  "branch": null,
  "cadence": null,
  "campaign": null,
  "campaign_id": null,
  "commit": null,
  "created_by_name": null,
  "environment": null,
  "external_ref": null,
  "iteration": null,
  "iteration_id": null,
  "job_url": null,
  "meta": null,
  "name": null,
  "pipeline_url": null,
  "planned_total": null,
  "provider": null,
  "repo": null,
  "start": null,
  "suite_name": null,
} satisfies OpenCiRunRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as OpenCiRunRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


