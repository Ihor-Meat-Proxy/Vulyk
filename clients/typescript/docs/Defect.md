
# Defect


## Properties

Name | Type
------------ | -------------
`case_id` | string
`created_at` | Date
`external_key` | string
`external_url` | string
`id` | string
`integration_id` | string
`metadata` | any
`project_id` | string
`result_id` | string
`status` | string
`title` | string
`updated_at` | Date

## Example

```typescript
import type { Defect } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_id": null,
  "created_at": null,
  "external_key": null,
  "external_url": null,
  "id": null,
  "integration_id": null,
  "metadata": null,
  "project_id": null,
  "result_id": null,
  "status": null,
  "title": null,
  "updated_at": null,
} satisfies Defect

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as Defect
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


