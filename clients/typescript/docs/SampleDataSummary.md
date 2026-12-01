
# SampleDataSummary

Counts of sample rows currently in the database (for admin UI / remove response).

## Properties

Name | Type
------------ | -------------
`campaigns` | number
`cases` | number
`projects` | number
`runs` | number

## Example

```typescript
import type { SampleDataSummary } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "campaigns": null,
  "cases": null,
  "projects": null,
  "runs": null,
} satisfies SampleDataSummary

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as SampleDataSummary
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


