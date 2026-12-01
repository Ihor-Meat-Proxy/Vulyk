
# TestResultDetail


## Properties

Name | Type
------------ | -------------
`result` | [TestResult](TestResult.md)
`steps` | [Array&lt;ResultStep&gt;](ResultStep.md)

## Example

```typescript
import type { TestResultDetail } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "result": null,
  "steps": null,
} satisfies TestResultDetail

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as TestResultDetail
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


