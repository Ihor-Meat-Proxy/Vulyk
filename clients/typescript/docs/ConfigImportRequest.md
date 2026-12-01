
# ConfigImportRequest


## Properties

Name | Type
------------ | -------------
`bundle` | [ConfigBundle](ConfigBundle.md)
`dry_run` | boolean
`secrets_passphrase` | string
`strategy` | string

## Example

```typescript
import type { ConfigImportRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "bundle": null,
  "dry_run": null,
  "secrets_passphrase": null,
  "strategy": null,
} satisfies ConfigImportRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ConfigImportRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


