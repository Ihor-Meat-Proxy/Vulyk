
# SampleDataStatus


## Properties

Name | Type
------------ | -------------
`present` | boolean
`projects` | [Array&lt;SampleProjectInfo&gt;](SampleProjectInfo.md)
`summary` | [SampleDataSummary](SampleDataSummary.md)

## Example

```typescript
import type { SampleDataStatus } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "present": null,
  "projects": null,
  "summary": null,
} satisfies SampleDataStatus

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as SampleDataStatus
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


