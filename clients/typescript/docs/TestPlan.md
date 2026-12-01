
# TestPlan


## Properties

Name | Type
------------ | -------------
`created_at` | Date
`description` | string
`id` | string
`milestone_id` | string
`name` | string
`project_id` | string
`updated_at` | Date

## Example

```typescript
import type { TestPlan } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "created_at": null,
  "description": null,
  "id": null,
  "milestone_id": null,
  "name": null,
  "project_id": null,
  "updated_at": null,
} satisfies TestPlan

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as TestPlan
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


