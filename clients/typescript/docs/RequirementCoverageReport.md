
# RequirementCoverageReport


## Properties

Name | Type
------------ | -------------
`coverage_percent` | number
`covered_requirements` | number
`project_id` | string
`rows` | [Array&lt;RequirementCoverageRow&gt;](RequirementCoverageRow.md)
`total_requirements` | number

## Example

```typescript
import type { RequirementCoverageReport } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "coverage_percent": null,
  "covered_requirements": null,
  "project_id": null,
  "rows": null,
  "total_requirements": null,
} satisfies RequirementCoverageReport

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RequirementCoverageReport
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


