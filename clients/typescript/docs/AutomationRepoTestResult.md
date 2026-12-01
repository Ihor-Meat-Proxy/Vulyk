
# AutomationRepoTestResult


## Properties

Name | Type
------------ | -------------
`commit_sha` | string
`error_code` | string
`message` | string
`ok` | boolean
`rate_limit_reset_at` | Date

## Example

```typescript
import type { AutomationRepoTestResult } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "commit_sha": null,
  "error_code": null,
  "message": null,
  "ok": null,
  "rate_limit_reset_at": null,
} satisfies AutomationRepoTestResult

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as AutomationRepoTestResult
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


