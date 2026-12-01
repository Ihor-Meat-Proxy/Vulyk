
# AuthStatus


## Properties

Name | Type
------------ | -------------
`auth_required` | boolean
`authenticated` | boolean
`bootstrap_available` | boolean
`default_locale` | string
`default_theme` | string
`default_timezone` | string
`instance_name` | string
`password_policy` | [PasswordPolicyPublic](PasswordPolicyPublic.md)
`registration_mode` | [RegistrationMode](RegistrationMode.md)
`setup_required` | boolean
`sso_providers` | [Array&lt;SsoProviderPublic&gt;](SsoProviderPublic.md)
`user` | [UserPublic](UserPublic.md)

## Example

```typescript
import type { AuthStatus } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "auth_required": null,
  "authenticated": null,
  "bootstrap_available": null,
  "default_locale": null,
  "default_theme": null,
  "default_timezone": null,
  "instance_name": null,
  "password_policy": null,
  "registration_mode": null,
  "setup_required": null,
  "sso_providers": null,
  "user": null,
} satisfies AuthStatus

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as AuthStatus
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


