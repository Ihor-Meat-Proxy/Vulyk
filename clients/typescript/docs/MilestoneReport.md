
# MilestoneReport

Aggregated counts for a milestone\'s linked entities and run outcomes.

## Properties

Name | Type
------------ | -------------
`campaign_count` | number
`items_blocked` | number
`items_failed` | number
`items_passed` | number
`items_skipped` | number
`items_total` | number
`items_untested` | number
`milestone` | [Milestone](Milestone.md)
`plan_count` | number
`run_count` | number
`runs_failed` | number
`runs_other` | number
`runs_passed` | number

## Example

```typescript
import type { MilestoneReport } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "campaign_count": null,
  "items_blocked": null,
  "items_failed": null,
  "items_passed": null,
  "items_skipped": null,
  "items_total": null,
  "items_untested": null,
  "milestone": null,
  "plan_count": null,
  "run_count": null,
  "runs_failed": null,
  "runs_other": null,
  "runs_passed": null,
} satisfies MilestoneReport

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as MilestoneReport
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


