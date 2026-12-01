
# CaseGenerationSource


## Properties

Name | Type
------------ | -------------
`base_ref` | string
`case_id` | string
`commit_sha` | string
`created_at` | Date
`head_ref` | string
`included_paths` | Array&lt;string&gt;
`llm_config_id` | string
`llm_model` | string
`llm_provider` | string
`meta` | object
`provider` | string
`pull_number` | number
`pull_url` | string
`repo_id` | string
`source` | string

## Example

```typescript
import type { CaseGenerationSource } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "base_ref": null,
  "case_id": null,
  "commit_sha": null,
  "created_at": null,
  "head_ref": null,
  "included_paths": null,
  "llm_config_id": null,
  "llm_model": null,
  "llm_provider": null,
  "meta": null,
  "provider": null,
  "pull_number": null,
  "pull_url": null,
  "repo_id": null,
  "source": null,
} satisfies CaseGenerationSource

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CaseGenerationSource
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


