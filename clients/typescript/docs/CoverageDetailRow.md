
# CoverageDetailRow


## Properties

Name | Type
------------ | -------------
`cases_failed` | number
`cases_passed` | number
`covered` | boolean
`external_key` | string
`linked_cases` | [Array&lt;CoverageLinkedCase&gt;](CoverageLinkedCase.md)
`pass_percent` | number
`requirement_id` | string
`source` | string
`title` | string

## Example

```typescript
import type { CoverageDetailRow } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "cases_failed": null,
  "cases_passed": null,
  "covered": null,
  "external_key": null,
  "linked_cases": null,
  "pass_percent": null,
  "requirement_id": null,
  "source": null,
  "title": null,
} satisfies CoverageDetailRow

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CoverageDetailRow
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


