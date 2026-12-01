
# CoverageLinkedCase


## Properties

Name | Type
------------ | -------------
`case_id` | string
`case_key` | string
`latest_status` | string
`title` | string

## Example

```typescript
import type { CoverageLinkedCase } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_id": null,
  "case_key": null,
  "latest_status": null,
  "title": null,
} satisfies CoverageLinkedCase

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CoverageLinkedCase
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


