
# ApiTokenPublic


## Properties

Name | Type
------------ | -------------
`created_at` | Date
`id` | string
`last_used_at` | Date
`name` | string
`permissions` | Array&lt;string&gt;
`project_id` | string
`revoked_at` | Date
`token_prefix` | string

## Example

```typescript
import type { ApiTokenPublic } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "created_at": null,
  "id": null,
  "last_used_at": null,
  "name": null,
  "permissions": null,
  "project_id": null,
  "revoked_at": null,
  "token_prefix": null,
} satisfies ApiTokenPublic

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ApiTokenPublic
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


