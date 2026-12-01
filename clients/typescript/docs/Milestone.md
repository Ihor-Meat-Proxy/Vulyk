
# Milestone


## Properties

Name | Type
------------ | -------------
`created_at` | Date
`description` | string
`end_date` | Date
`id` | string
`kind` | string
`name` | string
`project_id` | string
`start_date` | Date
`status` | string
`updated_at` | Date

## Example

```typescript
import type { Milestone } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "created_at": null,
  "description": null,
  "end_date": null,
  "id": null,
  "kind": null,
  "name": null,
  "project_id": null,
  "start_date": null,
  "status": null,
  "updated_at": null,
} satisfies Milestone

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as Milestone
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


