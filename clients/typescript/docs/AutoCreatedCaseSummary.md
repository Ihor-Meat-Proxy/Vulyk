
# AutoCreatedCaseSummary

Summary of a draft case auto-created (or that would be created under dry-run) for an unmatched CI result.

## Properties

Name | Type
------------ | -------------
`automation_id` | string
`case_id` | string
`key` | string
`matched_by` | string
`title` | string

## Example

```typescript
import type { AutoCreatedCaseSummary } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "automation_id": null,
  "case_id": null,
  "key": null,
  "matched_by": null,
  "title": null,
} satisfies AutoCreatedCaseSummary

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as AutoCreatedCaseSummary
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


