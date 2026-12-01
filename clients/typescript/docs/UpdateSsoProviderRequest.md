
# UpdateSsoProviderRequest


## Properties

Name | Type
------------ | -------------
`allowed_email_domains` | Array&lt;string&gt;
`authorization_endpoint` | string
`client_id` | string
`client_secret` | string
`default_role` | [ProjectRole](ProjectRole.md)
`display_name` | string
`enabled` | boolean
`extra_config` | any
`group_role_mapping` | any
`issuer_url` | string
`jwks_uri` | string
`scopes` | string
`token_endpoint` | string
`userinfo_endpoint` | string

## Example

```typescript
import type { UpdateSsoProviderRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "allowed_email_domains": null,
  "authorization_endpoint": null,
  "client_id": null,
  "client_secret": null,
  "default_role": null,
  "display_name": null,
  "enabled": null,
  "extra_config": null,
  "group_role_mapping": null,
  "issuer_url": null,
  "jwks_uri": null,
  "scopes": null,
  "token_endpoint": null,
  "userinfo_endpoint": null,
} satisfies UpdateSsoProviderRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as UpdateSsoProviderRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


