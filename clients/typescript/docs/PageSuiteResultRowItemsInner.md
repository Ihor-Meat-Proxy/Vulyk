
# PageSuiteResultRowItemsInner


## Properties

Name | Type
------------ | -------------
`attachment_count` | number
`case_id` | string
`case_key` | string
`case_title` | string
`dataset` | string
`duration_ms` | number
`environment` | string
`environment_vars` | object
`executed_at` | Date
`external_id` | string
`message` | string
`result_id` | string
`status` | string

## Example

```typescript
import type { PageSuiteResultRowItemsInner } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "attachment_count": null,
  "case_id": null,
  "case_key": null,
  "case_title": null,
  "dataset": null,
  "duration_ms": null,
  "environment": null,
  "environment_vars": null,
  "executed_at": null,
  "external_id": null,
  "message": null,
  "result_id": null,
  "status": null,
} satisfies PageSuiteResultRowItemsInner

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as PageSuiteResultRowItemsInner
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


