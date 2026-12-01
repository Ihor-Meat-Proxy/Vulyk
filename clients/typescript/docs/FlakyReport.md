
# FlakyReport


## Properties

Name | Type
------------ | -------------
`cases` | [Array&lt;FlakyCase&gt;](FlakyCase.md)
`lookback_runs` | number
`project_id` | string

## Example

```typescript
import type { FlakyReport } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "cases": null,
  "lookback_runs": null,
  "project_id": null,
} satisfies FlakyReport

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as FlakyReport
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


