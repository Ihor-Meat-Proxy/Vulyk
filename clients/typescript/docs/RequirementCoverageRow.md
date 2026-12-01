
# RequirementCoverageRow


## Properties

Name | Type
------------ | -------------
`cases_failed` | number
`cases_passed` | number
`cases_with_results` | number
`coverage_percent` | number
`external_key` | string
`linked_cases` | number
`pass_percent` | number
`requirement_id` | string
`source` | string
`title` | string

## Example

```typescript
import type { RequirementCoverageRow } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "cases_failed": null,
  "cases_passed": null,
  "cases_with_results": null,
  "coverage_percent": null,
  "external_key": null,
  "linked_cases": null,
  "pass_percent": null,
  "requirement_id": null,
  "source": null,
  "title": null,
} satisfies RequirementCoverageRow

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RequirementCoverageRow
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


