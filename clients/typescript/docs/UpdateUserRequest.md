
# UpdateUserRequest


## Properties

Name | Type
------------ | -------------
`disabled` | boolean
`display_name` | string
`is_system_admin` | boolean
`locale` | string
`password` | string
`preferences` | [UpdatePreferences](UpdatePreferences.md)
`timezone` | string

## Example

```typescript
import type { UpdateUserRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "disabled": null,
  "display_name": null,
  "is_system_admin": null,
  "locale": null,
  "password": null,
  "preferences": null,
  "timezone": null,
} satisfies UpdateUserRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as UpdateUserRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


