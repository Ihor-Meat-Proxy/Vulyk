
# SharedStepSummary

List row: shared step plus the number of distinct cases that reference it.

## Properties

Name | Type
------------ | -------------
`created_at` | Date
`description` | string
`id` | string
`line_count` | number
`name` | string
`project_id` | string
`updated_at` | Date
`usage_count` | number

## Example

```typescript
import type { SharedStepSummary } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "created_at": null,
  "description": null,
  "id": null,
  "line_count": null,
  "name": null,
  "project_id": null,
  "updated_at": null,
  "usage_count": null,
} satisfies SharedStepSummary

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as SharedStepSummary
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


