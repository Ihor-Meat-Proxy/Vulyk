
# IterationItem


## Properties

Name | Type
------------ | -------------
`case_id` | string
`id` | string
`iteration_id` | string
`sort_order` | number
`status` | string
`updated_at` | Date

## Example

```typescript
import type { IterationItem } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_id": null,
  "id": null,
  "iteration_id": null,
  "sort_order": null,
  "status": null,
  "updated_at": null,
} satisfies IterationItem

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as IterationItem
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


