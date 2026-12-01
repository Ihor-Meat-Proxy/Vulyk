
# RequirementCoverageDetail


## Properties

Name | Type
------------ | -------------
`coverage_percent` | number
`covered` | [Array&lt;CoverageDetailRow&gt;](CoverageDetailRow.md)
`covered_requirements` | number
`project_id` | string
`total_requirements` | number
`uncovered` | [Array&lt;CoverageDetailRow&gt;](CoverageDetailRow.md)
`uncovered_requirements` | number

## Example

```typescript
import type { RequirementCoverageDetail } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "coverage_percent": null,
  "covered": null,
  "covered_requirements": null,
  "project_id": null,
  "total_requirements": null,
  "uncovered": null,
  "uncovered_requirements": null,
} satisfies RequirementCoverageDetail

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RequirementCoverageDetail
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


