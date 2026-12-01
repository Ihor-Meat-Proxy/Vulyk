
# DiffPreviewRequest


## Properties

Name | Type
------------ | -------------
`base_ref` | string
`exclude_paths` | Array&lt;string&gt;
`head_ref` | string
`include_paths` | Array&lt;string&gt;
`pull_number` | number
`repo_id` | string
`token_budget` | number

## Example

```typescript
import type { DiffPreviewRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "base_ref": null,
  "exclude_paths": null,
  "head_ref": null,
  "include_paths": null,
  "pull_number": null,
  "repo_id": null,
  "token_budget": null,
} satisfies DiffPreviewRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as DiffPreviewRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


