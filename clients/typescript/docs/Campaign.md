
# Campaign


## Properties

Name | Type
------------ | -------------
`created_at` | Date
`description` | string
`display_id` | string
`id` | string
`milestone_id` | string
`name` | string
`parent_id` | string
`project_id` | string
`seq_number` | number
`sort_order` | number
`updated_at` | Date

## Example

```typescript
import type { Campaign } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "created_at": null,
  "description": null,
  "display_id": null,
  "id": null,
  "milestone_id": null,
  "name": null,
  "parent_id": null,
  "project_id": null,
  "seq_number": null,
  "sort_order": null,
  "updated_at": null,
} satisfies Campaign

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as Campaign
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


