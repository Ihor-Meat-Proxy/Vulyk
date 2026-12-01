
# DefectDraft


## Properties

Name | Type
------------ | -------------
`case_key` | string
`description` | string
`result_status` | string
`steps_to_reproduce` | string
`title` | string

## Example

```typescript
import type { DefectDraft } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_key": null,
  "description": null,
  "result_status": null,
  "steps_to_reproduce": null,
  "title": null,
} satisfies DefectDraft

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as DefectDraft
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


