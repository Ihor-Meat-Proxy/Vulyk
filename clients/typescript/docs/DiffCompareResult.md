
# DiffCompareResult


## Properties

Name | Type
------------ | -------------
`base_ref` | string
`base_sha` | string
`files` | [Array&lt;DiffFileEntry&gt;](DiffFileEntry.md)
`head_ref` | string
`head_sha` | string
`total_approx_tokens` | number

## Example

```typescript
import type { DiffCompareResult } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "base_ref": null,
  "base_sha": null,
  "files": null,
  "head_ref": null,
  "head_sha": null,
  "total_approx_tokens": null,
} satisfies DiffCompareResult

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as DiffCompareResult
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


