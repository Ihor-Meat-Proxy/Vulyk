
# SsoProviderAdmin


## Properties

Name | Type
------------ | -------------
`allowed_email_domains` | Array&lt;string&gt;
`authorization_endpoint` | string
`client_id` | string
`created_at` | Date
`default_role` | [ProjectRole](ProjectRole.md)
`display_name` | string
`enabled` | boolean
`extra_config` | any
`group_role_mapping` | any
`has_client_secret` | boolean
`id` | string
`issuer_url` | string
`jwks_uri` | string
`provider_key` | string
`scopes` | string
`token_endpoint` | string
`updated_at` | Date
`userinfo_endpoint` | string

## Example

```typescript
import type { SsoProviderAdmin } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "allowed_email_domains": null,
  "authorization_endpoint": null,
  "client_id": null,
  "created_at": null,
  "default_role": null,
  "display_name": null,
  "enabled": null,
  "extra_config": null,
  "group_role_mapping": null,
  "has_client_secret": null,
  "id": null,
  "issuer_url": null,
  "jwks_uri": null,
  "provider_key": null,
  "scopes": null,
  "token_endpoint": null,
  "updated_at": null,
  "userinfo_endpoint": null,
} satisfies SsoProviderAdmin

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as SsoProviderAdmin
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


