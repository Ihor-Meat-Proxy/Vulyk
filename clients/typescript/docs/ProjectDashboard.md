
# ProjectDashboard


## Properties

Name | Type
------------ | -------------
`coverage` | [RequirementCoverageReport](RequirementCoverageReport.md)
`flaky` | [FlakyReport](FlakyReport.md)
`project_id` | string
`project_key` | string
`project_name` | string
`recent_run_summaries` | [Array&lt;RunSummaryReport&gt;](RunSummaryReport.md)
`total_cases` | number
`total_requirements` | number
`total_runs` | number
`trends` | [PassFailTrends](PassFailTrends.md)

## Example

```typescript
import type { ProjectDashboard } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "coverage": null,
  "flaky": null,
  "project_id": null,
  "project_key": null,
  "project_name": null,
  "recent_run_summaries": null,
  "total_cases": null,
  "total_requirements": null,
  "total_runs": null,
  "trends": null,
} satisfies ProjectDashboard

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ProjectDashboard
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


