
# PageTestResultItemsInner


## Properties

Name | Type
------------ | -------------
`assignee` | string
`case_id` | string
`case_version` | number
`configuration_id` | string
`configuration_values` | object
`created_at` | Date
`dataset_row_id` | string
`dataset_values` | object
`duration_ms` | number
`elapsed_ms` | number
`executed_at` | Date
`executed_by` | string
`external_id` | string
`id` | string
`message` | string
`raw` | object
`run_id` | string
`run_item_id` | string
`source` | string
`status` | string

## Example

```typescript
import type { PageTestResultItemsInner } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "assignee": null,
  "case_id": null,
  "case_version": null,
  "configuration_id": null,
  "configuration_values": null,
  "created_at": null,
  "dataset_row_id": null,
  "dataset_values": null,
  "duration_ms": null,
  "elapsed_ms": null,
  "executed_at": null,
  "executed_by": null,
  "external_id": null,
  "id": null,
  "message": null,
  "raw": null,
  "run_id": null,
  "run_item_id": null,
  "source": null,
  "status": null,
} satisfies PageTestResultItemsInner

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as PageTestResultItemsInner
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


