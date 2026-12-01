
# UpdateLlmConfig


## Properties

Name | Type
------------ | -------------
`api_key` | string
`base_url` | string
`extra` | any
`is_default` | boolean
`model` | string
`name` | string

## Example

```typescript
import type { UpdateLlmConfig } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "api_key": null,
  "base_url": null,
  "extra": null,
  "is_default": null,
  "model": null,
  "name": null,
} satisfies UpdateLlmConfig

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as UpdateLlmConfig
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


