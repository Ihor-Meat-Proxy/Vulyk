
# PipelineIngestResponse


## Properties

Name | Type
------------ | -------------
`auto_created_cases` | [Array&lt;AutoCreatedCaseSummary&gt;](AutoCreatedCaseSummary.md)
`campaign_id` | string
`dry_run` | boolean
`inserted` | number
`iteration_id` | string
`job_id` | string
`parsed` | number
`run_id` | string
`unmatched_case_keys` | Array&lt;string&gt;
`updated` | number

## Example

```typescript
import type { PipelineIngestResponse } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "auto_created_cases": null,
  "campaign_id": null,
  "dry_run": null,
  "inserted": null,
  "iteration_id": null,
  "job_id": null,
  "parsed": null,
  "run_id": null,
  "unmatched_case_keys": null,
  "updated": null,
} satisfies PipelineIngestResponse

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as PipelineIngestResponse
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


