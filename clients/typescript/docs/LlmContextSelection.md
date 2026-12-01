
# LlmContextSelection


## Properties

Name | Type
------------ | -------------
`case_ids` | Array&lt;string&gt;
`document_ids` | Array&lt;string&gt;
`exclude_paths` | Array&lt;string&gt;
`file_paths` | Array&lt;string&gt;
`include_paths` | Array&lt;string&gt;
`repo_id` | string
`repo_query` | string
`requirement_ids` | Array&lt;string&gt;
`requirements_text` | string
`token_budget` | number

## Example

```typescript
import type { LlmContextSelection } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_ids": null,
  "document_ids": null,
  "exclude_paths": null,
  "file_paths": null,
  "include_paths": null,
  "repo_id": null,
  "repo_query": null,
  "requirement_ids": null,
  "requirements_text": null,
  "token_budget": null,
} satisfies LlmContextSelection

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as LlmContextSelection
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


