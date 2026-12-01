
# GenerateCasesResponse


## Properties

Name | Type
------------ | -------------
`drafts` | [Array&lt;GeneratedCaseDraft&gt;](GeneratedCaseDraft.md)
`model` | string
`persisted` | [Array&lt;TestCaseDetail&gt;](TestCaseDetail.md)
`provider` | string

## Example

```typescript
import type { GenerateCasesResponse } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "drafts": null,
  "model": null,
  "persisted": null,
  "provider": null,
} satisfies GenerateCasesResponse

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as GenerateCasesResponse
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


