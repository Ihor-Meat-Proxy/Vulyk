
# SimilarCaseNeighbor


## Properties

Name | Type
------------ | -------------
`_case` | [TestCase](TestCase.md)
`duplicate_warning` | boolean
`field_diffs` | [Array&lt;CaseFieldDiff&gt;](CaseFieldDiff.md)
`score` | number

## Example

```typescript
import type { SimilarCaseNeighbor } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "_case": null,
  "duplicate_warning": null,
  "field_diffs": null,
  "score": null,
} satisfies SimilarCaseNeighbor

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as SimilarCaseNeighbor
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


