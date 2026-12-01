
# GenerateCasesFromDiffRequest


## Properties

Name | Type
------------ | -------------
`base_ref` | string
`config_id` | string
`count` | number
`exclude_paths` | Array&lt;string&gt;
`extra_instructions` | string
`head_ref` | string
`include_paths` | Array&lt;string&gt;
`persist` | boolean
`pull_number` | number
`repo_id` | string
`suite_id` | string
`token_budget` | number

## Example

```typescript
import type { GenerateCasesFromDiffRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "base_ref": null,
  "config_id": null,
  "count": null,
  "exclude_paths": null,
  "extra_instructions": null,
  "head_ref": null,
  "include_paths": null,
  "persist": null,
  "pull_number": null,
  "repo_id": null,
  "suite_id": null,
  "token_budget": null,
} satisfies GenerateCasesFromDiffRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as GenerateCasesFromDiffRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


