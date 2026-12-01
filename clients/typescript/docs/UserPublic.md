
# UserPublic


## Properties

Name | Type
------------ | -------------
`created_at` | Date
`disabled_at` | Date
`display_name` | string
`email` | string
`id` | string
`is_system_admin` | boolean
`locale` | string
`must_change_password` | boolean
`preferences` | [UserPreferences](UserPreferences.md)
`timezone` | string
`updated_at` | Date

## Example

```typescript
import type { UserPublic } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "created_at": null,
  "disabled_at": null,
  "display_name": null,
  "email": null,
  "id": null,
  "is_system_admin": null,
  "locale": null,
  "must_change_password": null,
  "preferences": null,
  "timezone": null,
  "updated_at": null,
} satisfies UserPublic

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as UserPublic
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


