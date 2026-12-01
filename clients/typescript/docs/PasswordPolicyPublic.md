
# PasswordPolicyPublic


## Properties

Name | Type
------------ | -------------
`min_length` | number
`require_digit` | boolean
`require_letter` | boolean

## Example

```typescript
import type { PasswordPolicyPublic } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "min_length": null,
  "require_digit": null,
  "require_letter": null,
} satisfies PasswordPolicyPublic

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as PasswordPolicyPublic
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


