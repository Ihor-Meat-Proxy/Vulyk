
# CiDispatch


## Properties

Name | Type
------------ | -------------
`ci_config_id` | string
`created_at` | Date
`external_id` | string
`external_url` | string
`id` | string
`inputs` | object
`last_error` | string
`project_id` | string
`run_id` | string
`status` | string
`updated_at` | Date

## Example

```typescript
import type { CiDispatch } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "ci_config_id": null,
  "created_at": null,
  "external_id": null,
  "external_url": null,
  "id": null,
  "inputs": null,
  "last_error": null,
  "project_id": null,
  "run_id": null,
  "status": null,
  "updated_at": null,
} satisfies CiDispatch

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CiDispatch
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


