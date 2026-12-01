
# CreateLlmConfig


## Properties

Name | Type
------------ | -------------
`api_key` | string
`base_url` | string
`extra` | any
`global` | boolean
`is_default` | boolean
`model` | string
`name` | string
`provider` | string

## Example

```typescript
import type { CreateLlmConfig } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "api_key": null,
  "base_url": null,
  "extra": null,
  "global": null,
  "is_default": null,
  "model": null,
  "name": null,
  "provider": null,
} satisfies CreateLlmConfig

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CreateLlmConfig
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


