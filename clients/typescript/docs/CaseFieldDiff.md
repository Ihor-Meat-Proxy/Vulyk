
# CaseFieldDiff

Structured field-level comparison for similar-case review.

## Properties

Name | Type
------------ | -------------
`changed` | boolean
`field` | string
`left` | string
`right` | string

## Example

```typescript
import type { CaseFieldDiff } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "changed": null,
  "field": null,
  "left": null,
  "right": null,
} satisfies CaseFieldDiff

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CaseFieldDiff
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


