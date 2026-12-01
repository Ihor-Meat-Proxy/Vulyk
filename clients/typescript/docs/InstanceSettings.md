
# InstanceSettings


## Properties

Name | Type
------------ | -------------
`allowed_email_domains` | Array&lt;string&gt;
`base_url` | string
`ci_allow_private_urls` | boolean
`ci_url_allowlist` | Array&lt;string&gt;
`default_locale` | string
`default_role` | [ProjectRole](ProjectRole.md)
`default_theme` | string
`default_timezone` | string
`instance_name` | string
`registration_mode` | [RegistrationMode](RegistrationMode.md)
`setup_completed` | boolean

## Example

```typescript
import type { InstanceSettings } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "allowed_email_domains": null,
  "base_url": null,
  "ci_allow_private_urls": null,
  "ci_url_allowlist": null,
  "default_locale": null,
  "default_role": null,
  "default_theme": null,
  "default_timezone": null,
  "instance_name": null,
  "registration_mode": null,
  "setup_completed": null,
} satisfies InstanceSettings

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as InstanceSettings
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


