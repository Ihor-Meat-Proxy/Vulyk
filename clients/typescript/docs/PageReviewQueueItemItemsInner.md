
# PageReviewQueueItemItemsInner

Draft case awaiting AI review (`GET …/llm/review-queue`).

## Properties

Name | Type
------------ | -------------
`_case` | [TestCase](TestCase.md)
`generation` | [CaseGenerationSource](CaseGenerationSource.md)
`steps` | [Array&lt;TestStep&gt;](TestStep.md)

## Example

```typescript
import type { PageReviewQueueItemItemsInner } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "_case": null,
  "generation": null,
  "steps": null,
} satisfies PageReviewQueueItemItemsInner

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as PageReviewQueueItemItemsInner
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


