
# IterationDashboard


## Properties

Name | Type
------------ | -------------
`campaign_name` | string
`campaign_path` | Array&lt;string&gt;
`flaky_tests` | [Array&lt;FlakyTestSummary&gt;](FlakyTestSummary.md)
`iteration` | [Iteration](Iteration.md)
`pass_rate_trend` | [Array&lt;PassRatePoint&gt;](PassRatePoint.md)
`slowest_tests` | [Array&lt;SlowTestSummary&gt;](SlowTestSummary.md)
`status_counts` | [IterationStatusCounts](IterationStatusCounts.md)

## Example

```typescript
import type { IterationDashboard } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "campaign_name": null,
  "campaign_path": null,
  "flaky_tests": null,
  "iteration": null,
  "pass_rate_trend": null,
  "slowest_tests": null,
  "status_counts": null,
} satisfies IterationDashboard

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as IterationDashboard
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


