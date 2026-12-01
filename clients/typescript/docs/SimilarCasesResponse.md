
# SimilarCasesResponse


## Properties

Name | Type
------------ | -------------
`case_id` | string
`neighbors` | [Array&lt;SimilarCaseNeighbor&gt;](SimilarCaseNeighbor.md)

## Example

```typescript
import type { SimilarCasesResponse } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_id": null,
  "neighbors": null,
} satisfies SimilarCasesResponse

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as SimilarCasesResponse
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


