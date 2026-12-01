
# TestStep


## Properties

Name | Type
------------ | -------------
`action` | string
`called_case_id` | string
`case_id` | string
`data` | string
`expected_result` | string
`id` | string
`position` | number
`shared_step_id` | string

## Example

```typescript
import type { TestStep } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "action": null,
  "called_case_id": null,
  "case_id": null,
  "data": null,
  "expected_result": null,
  "id": null,
  "position": null,
  "shared_step_id": null,
} satisfies TestStep

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as TestStep
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


