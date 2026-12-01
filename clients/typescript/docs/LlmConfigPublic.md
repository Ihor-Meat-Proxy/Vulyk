
# LlmConfigPublic


## Properties

Name | Type
------------ | -------------
`base_url` | string
`created_at` | Date
`extra` | any
`has_api_key` | boolean
`id` | string
`is_default` | boolean
`model` | string
`name` | string
`project_id` | string
`provider` | string
`updated_at` | Date

## Example

```typescript
import type { LlmConfigPublic } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "base_url": null,
  "created_at": null,
  "extra": null,
  "has_api_key": null,
  "id": null,
  "is_default": null,
  "model": null,
  "name": null,
  "project_id": null,
  "provider": null,
  "updated_at": null,
} satisfies LlmConfigPublic

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as LlmConfigPublic
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


