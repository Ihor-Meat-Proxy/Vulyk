
# TestRunDetail


## Properties

Name | Type
------------ | -------------
`items` | [Array&lt;RunItemView&gt;](RunItemView.md)
`progress` | [RunProgress](RunProgress.md)
`run` | [TestRun](TestRun.md)

## Example

```typescript
import type { TestRunDetail } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "items": null,
  "progress": null,
  "run": null,
} satisfies TestRunDetail

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as TestRunDetail
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


