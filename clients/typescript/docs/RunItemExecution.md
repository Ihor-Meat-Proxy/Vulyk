
# RunItemExecution


## Properties

Name | Type
------------ | -------------
`history` | [Array&lt;TestResultHistoryItem&gt;](TestResultHistoryItem.md)
`item` | [RunItemView](RunItemView.md)
`latest_result` | [TestResultDetail](TestResultDetail.md)
`steps` | [Array&lt;TestStep&gt;](TestStep.md)

## Example

```typescript
import type { RunItemExecution } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "history": null,
  "item": null,
  "latest_result": null,
  "steps": null,
} satisfies RunItemExecution

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RunItemExecution
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


