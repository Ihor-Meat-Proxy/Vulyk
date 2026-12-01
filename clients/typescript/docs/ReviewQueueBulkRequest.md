
# ReviewQueueBulkRequest


## Properties

Name | Type
------------ | -------------
`action` | string
`items` | [Array&lt;ReviewQueueBulkItem&gt;](ReviewQueueBulkItem.md)

## Example

```typescript
import type { ReviewQueueBulkRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "action": null,
  "items": null,
} satisfies ReviewQueueBulkRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ReviewQueueBulkRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


