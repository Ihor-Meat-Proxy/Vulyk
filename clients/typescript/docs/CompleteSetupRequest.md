
# CompleteSetupRequest


## Properties

Name | Type
------------ | -------------
`base_url` | string
`default_locale` | string
`default_theme` | string
`default_timezone` | string
`display_name` | string
`email` | string
`instance_name` | string
`password` | string
`registration_mode` | [RegistrationMode](RegistrationMode.md)
`seed_sample` | boolean
`setup_token` | string

## Example

```typescript
import type { CompleteSetupRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "base_url": null,
  "default_locale": null,
  "default_theme": null,
  "default_timezone": null,
  "display_name": null,
  "email": null,
  "instance_name": null,
  "password": null,
  "registration_mode": null,
  "seed_sample": null,
  "setup_token": null,
} satisfies CompleteSetupRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CompleteSetupRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


