
# FlakyTestSummary


## Properties

Name | Type
------------ | -------------
`case_id` | string
`case_key` | string
`case_title` | string
`flips` | number
`latest_status` | string
`statuses` | Array&lt;string&gt;

## Example

```typescript
import type { FlakyTestSummary } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_id": null,
  "case_key": null,
  "case_title": null,
  "flips": null,
  "latest_status": null,
  "statuses": null,
} satisfies FlakyTestSummary

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as FlakyTestSummary
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


