
# AutomationRepoIndexResult


## Properties

Name | Type
------------ | -------------
`chunk_count` | number
`commit_sha` | string
`error` | string
`error_code` | string
`file_count` | number
`last_index_trigger` | string
`rate_limit_reset_at` | Date
`status` | string

## Example

```typescript
import type { AutomationRepoIndexResult } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "chunk_count": null,
  "commit_sha": null,
  "error": null,
  "error_code": null,
  "file_count": null,
  "last_index_trigger": null,
  "rate_limit_reset_at": null,
  "status": null,
} satisfies AutomationRepoIndexResult

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as AutomationRepoIndexResult
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


