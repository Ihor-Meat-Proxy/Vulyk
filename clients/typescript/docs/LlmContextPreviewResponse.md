
# LlmContextPreviewResponse


## Properties

Name | Type
------------ | -------------
`items` | [Array&lt;LlmContextPreviewItem&gt;](LlmContextPreviewItem.md)
`selected_approx_tokens` | number
`token_budget` | number
`total_approx_tokens` | number

## Example

```typescript
import type { LlmContextPreviewResponse } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "items": null,
  "selected_approx_tokens": null,
  "token_budget": null,
  "total_approx_tokens": null,
} satisfies LlmContextPreviewResponse

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as LlmContextPreviewResponse
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


