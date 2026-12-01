
# GenerateCasesFromDiffResponse


## Properties

Name | Type
------------ | -------------
`base_ref` | string
`drafts` | [Array&lt;GeneratedCaseDraft&gt;](GeneratedCaseDraft.md)
`generation` | [CaseGenerationSource](CaseGenerationSource.md)
`head_ref` | string
`head_sha` | string
`model` | string
`persisted` | [Array&lt;TestCaseDetail&gt;](TestCaseDetail.md)
`provider` | string
`pull_number` | number
`pull_url` | string
`selected_approx_tokens` | number
`selected_files` | [Array&lt;DiffFileEntry&gt;](DiffFileEntry.md)

## Example

```typescript
import type { GenerateCasesFromDiffResponse } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "base_ref": null,
  "drafts": null,
  "generation": null,
  "head_ref": null,
  "head_sha": null,
  "model": null,
  "persisted": null,
  "provider": null,
  "pull_number": null,
  "pull_url": null,
  "selected_approx_tokens": null,
  "selected_files": null,
} satisfies GenerateCasesFromDiffResponse

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as GenerateCasesFromDiffResponse
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


