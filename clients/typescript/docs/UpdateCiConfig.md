
# UpdateCiConfig


## Properties

Name | Type
------------ | -------------
`config` | object
`enabled` | boolean
`name` | string
`webhook_secret` | string

## Example

```typescript
import type { UpdateCiConfig } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "config": null,
  "enabled": null,
  "name": null,
  "webhook_secret": null,
} satisfies UpdateCiConfig

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as UpdateCiConfig
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


