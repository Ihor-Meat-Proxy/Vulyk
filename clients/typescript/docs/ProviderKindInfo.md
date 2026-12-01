
# ProviderKindInfo


## Properties

Name | Type
------------ | -------------
`default_base_url` | string
`id` | string
`name` | string
`requires_api_key` | boolean

## Example

```typescript
import type { ProviderKindInfo } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "default_base_url": null,
  "id": null,
  "name": null,
  "requires_api_key": null,
} satisfies ProviderKindInfo

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ProviderKindInfo
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


