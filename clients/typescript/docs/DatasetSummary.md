
# DatasetSummary

List row: dataset plus parameter/row counts and case usage.

## Properties

Name | Type
------------ | -------------
`created_at` | Date
`description` | string
`id` | string
`name` | string
`parameter_count` | number
`project_id` | string
`row_count` | number
`updated_at` | Date
`usage_count` | number

## Example

```typescript
import type { DatasetSummary } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "created_at": null,
  "description": null,
  "id": null,
  "name": null,
  "parameter_count": null,
  "project_id": null,
  "row_count": null,
  "updated_at": null,
  "usage_count": null,
} satisfies DatasetSummary

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as DatasetSummary
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


