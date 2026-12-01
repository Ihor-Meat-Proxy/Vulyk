
# InvitePublic

Public invite row (token never included).

## Properties

Name | Type
------------ | -------------
`accepted_at` | Date
`created_at` | Date
`email` | string
`expires_at` | Date
`id` | string
`invited_by` | string
`role` | [ProjectRole](ProjectRole.md)

## Example

```typescript
import type { InvitePublic } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "accepted_at": null,
  "created_at": null,
  "email": null,
  "expires_at": null,
  "id": null,
  "invited_by": null,
  "role": null,
} satisfies InvitePublic

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as InvitePublic
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


