
# DiffPreviewResponse


## Properties

Name | Type
------------ | -------------
`base_ref` | string
`base_sha` | string
`files` | [Array&lt;DiffFileEntry&gt;](DiffFileEntry.md)
`head_ref` | string
`head_sha` | string
`pull_number` | number
`pull_url` | string
`selected_approx_tokens` | number
`selected_files` | [Array&lt;DiffFileEntry&gt;](DiffFileEntry.md)
`token_budget` | number
`total_approx_tokens` | number

## Example

```typescript
import type { DiffPreviewResponse } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "base_ref": null,
  "base_sha": null,
  "files": null,
  "head_ref": null,
  "head_sha": null,
  "pull_number": null,
  "pull_url": null,
  "selected_approx_tokens": null,
  "selected_files": null,
  "token_budget": null,
  "total_approx_tokens": null,
} satisfies DiffPreviewResponse

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as DiffPreviewResponse
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


