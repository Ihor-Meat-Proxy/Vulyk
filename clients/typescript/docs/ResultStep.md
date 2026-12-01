
# ResultStep


## Properties

Name | Type
------------ | -------------
`action` | string
`actual_result` | string
`comment` | string
`expected_result` | string
`id` | string
`position` | number
`result_id` | string
`status` | string
`step_id` | string

## Example

```typescript
import type { ResultStep } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "action": null,
  "actual_result": null,
  "comment": null,
  "expected_result": null,
  "id": null,
  "position": null,
  "result_id": null,
  "status": null,
  "step_id": null,
} satisfies ResultStep

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ResultStep
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


