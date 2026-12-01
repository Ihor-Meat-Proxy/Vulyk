
# BulkResultItem


## Properties

Name | Type
------------ | -------------
`automation_id` | string
`case_id` | string
`case_key` | string
`duration_ms` | number
`executed_at` | Date
`external_id` | string
`message` | string
`raw` | object
`status` | string
`title` | string

## Example

```typescript
import type { BulkResultItem } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "automation_id": null,
  "case_id": null,
  "case_key": null,
  "duration_ms": null,
  "executed_at": null,
  "external_id": null,
  "message": null,
  "raw": null,
  "status": null,
  "title": null,
} satisfies BulkResultItem

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as BulkResultItem
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


