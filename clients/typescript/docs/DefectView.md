
# DefectView

Enriched defect row for the Defects page (#242).

## Properties

Name | Type
------------ | -------------
`case_id` | string
`case_key` | string
`case_title` | string
`created_at` | Date
`external_key` | string
`external_url` | string
`id` | string
`integration_id` | string
`integration_kind` | string
`integration_name` | string
`metadata` | any
`project_id` | string
`result_id` | string
`status` | string
`title` | string
`updated_at` | Date

## Example

```typescript
import type { DefectView } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_id": null,
  "case_key": null,
  "case_title": null,
  "created_at": null,
  "external_key": null,
  "external_url": null,
  "id": null,
  "integration_id": null,
  "integration_kind": null,
  "integration_name": null,
  "metadata": null,
  "project_id": null,
  "result_id": null,
  "status": null,
  "title": null,
  "updated_at": null,
} satisfies DefectView

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as DefectView
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


