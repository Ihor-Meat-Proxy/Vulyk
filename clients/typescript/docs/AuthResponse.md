
# AuthResponse


## Properties

Name | Type
------------ | -------------
`expires_in_hours` | number
`token` | string
`token_type` | string
`user` | [UserPublic](UserPublic.md)

## Example

```typescript
import type { AuthResponse } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "expires_in_hours": null,
  "token": null,
  "token_type": null,
  "user": null,
} satisfies AuthResponse

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as AuthResponse
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


