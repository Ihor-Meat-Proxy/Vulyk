
# Job


## Properties

Name | Type
------------ | -------------
`attempts` | number
`completed_at` | Date
`created_at` | Date
`id` | string
`kind` | string
`last_error` | string
`locked_at` | Date
`locked_by` | string
`max_attempts` | number
`payload` | object
`result` | object
`run_at` | Date
`status` | string
`updated_at` | Date

## Example

```typescript
import type { Job } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "attempts": null,
  "completed_at": null,
  "created_at": null,
  "id": null,
  "kind": null,
  "last_error": null,
  "locked_at": null,
  "locked_by": null,
  "max_attempts": null,
  "payload": null,
  "result": null,
  "run_at": null,
  "status": null,
  "updated_at": null,
} satisfies Job

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as Job
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


