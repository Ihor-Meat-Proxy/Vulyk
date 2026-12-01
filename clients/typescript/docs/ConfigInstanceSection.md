
# ConfigInstanceSection


## Properties

Name | Type
------------ | -------------
`appearance_defaults` | any
`default_locale` | string
`default_timezone` | string
`name` | string
`registration_mode` | string
`sso_providers` | [Array&lt;ConfigSsoProvider&gt;](ConfigSsoProvider.md)

## Example

```typescript
import type { ConfigInstanceSection } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "appearance_defaults": null,
  "default_locale": null,
  "default_timezone": null,
  "name": null,
  "registration_mode": null,
  "sso_providers": null,
} satisfies ConfigInstanceSection

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ConfigInstanceSection
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


