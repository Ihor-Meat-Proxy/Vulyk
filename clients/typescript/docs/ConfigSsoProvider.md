
# ConfigSsoProvider


## Properties

Name | Type
------------ | -------------
`config` | any
`enabled` | boolean
`encrypted_secrets` | string
`key` | string
`name` | string
`provider_type` | string

## Example

```typescript
import type { ConfigSsoProvider } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "config": null,
  "enabled": null,
  "encrypted_secrets": null,
  "key": null,
  "name": null,
  "provider_type": null,
} satisfies ConfigSsoProvider

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ConfigSsoProvider
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


