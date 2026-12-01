
# RunReportDetail

Detailed run header for the reports drill-down view.

## Properties

Name | Type
------------ | -------------
`artifacts` | any
`branch` | string
`commit` | string
`counts` | [StatusCounts](StatusCounts.md)
`created_by_name` | string
`description` | string
`duration_ms` | number
`environment` | any
`environment_label` | string
`external_ref` | string
`finished_at` | Date
`meta` | any
`name` | string
`pass_rate` | number
`pipeline_url` | string
`project_id` | string
`run_id` | string
`source` | string
`source_kind` | string
`started_at` | Date
`status` | string

## Example

```typescript
import type { RunReportDetail } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "artifacts": null,
  "branch": null,
  "commit": null,
  "counts": null,
  "created_by_name": null,
  "description": null,
  "duration_ms": null,
  "environment": null,
  "environment_label": null,
  "external_ref": null,
  "finished_at": null,
  "meta": null,
  "name": null,
  "pass_rate": null,
  "pipeline_url": null,
  "project_id": null,
  "run_id": null,
  "source": null,
  "source_kind": null,
  "started_at": null,
  "status": null,
} satisfies RunReportDetail

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RunReportDetail
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


