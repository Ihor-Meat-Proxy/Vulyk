
# CloneCase

Optional overrides when cloning a case (`POST …/cases/{case_id}/clone`).

## Properties

Name | Type
------------ | -------------
`clear_suite` | boolean
`suite_id` | string

## Example

```typescript
import type { CloneCase } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "clear_suite": null,
  "suite_id": null,
} satisfies CloneCase

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CloneCase
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


