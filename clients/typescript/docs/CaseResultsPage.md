
# CaseResultsPage


## Properties

Name | Type
------------ | -------------
`items` | [Array&lt;TestResultHistoryItem&gt;](TestResultHistoryItem.md)
`limit` | number
`offset` | number
`summary` | [CaseResultsSummary](CaseResultsSummary.md)
`total` | number

## Example

```typescript
import type { CaseResultsPage } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "items": null,
  "limit": null,
  "offset": null,
  "summary": null,
  "total": null,
} satisfies CaseResultsPage

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CaseResultsPage
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


