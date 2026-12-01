
# LlmContextPreset


## Properties

Name | Type
------------ | -------------
`created_at` | Date
`created_by` | string
`id` | string
`name` | string
`payload` | object
`project_id` | string
`updated_at` | Date

## Example

```typescript
import type { LlmContextPreset } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "created_at": null,
  "created_by": null,
  "id": null,
  "name": null,
  "payload": null,
  "project_id": null,
  "updated_at": null,
} satisfies LlmContextPreset

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as LlmContextPreset
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


