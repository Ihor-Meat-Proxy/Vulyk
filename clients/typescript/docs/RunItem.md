
# RunItem


## Properties

Name | Type
------------ | -------------
`assignee` | string
`case_id` | string
`comment` | string
`configuration_id` | string
`created_at` | Date
`dataset_row_id` | string
`executed_at` | Date
`id` | string
`run_id` | string
`sort_order` | number
`status` | string
`updated_at` | Date

## Example

```typescript
import type { RunItem } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "assignee": null,
  "case_id": null,
  "comment": null,
  "configuration_id": null,
  "created_at": null,
  "dataset_row_id": null,
  "executed_at": null,
  "id": null,
  "run_id": null,
  "sort_order": null,
  "status": null,
  "updated_at": null,
} satisfies RunItem

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RunItem
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


