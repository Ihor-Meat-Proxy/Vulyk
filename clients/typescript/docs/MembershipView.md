
# MembershipView


## Properties

Name | Type
------------ | -------------
`created_at` | Date
`display_name` | string
`email` | string
`id` | string
`project_id` | string
`role` | [ProjectRole](ProjectRole.md)
`updated_at` | Date
`user_id` | string

## Example

```typescript
import type { MembershipView } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "created_at": null,
  "display_name": null,
  "email": null,
  "id": null,
  "project_id": null,
  "role": null,
  "updated_at": null,
  "user_id": null,
} satisfies MembershipView

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as MembershipView
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


