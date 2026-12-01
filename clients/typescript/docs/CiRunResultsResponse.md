
# CiRunResultsResponse


## Properties

Name | Type
------------ | -------------
`auto_created_cases` | [Array&lt;AutoCreatedCaseSummary&gt;](AutoCreatedCaseSummary.md)
`dry_run` | boolean
`idempotent_replays` | number
`inserted` | number
`job_id` | string
`run_id` | string
`status` | string
`unmatched_case_keys` | Array&lt;string&gt;
`updated` | number

## Example

```typescript
import type { CiRunResultsResponse } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "auto_created_cases": null,
  "dry_run": null,
  "idempotent_replays": null,
  "inserted": null,
  "job_id": null,
  "run_id": null,
  "status": null,
  "unmatched_case_keys": null,
  "updated": null,
} satisfies CiRunResultsResponse

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CiRunResultsResponse
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


