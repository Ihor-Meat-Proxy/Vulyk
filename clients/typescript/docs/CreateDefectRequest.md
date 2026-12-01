
# CreateDefectRequest


## Properties

Name | Type
------------ | -------------
`case_id` | string
`description` | string
`integration_id` | string
`result_id` | string
`steps_to_reproduce` | string
`title` | string

## Example

```typescript
import type { CreateDefectRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_id": null,
  "description": null,
  "integration_id": null,
  "result_id": null,
  "steps_to_reproduce": null,
  "title": null,
} satisfies CreateDefectRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CreateDefectRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


